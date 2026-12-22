# Visual tests

A visual test uses the viewer with real mouse and keyboard events. An AI then looks at the
screenshots and describes them.

## Run the test

```sh
cargo build --example rust_viewer --features viewer-ui
python3 visual-tests/run.py target/debug/examples/rust_viewer target/visual
```

The script needs Linux, `Xvfb`, `libXtst`, `libxkbcommon-x11`, Python 3 and Pillow. It starts a private
X server, so it does not touch your desktop. A third argument can name a JSON file with other steps:
`[["help_open", "key", ["F1"]]]`.

## Rules

1. One step is one action: one key, one click, one drag or one scroll.
2. Take one screenshot after each step. Keep the order: `00_start.png`, `01_...png`.
3. Undo each toggle in the next step, so that a fault does not hide in a later step.
4. If you add a control to the viewer, add a step that shows it.
5. Look at each screenshot. The script only knows if the picture changed. A moving simulation
   changes the picture on its own, so "changed" does not prove that the step worked.
6. Do not commit screenshots.

## Categories

| Category | Use |
|---|---|
| INFO | The step had the expected effect. |
| WARNING | The step had no visible effect, or the picture has a small fault. State the reason if you know it. |
| ERROR | The viewer stopped, the effect is wrong, or the picture is not usable. |

An ERROR blocks the release. A WARNING needs a reason or a task.

## Report format

Write one line for each step: `CATEGORY number name: what the screenshot shows`.

## Last report

MuJoCo 4.2.0, MuJoCo-rs 8.1.0, software OpenGL, example `rust_viewer`.

```text
INFO 00 start: the trampoline, the ball, the side panel and the custom window are visible.
INFO 01 move_window: the custom window is to the right of the panel.
INFO 02 close_window: the custom window is closed.
INFO 03 help_open: F1 shows the help overlay.
INFO 04 help_close: F1 hides the help overlay.
INFO 05 panel_close: X hides the side panel.
INFO 06 panel_open: X shows the side panel.
INFO 07 rendering_open: the camera, label and frame boxes are visible.
WARNING 08 opengl_effects_open: "Post-processing" is below the visible part of the panel.
INFO 09 opengl_effects_close: the section is closed.
INFO 10 rendering_close: the section is closed.
INFO 11 physics_open: the new "Friction mix" and "Solver mix" boxes are visible.
INFO 12 physics_scroll: the panel shows the lower sections.
WARNING 13 enable_flags_open: "Speculative" is visible. "Primal Noslip" is below the visible part.
INFO 14 enable_flags_close: the section is closed.
INFO 15 physics_scroll_back: the panel shows its top.
INFO 16 physics_close: the section is closed.
INFO 17 orbit: the camera turned around the trampoline.
INFO 18 pan: the scene moved.
INFO 19 scroll_up: the camera moved away.
INFO 20 scroll_down: the camera moved closer.
WARNING 21 camera_markers_on: no visible effect, because the model has no camera.
WARNING 22 camera_markers_off: no visible effect, because the model has no camera.
INFO 23 transparent_on: the ball and the mat are transparent.
INFO 24 transparent_off: the ball and the mat are opaque.
WARNING 25 camera_next: no visible effect, because the model has no camera.
WARNING 26 camera_free: no visible effect, because the camera was already free.
INFO 27 reset: the ball is back at its start height.
```

The three categories had 22 INFO, 6 WARNING and 0 ERROR lines.

The script waits 0.15 s after each event. With 0.05 s, some mouse events were lost, in the 8.0.0
viewer too.

The first run for 8.0.0 found one ERROR: the example model did not load. MuJoCo 4.2 does not accept `<edge damping>`
with the `discrete` integrator. The example now uses `<elasticity damping>`.
