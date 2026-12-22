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
`[["help_open", "key", ["F1"]]]`. The C++ viewer uses `visual-tests/cpp_viewer_steps.json`.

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

MuJoCo 4.2.0, MuJoCo-rs 8.2.0, software OpenGL, example `rust_viewer`. Version 8.3.0 does not change the
viewer.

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

### MuJoCo user interface (`MjUi`)

MuJoCo-rs 8.2.0, an offscreen framebuffer, one interface with each item type. The steps passed the
events to `MjUi::event` directly.

```text
INFO 00 start: two sections are visible. "Disabled" is gray, and "Closed" shows only its title.
INFO 01 check: "Check" is filled.
INFO 02 byte: "Byte" is empty.
INFO 03 radio_two: "two" is selected.
INFO 04 select_press: the list with "red", "green" and "blue" is open.
INFO 05 select_drag: "green" is highlighted under the mouse.
INFO 06 select_release: the list is closed and the box shows "green".
WARNING 07 select_click: a click without a drag closes the list at once. MuJoCo works this way.
INFO 08 slider_int: the slider moved from 3 to 8.
INFO 09 slider_num: the slider moved from 0.25 to 0.595.
INFO 10 edit: the field is active and shows the cursor.
INFO 11 key_backspace: the last digit is gone.
INFO 12 key_9: the field shows "1 2.9".
INFO 13 key_enter: the field is not active and keeps "1 2.9".
INFO 14 disabled: no change, because the button is disabled.
INFO 15 separator: the two buttons below the separator are hidden.
INFO 16 title: the section "Closed" is open and shows its button.
```

### Filament renderer

MuJoCo-rs 8.3.0, software OpenGL, example `filament`. Filament has no window, so each step is one image
after a mouse motion of the camera and 60 simulation steps.

```text
INFO 00 start: a red sphere, a green box and a transparent blue capsule are above a checker floor.
INFO 01 rotate_h: the camera turned around the objects. The objects fell, and the shadows are closer.
INFO 02 rotate_v: the camera is lower and shows the floor at a flat angle.
INFO 03 zoom: the camera is farther away, and the edges of the floor are visible.
INFO 04 move_h: the scene moved to the side. The objects are at the floor.
```

The first run found one ERROR: the sphere was invisible and the capsule was flat. Filament needs the
size along each axis, and a geom has only the radius. The example converts the size now, and the
documentation of `MjrfRenderable::set_size` states the difference.

### C++ viewer

MuJoCo-rs 8.3.1, static MuJoCo 4.2.0 with the patch, software OpenGL, example `cpp_viewer`.

```text
INFO 00 start: the ball, the left panel and the right panel are visible.
INFO 01 help_open: F1 shows the list of shortcuts.
INFO 02 help_close: F1 hides the list.
INFO 03 info_open: F2 shows the time, the frame rate and the memory. The time advances.
INFO 04 info_close: F2 hides the box.
WARNING 05 profiler_open: F3 shows four charts. They are small, because the window is only 853 x 480.
INFO 06 profiler_close: F3 hides the charts.
INFO 07 panel_close: Tab hides the left panel.
INFO 08 panel_open: Tab shows the left panel.
WARNING 09 joint_open: the section opens and is empty. The model has only a free joint, without a slider.
INFO 10 joint_close: the section is closed.
INFO 11 file_close: the section "File" is closed and the other sections move up.
INFO 12 file_open: the section "File" is open.
WARNING 13 color_open: a click without a drag closes the list at once. MuJoCo works this way.
INFO 14 color_dismiss: a click in the scene changes nothing in the panels.
INFO 15 panel_scroll: the left panel shows the lower items.
INFO 16 panel_scroll_back: the left panel shows the top again.
INFO 17 orbit: the camera turned, and the edge of the floor is visible.
INFO 18 pan: the scene moved.
INFO 19 scroll_up: the ball is smaller.
INFO 20 scroll_down: the ball is larger and partly outside the view.
WARNING 21 camera_free: no visible change, because the free camera was active.
INFO 22 wireframe_on: W shows the floor as lines.
INFO 23 wireframe_off: W shows the solid floor.
```

The button "Quit" ended `cpp_viewer` and `cpp_viewer_threaded` with exit code 0.

### Notes

The first run for 8.0.0 found one ERROR: the example model did not load. MuJoCo 4.2 does not accept `<edge damping>`
with the `discrete` integrator. The example now uses `<elasticity damping>`.
