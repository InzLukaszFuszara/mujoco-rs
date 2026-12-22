#!/usr/bin/env python3
"""Drives the Rust viewer in a private X server and takes one screenshot after each input step.

Usage: visual-tests/run.py <viewer binary> <output directory>
The rules for the steps and for the report are in VISUAL.md.
"""
import ctypes
import ctypes.util
import json
import os
import pathlib
import subprocess
import sys
import time

from PIL import ImageChops, ImageGrab

DISPLAY = ":97"
SCREEN = (1280, 720)
STARTUP_TIMEOUT = 20.0
SETTLE_TIME = 0.5
# Two events in one frame can be lost, and software OpenGL draws a frame in more than 50 ms.
EVENT_TIME = 0.15

# Each step is (name, action, arguments). One step is one mouse or keyboard action.
STEPS = [
    ("start", "wait", ()),
    ("move_window", "drag", (1, (200, 33), (900, 60))),
    ("close_window", "click", ((1032, 66),)),
    ("help_open", "key", ("F1",)),
    ("help_close", "key", ("F1",)),
    ("panel_close", "key", ("x",)),
    ("panel_open", "key", ("x",)),
    ("rendering_open", "click", ((60, 393),)),
    ("opengl_effects_open", "click", ((60, 606),)),
    ("opengl_effects_close", "click", ((60, 606),)),
    ("rendering_close", "click", ((60, 393),)),
    ("physics_open", "click", ((60, 357),)),
    ("physics_scroll", "scroll", (5, (100, 600))),
    ("enable_flags_open", "click", ((85, 527),)),
    ("enable_flags_close", "click", ((85, 527),)),
    ("physics_scroll_back", "scroll", (4, (100, 600))),
    ("physics_close", "click", ((60, 357),)),
    ("orbit", "drag", (1, (700, 360), (850, 420))),
    ("pan", "drag", (3, (700, 360), (780, 320))),
    ("scroll_up", "scroll", (4, (700, 360))),
    ("scroll_down", "scroll", (5, (700, 360))),
    ("camera_markers_on", "key", ("c",)),
    ("camera_markers_off", "key", ("c",)),
    ("transparent_on", "key", ("t",)),
    ("transparent_off", "key", ("t",)),
    ("camera_next", "key", ("bracketright",)),
    ("camera_free", "key", ("Escape",)),
    ("reset", "key", ("BackSpace",)),
]


