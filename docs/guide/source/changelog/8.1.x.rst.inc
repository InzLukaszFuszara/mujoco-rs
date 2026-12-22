8.1.0 (MuJoCo 4.2.0)
======================

.. rubric:: Error handling

- Added :docs-rs:`~mujoco_rs::error::<enum>MjResourceError` :sup:`new`, the error of a resource operation.
- Added :docs-rs:`~~mujoco_rs::error::<enum>MjPluginError::<variant>ProviderRejected` :sup:`new`,
  :docs-rs:`~~mujoco_rs::error::<enum>MjSceneError::<variant>InvalidUtf8Path` :sup:`new` and
  :docs-rs:`~~mujoco_rs::error::<enum>MjSceneError::<variant>IoError` :sup:`new`.

.. rubric:: New features and improvements

- |mjv_scene|:

  - Partial updates:
    :docs-rs:`~~mujoco_rs::wrappers::mj_visualization::<struct>MjvScene::<method>add_geoms` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_visualization::<struct>MjvScene::<method>make_lights` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_visualization::<struct>MjvScene::<method>update_camera` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_visualization::<struct>MjvScene::<method>update_skin` :sup:`new`.
  - Room and model space:
    :docs-rs:`~~mujoco_rs::wrappers::mj_visualization::<struct>MjvScene::<method>room_to_model` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_visualization::<struct>MjvScene::<method>model_to_room` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_visualization::<struct>MjvScene::<method>camera_in_model` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_visualization::<struct>MjvScene::<method>camera_in_room` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_visualization::<struct>MjvScene::<method>frustum_height` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_visualization::<struct>MjvScene::<method>move_model` :sup:`new`.
  - Text output: :docs-rs:`~~mujoco_rs::wrappers::mj_visualization::<struct>MjvScene::<method>print` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_visualization::<struct>MjvScene::<method>print_formatted` :sup:`new`.

- |mjv_camera|:
  :docs-rs:`~~mujoco_rs::wrappers::mj_visualization::<type>MjvCamera::<method>to_gl_camera` :sup:`new` and
  :docs-rs:`~mujoco_rs::wrappers::mj_visualization::<fn>align_to_camera` :sup:`new`.
- |mjr_context|: :docs-rs:`~~mujoco_rs::wrappers::mj_rendering::<struct>MjrContext::<method>draw_pixels` :sup:`new`,
  :docs-rs:`~~mujoco_rs::wrappers::mj_rendering::<struct>MjrContext::<method>blit_buffer` :sup:`new`,
  :docs-rs:`~~mujoco_rs::wrappers::mj_rendering::<struct>MjrContext::<method>blit_aux` :sup:`new`,
  :docs-rs:`~~mujoco_rs::wrappers::mj_rendering::<struct>MjrContext::<method>text` :sup:`new`,
  :docs-rs:`~~mujoco_rs::wrappers::mj_rendering::<struct>MjrContext::<method>label` :sup:`new`,
  :docs-rs:`~~mujoco_rs::wrappers::mj_rendering::<struct>MjrContext::<method>rectangle` :sup:`new`,
  :docs-rs:`~~mujoco_rs::wrappers::mj_rendering::<struct>MjrContext::<method>max_viewport` :sup:`new`,
  :docs-rs:`~~mujoco_rs::wrappers::mj_rendering::<struct>MjrContext::<method>finish` :sup:`new` and
  :docs-rs:`~~mujoco_rs::wrappers::mj_rendering::<struct>MjrContext::<method>gl_error` :sup:`new`.
- :docs-rs:`~mujoco_rs::wrappers::mj_rendering::<type>MjrRendererInfo` :sup:`new` and
  :docs-rs:`~mujoco_rs::wrappers::mj_rendering::<fn>find_rect` :sup:`new`.
- |mj_model|: :docs-rs:`~~mujoco_rs::wrappers::mj_model::<struct>MjModel::<method>copy_visual_to` :sup:`new`.
- |mj_data|: :docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>warn` :sup:`new`.
- |mj_vfs|: :docs-rs:`~~mujoco_rs::wrappers::mj_auxiliary::<struct>MjVfs::<method>mount` :sup:`new` and
  :docs-rs:`~~mujoco_rs::wrappers::mj_auxiliary::<struct>MjVfs::<method>unmount` :sup:`new`.
