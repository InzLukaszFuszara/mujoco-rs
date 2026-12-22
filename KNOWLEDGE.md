# Project knowledge

This file gives the rules of the project. Read it before you change the crate.

| File | Content |
|---|---|
| `ROADMAP.md` | Each MuJoCo 4.2 function, its Rust name, its target version, and the milestones |
| `VISUAL.md` | The rules for visual tests of the viewer and of the renderers |
| `.claude/rules/` | The detailed code and documentation conventions |
| `docs/guide/source/changelog/` | The changes of each release |

## Scope

- MuJoCo-rs wraps MuJoCo 4.2. Do not add functionality that MuJoCo 4.2 does not have.
- `ROADMAP.md` is the plan. If you wrap a function, change its status and its Rust name there.
- A change to the public API that breaks user code needs a new major version.

## Code

- Write idiomatic Rust, and follow `.claude/rules/coding-conventions.md`.
- Do not run `cargo fmt`. The project formats its code by hand.
- Do not edit `src/mujoco_c.rs`. The `ffi-regenerate` feature writes it, and only on request.
- Give each public item a doc comment. Name the C function that the item wraps.
- A safe function must be sound for each input. Otherwise, mark it `unsafe` and state the contract.

## Checks

1. Run `cargo clippy --all-targets --features "viewer-ui renderer-winit-fallback"`. Fix each warning.
2. Write unit tests for new code. Run them once.
3. If a test fails, run only that test again after the fix.
   The tests of the `filament` feature that need a display are ignored by default. Run them with
   `cargo test --features filament mj_filament -- --include-ignored --test-threads 1`.
4. If you change the viewer, do the visual test in `VISUAL.md`.
5. Start each example after a MuJoCo update. A model that was valid can become invalid.

## Token use

- Read only the lines that you need, and limit the output of commands.
- Do not repeat a check when no file changed.
- Look at one contact sheet of screenshots instead of many single screenshots.

## Visual tests

`VISUAL.md` gives the rules for visual tests. The script `visual-tests/run.py` starts the viewer,
and sends mouse and keyboard events. It takes one screenshot after each event. An AI then looks at
the sequence and describes each step as INFO, WARNING or ERROR.

## Known limits of the 4.2 update

- The safety class of the new index fields comes from the headers. It is conservative: a write to
  such a field is `unsafe`.
- The `mujoco/` submodule holds an earlier MuJoCo version. Do not use it. `patches/` holds the same
  changes for the official 4.2.0 source.

## Static builds and WebAssembly

- `patches/static-mujoco-4.2.0.patch` adds the C interface of the C++ viewer to MuJoCo. For a new MuJoCo
  version, make a new patch.
- MuJoCo decoders register themselves at startup. A static build must link the whole `libmujoco.a`, or
  mesh and MJZ files do not load. `rustc` ignores `+whole-archive` with `emcc`, so merge the archive first.
- `mujoco` is before `simulate` in the link order. Both hold lodepng, and the other order gives duplicate
  symbols.
- In WebAssembly, 427 unit tests pass. The other 16 need threads, the renderer, the user interface or a
  64-bit target.

## Filament renderer

- `mujoco_filament` is a separate library. MuJoCo ends the process, or Filament aborts it, for many
  wrong inputs. `src/wrappers/mj_filament` checks these inputs first.
- The OpenGL API needs a display. With software OpenGL (Mesa), set `MESA_GL_VERSION_OVERRIDE=4.6` and
  `MESA_GLSL_VERSION_OVERRIDE=460`. Without them, the X server error `GLXBadFBConfig` ends the process.
- The default API on Linux is Vulkan. Without a Vulkan driver, `MjrfContext::new` returns an error.
- The headlight of `MjrfRenderRequest` had no visible effect in the tests, also not in a C program.
- The library is tested on Linux only.

## Licence

The project keeps its dual licence, MIT or Apache-2.0, and the copyright notice in `LICENSE`.
New files use the same licence. MuJoCo code has the Apache-2.0 licence.

## Publication

- The crates.io package is `mujoco-rs_ai`, and the library name stays `mujoco_rs`.
- `mujoco-rs-derive` is not published again. The package uses version 0.1.0 of the original author. If you
  change `mujoco-rs-derive/`, publish it under a new name first.
