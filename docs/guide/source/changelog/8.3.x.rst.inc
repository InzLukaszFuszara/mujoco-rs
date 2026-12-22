8.3.1 (MuJoCo 4.2.0)
======================

.. rubric:: Bug fixes

- Static builds can load OBJ, STL, MSH and MJZ files. The linker removed the decoders of these
  formats. WebAssembly builds need one more step, see :ref:`wasm_building`.
- The ``cpp-viewer`` feature works with MuJoCo 4.2.0. The changes to MuJoCo that it needs are now a patch in
  ``patches/``, because the ``mujoco/`` submodule holds an older version. See :ref:`static_linking`.

.. rubric:: Other changes

- The package name is ``mujoco-rs_ai``, because this is a fork. The import name is still ``mujoco_rs``.

8.3.0 (MuJoCo 4.2.0)
======================

.. rubric:: New dependencies

- The optional Cargo feature ``filament`` links to the ``mujoco_filament`` library that comes with MuJoCo.
  It requires dynamic linking. See :ref:`filament_dep`.

.. rubric:: Error handling

- Added :docs-rs:`~mujoco_rs::error::<enum>MjrfError` :sup:`new`, the error of the Filament renderer.

.. rubric:: New features and improvements

- :docs-rs:`~mujoco_rs::wrappers::mj_filament::<struct>MjrfContext` :sup:`new` draws with MuJoCo's Filament renderer.
  It is available with the ``filament`` feature:

  - Rendering:
    :docs-rs:`~~mujoco_rs::wrappers::mj_filament::<struct>MjrfContext::<method>new` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_filament::<struct>MjrfContext::<method>render` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_filament::<struct>MjrfContext::<method>flush` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_filament::<struct>MjrfContext::<method>set_clear_color` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_filament::<struct>MjrfContext::<method>renderer_info` :sup:`new`.
  - Images: :docs-rs:`~mujoco_rs::wrappers::mj_filament::<struct>MjrfRenderRequest` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::mj_filament::<struct>MjrfRenderTarget` :sup:`new` and
    :docs-rs:`~mujoco_rs::wrappers::mj_filament::<struct>MjrfFrame` :sup:`new`.
  - Scenes: :docs-rs:`~mujoco_rs::wrappers::mj_filament::<struct>MjrfScene` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::mj_filament::<struct>MjrfLight` :sup:`new` and
    :docs-rs:`~mujoco_rs::wrappers::mj_filament::<struct>MjrfRenderable` :sup:`new`.
  - Assets: :docs-rs:`~mujoco_rs::wrappers::mj_filament::<struct>MjrfTexture` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::mj_filament::<struct>MjrfMesh` :sup:`new` and
    :docs-rs:`~mujoco_rs::wrappers::mj_filament::<struct>MjrfMaterial` :sup:`new`.
  - Options of a model: :docs-rs:`~mujoco_rs::wrappers::mj_filament::<type>MjrfRenderOpts` :sup:`new`.

.. rubric:: New examples

- :gh-example:`visualization/renderer/filament.rs` :sup:`new`: draws a simulation with the Filament renderer.

.. rubric:: Other changes

- The FFI bindings include ``mjrfilament.h``.