class Input:
    """Sends real mouse and keyboard events through the XTest extension."""

    def __init__(self):
        self.x11 = ctypes.CDLL(ctypes.util.find_library("X11"))
        self.xtst = ctypes.CDLL(ctypes.util.find_library("Xtst"))
        self.x11.XOpenDisplay.restype = ctypes.c_void_p
        self.x11.XStringToKeysym.restype = ctypes.c_ulong
        self.x11.XKeysymToKeycode.argtypes = [ctypes.c_void_p, ctypes.c_ulong]
        self.x11.XFlush.argtypes = [ctypes.c_void_p]
        self.xtst.XTestFakeKeyEvent.argtypes = [
            ctypes.c_void_p, ctypes.c_uint, ctypes.c_int, ctypes.c_ulong]
        self.xtst.XTestFakeButtonEvent.argtypes = self.xtst.XTestFakeKeyEvent.argtypes
        self.xtst.XTestFakeMotionEvent.argtypes = [
            ctypes.c_void_p, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_ulong]
        self.x11.XDefaultRootWindow.argtypes = [ctypes.c_void_p]
        self.x11.XDefaultRootWindow.restype = ctypes.c_ulong
        self.x11.XQueryTree.argtypes = [ctypes.c_void_p, ctypes.c_ulong] + [ctypes.c_void_p] * 4
        self.x11.XSetInputFocus.argtypes = [
            ctypes.c_void_p, ctypes.c_ulong, ctypes.c_int, ctypes.c_ulong]
        self.display = self.x11.XOpenDisplay(DISPLAY.encode())
        if not self.display:
            raise RuntimeError("could not connect to the X server")

    def focus_window(self):
        """Gives the keyboard focus to the viewer, because no window manager runs."""
        root = self.x11.XDefaultRootWindow(self.display)
        unused, children, count = ctypes.c_ulong(), ctypes.POINTER(ctypes.c_ulong)(), ctypes.c_uint()
        self.x11.XQueryTree(self.display, root, ctypes.byref(unused), ctypes.byref(unused),
                            ctypes.byref(children), ctypes.byref(count))
        # The last child is the topmost window. 1 is RevertToPointerRoot, 0 is CurrentTime.
        self.x11.XSetInputFocus(self.display, children[count.value - 1], 1, 0)
        self._flush()

    def _flush(self):
        self.x11.XFlush(self.display)
        time.sleep(EVENT_TIME)

    def move(self, point):
        self.xtst.XTestFakeMotionEvent(self.display, -1, *point, 0)
        self._flush()

    def _button(self, button, down):
        self.xtst.XTestFakeButtonEvent(self.display, button, down, 0)
        self._flush()

    def wait(self):
        pass

    def key(self, name):
        code = self.x11.XKeysymToKeycode(self.display, self.x11.XStringToKeysym(name.encode()))
        for down in (1, 0):
            self.xtst.XTestFakeKeyEvent(self.display, code, down, 0)
            self._flush()

    def click(self, point):
        self.move(point)
        self._button(1, 1)
        self._button(1, 0)

    def drag(self, button, start, end):
        self.move(start)
        self._button(button, 1)
        for i in range(1, 6):
            self.move(tuple(a + (b - a) * i // 5 for a, b in zip(start, end)))
        self._button(button, 0)

    def scroll(self, button, point):
        self.move(point)
        for _ in range(5):
            self._button(button, 1)
            self._button(button, 0)


def screenshot():
    return ImageGrab.grab(xdisplay=DISPLAY).convert("RGB")


def wait_for_window(viewer):
    """Waits until the viewer draws something."""
    deadline = time.monotonic() + STARTUP_TIMEOUT
    while time.monotonic() < deadline and viewer.poll() is None:
        if screenshot().getbbox():
            return
        time.sleep(0.2)
    raise RuntimeError("the viewer did not draw a frame")


def main():
    binary, output = sys.argv[1], pathlib.Path(sys.argv[2])
    steps = json.loads(pathlib.Path(sys.argv[3]).read_text()) if len(sys.argv) > 3 else STEPS
    output.mkdir(parents=True, exist_ok=True)
    server = subprocess.Popen(
        ["Xvfb", DISPLAY, "-screen", "0", "{}x{}x24".format(*SCREEN), "-nolisten", "tcp"],
        stderr=subprocess.DEVNULL)
    viewer = None
    try:
        time.sleep(1.0)
        with open(output / "viewer.log", "w") as log:
            viewer = subprocess.Popen(
                [binary], stdout=log, stderr=log,
                env={**os.environ, "DISPLAY": DISPLAY, "WAYLAND_DISPLAY": ""})
        wait_for_window(viewer)
        device = Input()
        device.focus_window()
        device.move((SCREEN[0] // 2, SCREEN[1] // 2))
        time.sleep(1.0)
        previous = None
        for index, (name, action, arguments) in enumerate(steps):
            getattr(device, action)(*arguments)
            time.sleep(SETTLE_TIME)
            if viewer.poll() is not None:
                print(f"ERROR {index:02} {name}: the viewer exited with {viewer.returncode}")
                return 1
            image = screenshot()
            image.save(output / f"{index:02}_{name}.png")
            changed = previous is None or ImageChops.difference(image, previous).getbbox()
            print(f"{'INFO' if changed else 'WARNING'} {index:02} {name}: "
                  f"{'the picture changed' if changed else 'the picture did not change'}")
            previous = image
        return 0
    finally:
        for process in (viewer, server):
            if process and process.poll() is None:
                process.terminate()
                process.wait()


if __name__ == "__main__":
    sys.exit(main())