- |mj_spec|:

  - Compiled values: :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjSpec::<method>copy_back` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjSpec::<method>recompile` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjSpec::<method>recompile_with_vfs` :sup:`new`.
  - :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjSpec::<method>find_spec` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjSpec::<method>global_default` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjSpec::<method>global_default_mut` :sup:`new`.
  - Origin of an attached item:
    :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<trait>SpecItem::<method>origin_spec` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<trait>SpecItem::<method>origin_compiler` :sup:`new` and
    :docs-rs:`~mujoco_rs::wrappers::mj_editing::<struct>MjSpecRef` :sup:`new`.
  - :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<trait>FrameChild::<method>enclosing_frame` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjsBody::<method>convert_to_frame` :sup:`new`.
  - :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjsWrap::<method>target` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<type>MjsOrientation::<method>resolve` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjsMesh::<method>make_builtin` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjsSensor::<method>sensor_dim` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjsPlugin::<method>move_attributes_from` :sup:`new`.
  - :docs-rs:`~mujoco_rs::wrappers::mj_editing::<fn>xml_dependencies` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::mj_editing::<fn>xml_schema` :sup:`new` and
    :docs-rs:`~mujoco_rs::wrappers::mj_editing::<fn>free_last_xml` :sup:`new`.

- Registries of plugins (:docs-rs:`~mujoco_rs::wrappers::mj_plugin::<type>MjpPlugin` :sup:`new`), resource providers,
  decoders (:docs-rs:`~mujoco_rs::wrappers::mj_plugin::<type>MjpDecoder` :sup:`new`) and
  encoders (:docs-rs:`~mujoco_rs::wrappers::mj_plugin::<type>MjpEncoder` :sup:`new`):
    :docs-rs:`~mujoco_rs::wrappers::mj_plugin::<fn>register_plugin` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_plugin::<fn>plugin` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_plugin::<fn>plugin_at_slot` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_plugin::<fn>plugin_count` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_plugin::<fn>register_provider` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_plugin::<fn>find_provider` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_plugin::<fn>provider_at_slot` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_plugin::<fn>provider_count` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_plugin::<fn>register_archive_provider` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_plugin::<fn>find_archive_provider` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_plugin::<fn>archive_provider_count` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_plugin::<fn>register_decoder` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_plugin::<fn>find_decoder` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_plugin::<fn>register_encoder` :sup:`new` and
  :docs-rs:`~mujoco_rs::wrappers::mj_plugin::<fn>find_encoder` :sup:`new`.
- Resources: :docs-rs:`~mujoco_rs::wrappers::mj_resource::<struct>MjResource` :sup:`new` and
  :docs-rs:`~mujoco_rs::wrappers::mj_resource::<fn>write_resource` :sup:`new`.
- Signed distance functions of geoms: :docs-rs:`~mujoco_rs::wrappers::mj_sdf::<struct>MjSdf` :sup:`new`.
- Global callbacks: :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>set_callback_passive` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>set_callback_control` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>set_callback_contactfilter` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>set_callback_sensor` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>set_callback_time` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>set_callback_act_dyn` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>set_callback_act_gain` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>set_callback_act_bias` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>reset_callbacks` :sup:`new` and
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>set_collision_function` :sup:`new`.
- Global string tables: :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>disable_names` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>enable_names` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>timer_names` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>label_names` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>frame_names` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>topic_names` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>visualization_flags` :sup:`new` and
  :docs-rs:`~mujoco_rs::wrappers::mj_callback::<fn>rendering_flags` :sup:`new`.
- :docs-rs:`~mujoco_rs::wrappers::mj_logging::<fn>write_log` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_logging::<fn>clear_handlers` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::mj_option::<fn>default_sol_ref_imp` :sup:`new`,
  :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_print_mat` :sup:`new` and
  :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_print_mat_sparse` :sup:`new`.


