8.2.0 (MuJoCo 4.2.0)
======================

.. rubric:: Error handling

- Added :docs-rs:`~mujoco_rs::error::<enum>MjBatchError` :sup:`new`, the error of a batch operation.

.. rubric:: New features and improvements

- :docs-rs:`~mujoco_rs::wrappers::mj_batch::<struct>MjBatch` :sup:`new` runs many simulations of one model
  on a thread pool:

  - Simulation:
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>try_new` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>step` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>forward` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>reset` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>rollout` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>apply` :sup:`new`.
  - State:
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>state` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>state_mut` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>state_component` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>state_component_mut` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>warnings` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>warnings_mut` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>status` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>error` :sup:`new`.
  - Fields of |mj_data| and |mj_model| with one row per simulation:
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>output` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>expand` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>expanded` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>set_const` :sup:`new`.
  - Models and data of the simulations:
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>set_models` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>copy_model_to` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_batch::<struct>MjBatch::<method>copy_data_to` :sup:`new`.
  - Configuration and recording: :docs-rs:`~mujoco_rs::wrappers::mj_batch::<type>MjBatchConfig` :sup:`new` and
    :docs-rs:`~mujoco_rs::wrappers::mj_batch::<struct>MjBatchRecord` :sup:`new`.

- :docs-rs:`~mujoco_rs::wrappers::mj_ui::<struct>MjUi` :sup:`new` draws MuJoCo's built-in user interface
  with |mjr_context|:

  - Layout:
    :docs-rs:`~~mujoco_rs::wrappers::mj_ui::<struct>MjUi::<method>add` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_ui::<struct>MjUi::<method>add_to_section` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_ui::<struct>MjUi::<method>resize` :sup:`new`.
  - Events and drawing:
    :docs-rs:`~~mujoco_rs::wrappers::mj_ui::<struct>MjUi::<method>event` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_ui::<struct>MjUi::<method>update` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_ui::<struct>MjUi::<method>render` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_ui::<struct>MjUi::<method>set_predicate` :sup:`new`.
  - Definitions, texts and state: :docs-rs:`~mujoco_rs::wrappers::mj_ui::<struct>MjUiDef` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::mj_ui::<struct>MjUiText` :sup:`new` and
    :docs-rs:`~mujoco_rs::wrappers::mj_ui::<type>MjUiState` :sup:`new`.
  - Themes: :docs-rs:`~mujoco_rs::wrappers::mj_ui::<type>MjUiThemeSpacing` :sup:`new` and
    :docs-rs:`~mujoco_rs::wrappers::mj_ui::<type>MjUiThemeColor` :sup:`new`.

.. rubric:: Other changes

- The FFI bindings include ``mjbatch.h``.
