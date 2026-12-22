# Roadmap

This file lists each MuJoCo 4.2 function and its MuJoCo-rs name.
MuJoCo-rs reaches full coverage of the MuJoCo 4.2 API over four releases after 7.0.0.
MuJoCo-rs does not add functions that MuJoCo 4.2 does not have.

The list holds the 680 functions, callbacks and string tables that the MuJoCo 4.2.0 headers export.

## Coverage

| Version | MuJoCo | New | Total | Coverage |
|---|---|---|---|---|
| 7.0.0 | 3.17.0 | 421 | 421 | 62% |
| 8.0.0 | 4.2.0 | 44 | 465 | 68% |
| 8.1.0 | 4.2.0 | 102 | 567 | 83% |
| 8.2.0 | 4.2.0 | 33 | 600 | 88% |
| 8.3.0 | 4.2.0 | 80 | 680 | 100% |

The 7.0.0 row includes 12 functions that need no wrapper. Rust owns the memory that they manage.

## Milestones

### M1: 8.0.0, MuJoCo 4.2 base (this release)

- [x] Regenerate the FFI bindings from the MuJoCo 4.2.0 headers.
- [x] Expose each new model, data and specification field.
- [x] Wrap the dynamics, derivative, linear algebra and QP functions.
- [x] Add the new options to the Rust viewer.

Done when: the unit tests pass, and each struct field has an accessor.

### M2: 8.1.0, visualization, plugins and tools

- [ ] Wrap the remaining `mjv_*` and `mjr_*` functions.
- [ ] Wrap the remaining `mjs_*` utilities, and `mj_copyBack` and `mj_recompile`.
- [ ] Wrap the plugin, resource, decoder and encoder registries (`mjp_*`, `mju_*Resource`).
- [ ] Wrap the global callbacks (`mjcb_*`) and the string tables.

Done when: `mujoco.h` has no function with the status `planned`, except the UI functions.

### M3: 8.2.0, batch simulation and the UI framework

- [ ] Add `mjbatch.h` to the FFI bindings.
- [ ] Wrap the batch functions (`mjb_*`).
- [ ] Wrap the UI framework (`mjui_*`).

Done when: a batch rollout gives the same states as single steps of `MjData`.

### M4: 8.3.0, Filament renderer

- [ ] Add `mjrfilament.h` to the FFI bindings behind an optional Cargo feature.
- [ ] Link the separate `mujoco_filament` library.
- [ ] Wrap the Filament functions (`mjrf_*`).

Done when: no function has the status `planned`.

## Function table

- `done`: the function is available from that MuJoCo-rs version.
- `planned`: the version is the target release. The Rust name can still change.
- `n/a`: the function needs no wrapper, because Rust owns the memory.
- "internal": a safe method calls the function, and the function has no separate wrapper.

### `mujoco.h`: Callbacks and string tables

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mju_user_malloc` | not needed (Rust owns the memory) | - | n/a |
| `mju_user_free` | not needed (Rust owns the memory) | - | n/a |
| `mju_user_error` | `mju_user_error` | 8.1.0 | planned |
| `mju_user_warning` | `mju_user_warning` | 8.1.0 | planned |
| `mjcb_passive` | `set_callback_passive` | 8.1.0 | planned |
| `mjcb_control` | `set_callback_control` | 8.1.0 | planned |
| `mjcb_contactfilter` | `set_callback_contactfilter` | 8.1.0 | planned |
| `mjcb_sensor` | `set_callback_sensor` | 8.1.0 | planned |
| `mjcb_time` | `set_callback_time` | 8.1.0 | planned |
| `mjcb_act_dyn` | `set_callback_act_dyn` | 8.1.0 | planned |
| `mjcb_act_gain` | `set_callback_act_gain` | 8.1.0 | planned |
| `mjcb_act_bias` | `set_callback_act_bias` | 8.1.0 | planned |
| `mjCOLLISIONFUNC` | `collisionfunc` | 8.1.0 | planned |
| `mjDISABLESTRING` | `disablestring` | 8.1.0 | planned |
| `mjENABLESTRING` | `enablestring` | 8.1.0 | planned |
| `mjTIMERSTRING` | `timerstring` | 8.1.0 | planned |
| `mjLABELSTRING` | `labelstring` | 8.1.0 | planned |
| `mjFRAMESTRING` | `framestring` | 8.1.0 | planned |
| `mjVISSTRING` | `visstring` | 8.1.0 | planned |
| `mjRNDSTRING` | `rndstring` | 8.1.0 | planned |
| `mjTOPICSTRING` | `topicstring` | 8.1.0 | planned |

### `mujoco.h`: Virtual file system

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mj_defaultVFS` | `MjVfs::new` | 7.0.0 | done |
| `mj_mountVFS` | `MjVfs::mount` | 8.1.0 | planned |
| `mj_unmountVFS` | `MjVfs::unmount` | 8.1.0 | planned |
| `mj_addFileVFS` | `MjVfs::add_file` | 7.0.0 | done |
| `mj_addBufferVFS` | `MjVfs::add_from_buffer` | 7.0.0 | done |
| `mj_deleteFileVFS` | `MjVfs::delete_file` | 7.0.0 | done |
| `mj_containsBufferVFS` | `MjVfs::contains_buffer` | 7.0.0 | done |
| `mj_containsFileVFS` | `MjVfs::contains_file` | 7.0.0 | done |
| `mj_deleteVFS` | MjVfs::drop (automatic) | 7.0.0 | done |

### `mujoco.h`: Asset cache

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mj_getCacheSize` | `MjCache::size` | 7.0.0 | done |
| `mj_getCacheCapacity` | `MjCache::capacity` | 7.0.0 | done |
| `mj_setCacheCapacity` | `MjCache::set_capacity` | 7.0.0 | done |
| `mj_getCache` | `MjCache::current` | 7.0.0 | done |
| `mj_clearCache` | `MjCache::clear` | 7.0.0 | done |

### `mujoco.h`: Parse and compile

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mj_loadXML` | `MjModel::from_xml` | 7.0.0 | done |
| `mj_parseXML` | `MjSpec::from_xml` | 7.0.0 | done |
| `mj_parseXMLString` | `MjSpec::from_xml_string` | 7.0.0 | done |
| `mj_parse` | `MjSpec::from_parse` | 7.0.0 | done |
| `mj_encode` | `MjSpec::encode` | 7.0.0 | done |
| `mj_compile` | `MjSpec::compile` | 7.0.0 | done |
| `mj_copyBack` | `MjSpec::copy_back` | 8.1.0 | planned |
| `mj_recompile` | `MjSpec::recompile` | 8.1.0 | planned |
| `mj_loadTexture` | `MjModel::load_texture` | 7.0.0 | done |
| `mj_embedAssets` | `MjModel::to_embed_assets` | 7.0.0 | done |
| `mj_saveLastXML` | `MjModel::save_last_xml` | 7.0.0 | done |
| `mj_freeLastXML` | `free_last_xml` | 8.1.0 | planned |
| `mj_saveXMLString` | `MjSpec::save_xml_string` | 7.0.0 | done |
| `mj_saveXML` | `MjSpec::save_xml` | 7.0.0 | done |
| `mju_getXMLDependencies` | `mju_xml_dependencies` | 8.1.0 | planned |

### `mujoco.h`: Main simulation

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mj_step` | `MjData::step` | 7.0.0 | done |
| `mj_step1` | `MjData::step1` | 7.0.0 | done |
| `mj_step2` | `MjData::step2` | 7.0.0 | done |
| `mj_forward` | `MjData::forward` | 7.0.0 | done |
| `mj_inverse` | `MjData::inverse` | 7.0.0 | done |
| `mj_forwardSkip` | `MjData::forward_skip` | 7.0.0 | done |
| `mj_inverseSkip` | `MjData::inverse_skip` | 7.0.0 | done |

### `mujoco.h`: Initialization

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mj_defaultLROpt` | `MjLROpt::default` | 7.0.0 | done |
| `mj_defaultSolRefImp` | `default_sol_ref_imp` | 8.1.0 | planned |
| `mj_defaultOption` | `MjOption::default` | 7.0.0 | done |
| `mj_defaultVisual` | `MjVisual::default` | 7.0.0 | done |
| `mj_copyModel` | `MjModel::clone` | 7.0.0 | done |
| `mj_saveModel` | `MjModel::save_to_file` | 7.0.0 | done |
| `mj_loadModel` | `MjModel::from_mjb` | 7.0.0 | done |
| `mj_loadModelBuffer` | `MjModel::from_buffer` | 7.0.0 | done |
| `mj_deleteModel` | MjModel::drop (automatic) | 7.0.0 | done |
| `mj_sizeModel` | `MjModel::size` | 7.0.0 | done |
| `mj_makeData` | `MjData::new` | 7.0.0 | done |
| `mj_copyData` | `MjData::copy_to` | 7.0.0 | done |
| `mjv_copyData` | `MjData::copy_visual_to` | 7.0.0 | done |
| `mj_resetCtrl` | `MjData::reset_ctrl` | 8.0.0 | done |
| `mj_resetData` | `MjData::reset` | 7.0.0 | done |
| `mj_resetDataDebug` | `MjData::reset_debug` | 7.0.0 | done |
| `mj_resetDataKeyframe` | `MjData::reset_keyframe` | 7.0.0 | done |
| `mj_markStack` | not needed (Rust owns the memory) | - | n/a |
| `mj_freeStack` | not needed (Rust owns the memory) | - | n/a |
| `mj_stackAllocByte` | not needed (Rust owns the memory) | - | n/a |
| `mj_stackAllocNum` | not needed (Rust owns the memory) | - | n/a |
| `mj_stackAllocInt` | not needed (Rust owns the memory) | - | n/a |
| `mj_deleteData` | MjData::drop (automatic) | 7.0.0 | done |
| `mj_resetCallbacks` | `reset_callbacks` | 8.1.0 | planned |
| `mj_setConst` | `MjData::set_const` | 7.0.0 | done |
| `mj_setLengthRange` | `MjData::set_length_range` | 8.0.0 | done |
| `mj_makeSpec` | `MjSpec::new` | 7.0.0 | done |
| `mj_copySpec` | `MjSpec::clone` | 7.0.0 | done |
| `mj_deleteSpec` | MjSpec::drop (automatic) | 7.0.0 | done |
| `mjs_activatePlugin` | `MjSpec::activate_plugin` | 7.0.0 | done |
| `mjs_setDeepCopy` | attach methods (deep copy) | 7.0.0 | done |

### `mujoco.h`: Printing

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mj_printFormattedModel` | `MjModel::print_formatted` | 7.0.0 | done |
| `mj_printModel` | `MjModel::print` | 7.0.0 | done |
| `mj_printFormattedData` | `MjData::print_formatted` | 7.0.0 | done |
| `mj_printData` | `MjData::print` | 7.0.0 | done |
| `mju_printMat` | `mju_print_mat` | 8.1.0 | planned |
| `mju_printMatSparse` | `mju_print_mat_sparse` | 8.1.0 | planned |
| `mj_printSchema` | `print_schema` | 8.1.0 | planned |
| `mj_printScene` | `print_scene` | 8.1.0 | planned |
| `mj_printFormattedScene` | `print_formatted_scene` | 8.1.0 | planned |

### `mujoco.h`: Components

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mj_fwdKinematics` | `MjData::forward_kinematics` | 7.0.0 | done |
| `mj_fwdPosition` | `MjData::fwd_position` | 7.0.0 | done |
| `mj_fwdVelocity` | `MjData::fwd_velocity` | 7.0.0 | done |
| `mj_fwdActuation` | `MjData::fwd_actuation` | 7.0.0 | done |
| `mj_fwdAcceleration` | `MjData::fwd_acceleration` | 7.0.0 | done |
| `mj_fwdConstraint` | `MjData::fwd_constraint` | 7.0.0 | done |
| `mj_Euler` | `MjData::euler` | 7.0.0 | done |
| `mj_RungeKutta` | `MjData::runge_kutta` | 7.0.0 | done |
| `mj_implicit` | `MjData::implicit` | 7.0.0 | done |
| `mj_invPosition` | `MjData::inv_position` | 7.0.0 | done |
| `mj_invVelocity` | `MjData::inv_velocity` | 7.0.0 | done |
| `mj_invConstraint` | `MjData::inv_constraint` | 7.0.0 | done |
| `mj_compareFwdInv` | `MjData::compare_fwd_inv` | 7.0.0 | done |

### `mujoco.h`: Sub components

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mj_sensorPos` | `MjData::sensor_pos` | 7.0.0 | done |
| `mj_sensorVel` | `MjData::sensor_vel` | 7.0.0 | done |
| `mj_sensorAcc` | `MjData::sensor_acc` | 7.0.0 | done |
| `mj_energyPos` | `MjData::energy_pos` | 7.0.0 | done |
| `mj_energyVel` | `MjData::energy_vel` | 7.0.0 | done |
| `mj_checkPos` | `MjData::check_pos` | 7.0.0 | done |
| `mj_checkVel` | `MjData::check_vel` | 7.0.0 | done |
| `mj_checkAcc` | `MjData::check_acc` | 7.0.0 | done |
| `mj_kinematics` | `MjData::kinematics` | 7.0.0 | done |
| `mj_comPos` | `MjData::com_pos` | 7.0.0 | done |
| `mj_camlight` | `MjData::camlight` | 7.0.0 | done |
| `mj_flex` | `MjData::flex_comp` | 7.0.0 | done |
| `mj_tendon` | `MjData::tendon_comp` | 7.0.0 | done |
| `mj_transmission` | `MjData::transmission` | 7.0.0 | done |
| `mj_crb` | `MjData::crb_comp` | 7.0.0 | done |
| `mj_makeM` | `MjData::make_m` | 7.0.0 | done |
| `mj_factorM` | `MjData::factor_m` | 7.0.0 | done |
| `mj_solveM` | `MjData::solve_m` | 8.0.0 | done |
| `mj_solveM2` | `MjData::solve_m2` | 8.0.0 | done |
| `mj_comVel` | `MjData::com_vel` | 7.0.0 | done |
| `mj_passive` | `MjData::passive` | 7.0.0 | done |
| `mj_subtreeVel` | `MjData::subtree_vel` | 7.0.0 | done |
| `mj_rne` | `MjData::rne_into` | 7.0.0 | done |
| `mj_rnePostConstraint` | `MjData::rne_post_constraint` | 7.0.0 | done |
| `mj_maxContact` | `MjModel::max_contacts` | 7.0.0 | done |
| `mj_collision` | `MjData::collision` | 7.0.0 | done |
| `mj_makeConstraint` | `MjData::make_constraint` | 7.0.0 | done |
| `mj_island` | `MjData::island` | 7.0.0 | done |
| `mj_projectConstraint` | `MjData::project_constraint` | 7.0.0 | done |
| `mj_referenceConstraint` | `MjData::reference_constraint` | 7.0.0 | done |
| `mj_constraintUpdate` | `MjData::constraint_update` | 7.0.0 | done |

### `mujoco.h`: Support

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mj_stateSize` | `MjModel::state_size` | 7.0.0 | done |
| `mj_getState` | `MjData::read_state_into` | 7.0.0 | done |
| `mj_extractState` | `MjModel::extract_state` | 7.0.0 | done |
| `mj_setState` | `MjData::set_state` | 7.0.0 | done |
| `mj_copyState` | `MjData::copy_state_from_data` | 7.0.0 | done |
| `mj_readCtrl` | `MjData::read_ctrl` | 7.0.0 | done |
| `mj_readSensor` | `MjData::read_sensor` | 7.0.0 | done |
| `mj_initCtrlHistory` | `MjData::init_ctrl_history` | 7.0.0 | done |
| `mj_initSensorHistory` | `MjData::init_sensor_history` | 7.0.0 | done |
| `mj_setKeyframe` | `MjData::save_keyframe` | 7.0.0 | done |
| `mj_addContact` | `MjData::add_contact` | 7.0.0 | done |
| `mj_isPyramidal` | `MjModel::is_pyramidal` | 7.0.0 | done |
| `mj_isSparse` | `MjModel::is_sparse` | 7.0.0 | done |
| `mj_isDual` | `MjModel::is_dual` | 7.0.0 | done |
| `mj_mulJacVec` | `MjData::mul_jac_vec` | 8.0.0 | done |
| `mj_mulJacTVec` | `MjData::mul_jac_t_vec` | 8.0.0 | done |
| `mj_jac` | `MjData::jac` | 7.0.0 | done |
| `mj_jacBody` | `MjData::jac_body` | 7.0.0 | done |
| `mj_jacBodyCom` | `MjData::jac_body_com` | 7.0.0 | done |
| `mj_jacSubtreeCom` | `MjData::jac_subtree_com_into` | 7.0.0 | done |
| `mj_jacGeom` | `MjData::jac_geom` | 7.0.0 | done |
| `mj_jacSite` | `MjData::jac_site` | 7.0.0 | done |
| `mj_jacPointAxis` | `MjData::jac_point_axis` | 8.0.0 | done |
| `mj_jacDot` | `MjData::jac_dot` | 8.0.0 | done |
| `mj_angmomMat` | `MjData::angmom_mat_into` | 7.0.0 | done |
| `mj_name2id` | `MjModel::name_to_id` | 7.0.0 | done |
| `mj_id2name` | `MjModel::id_to_name` | 7.0.0 | done |
| `mj_actuatorInputName` | `MjModel::actuator_input_name` | 7.0.0 | done |
| `mj_fullM` | `MjData::full_m` | 7.0.0 | done |
| `mj_mulM` | `MjData::mul_m` | 8.0.0 | done |
| `mj_mulM2` | `MjData::mul_m2` | 8.0.0 | done |
| `mj_addM` | `MjData::add_m` | 8.0.0 | done |
| `mj_applyFT` | `MjData::apply_ft` | 7.0.0 | done |
| `mj_objectVelocity` | `MjData::object_velocity` | 7.0.0 | done |
| `mj_objectAcceleration` | `MjData::object_acceleration` | 7.0.0 | done |
| `mj_geomDistance` | `MjData::geom_distance` | 7.0.0 | done |
| `mj_insideSite` | `MjData::is_point_inside_site` | 7.0.0 | done |
| `mj_contactForce` | `MjData::contact_force` | 7.0.0 | done |
| `mj_differentiatePos` | `MjModel::differentiate_pos_into` | 7.0.0 | done |
| `mj_integratePos` | `MjModel::integrate_pos` | 7.0.0 | done |
| `mj_normalizeQuat` | `MjModel::normalize_quat` | 7.0.0 | done |
| `mj_local2Global` | `MjData::local_to_global` | 7.0.0 | done |
| `mj_getTotalmass` | `MjModel::totalmass` | 7.0.0 | done |
| `mj_setTotalmass` | `MjModel::set_totalmass` | 7.0.0 | done |
| `mj_getPluginConfig` | `MjModel::plugin_config` | 8.0.0 | done |
| `mj_loadPluginLibrary` | `load_plugin_library` | 7.0.0 | done |
| `mj_loadAllPluginLibraries` | `load_all_plugin_libraries` | 7.0.0 | done |
| `mj_version` | mujoco_version (checked on load) | 7.0.0 | done |
| `mj_versionString` | `mujoco_version` | 7.0.0 | done |

### `mujoco.h`: Ray casting

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mj_ray` | `MjData::ray` | 7.0.0 | done |
| `mj_multiRay` | `MjData::multi_ray` | 7.0.0 | done |
| `mj_rayHfield` | `MjData::ray_hfield` | 7.0.0 | done |
| `mj_rayMesh` | `MjData::ray_mesh` | 7.0.0 | done |
| `mju_rayGeom` | `mju_ray_geom` | 7.0.0 | done |
| `mj_rayFlex` | `MjData::ray_flex` | 7.0.0 | done |
| `mju_raySkin` | `mju_ray_skin` | 8.0.0 | done |

### `mujoco.h`: Interaction

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjv_defaultCamera` | `MjvCamera::default` | 7.0.0 | done |
| `mjv_defaultFreeCamera` | `MjvCamera::new_free` | 7.0.0 | done |
| `mjv_defaultPerturb` | `MjvPerturb::default` | 7.0.0 | done |
| `mjv_room2model` | `MjvScene::room2model` | 8.1.0 | planned |
| `mjv_model2room` | `MjvScene::model2room` | 8.1.0 | planned |
| `mjv_cameraInModel` | `MjvScene::camera_in_model` | 8.1.0 | planned |
| `mjv_cameraInRoom` | `MjvScene::camera_in_room` | 8.1.0 | planned |
| `mjv_frustumHeight` | `MjvScene::frustum_height` | 8.1.0 | planned |
| `mjv_alignToCamera` | `MjvScene::align_to_camera` | 8.1.0 | planned |
| `mjv_moveCamera` | `MjvCamera::move_` | 7.0.0 | done |
| `mjv_movePerturb` | `MjvPerturb::move_` | 7.0.0 | done |
| `mjv_moveModel` | `MjvScene::move_model` | 8.1.0 | planned |
| `mjv_initPerturb` | `MjvPerturb::start` | 7.0.0 | done |
| `mjv_applyPerturbPose` | `MjvPerturb::apply` | 7.0.0 | done |
| `mjv_applyPerturbForce` | `MjvPerturb::apply` | 7.0.0 | done |
| `mjv_averageCamera` | `MjvGLCamera::average_camera` | 7.0.0 | done |
| `mjv_camera2GLCamera` | `MjvGLCamera::from_camera` | 8.1.0 | planned |
| `mjv_select` | `MjvScene::find_selection` | 7.0.0 | done |

### `mujoco.h`: Visualization

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjv_defaultOption` | `MjvOption::default` | 7.0.0 | done |
| `mjv_defaultFigure` | `MjvFigure::new_boxed` | 7.0.0 | done |
| `mjv_initGeom` | `MjvScene::create_geom` | 7.0.0 | done |
| `mjv_connector` | `MjvGeom::connect` | 7.0.0 | done |
| `mjv_defaultScene` | `MjvScene::new` | 7.0.0 | done |
| `mjv_makeScene` | `MjvScene::new` | 7.0.0 | done |
| `mjv_freeScene` | MjvScene::drop (automatic) | 7.0.0 | done |
| `mjv_updateScene` | `MjvScene::update_with_catmask` | 7.0.0 | done |
| `mjv_copyModel` | `MjvScene::copy_model` | 8.1.0 | planned |
| `mjv_addGeoms` | `MjvScene::add_geoms` | 8.1.0 | planned |
| `mjv_makeLights` | `MjvScene::make_lights` | 8.1.0 | planned |
| `mjv_updateCamera` | `MjvScene::update_camera` | 8.1.0 | planned |
| `mjv_updateSkin` | `MjvScene::update_skin` | 8.1.0 | planned |
| `mjv_cameraFrame` | `MjvCamera::frame` | 7.0.0 | done |
| `mjv_cameraFrustum` | `MjvCamera::frustum` | 7.0.0 | done |

### `mujoco.h`: OpenGL rendering

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjr_defaultContext` | `MjrContext::new` | 7.0.0 | done |
| `mjr_defaultRendererInfo` | `MjrContext::default_renderer_info` | 8.1.0 | planned |
| `mjr_getRendererInfo` | `MjrContext::renderer_info` | 8.1.0 | planned |
| `mjr_makeContext` | `MjrContext::new` | 7.0.0 | done |
| `mjr_changeFont` | `MjrContext::change_font` | 7.0.0 | done |
| `mjr_addAux` | `MjrContext::add_aux` | 7.0.0 | done |
| `mjr_freeContext` | MjrContext::drop (automatic) | 7.0.0 | done |
| `mjr_resizeOffscreen` | `MjrContext::resize_offscreen` | 7.0.0 | done |
| `mjr_uploadTexture` | `MjrContext::upload_texture` | 7.0.0 | done |
| `mjr_uploadMesh` | `MjrContext::upload_mesh` | 7.0.0 | done |
| `mjr_uploadHField` | `MjrContext::upload_hfield` | 7.0.0 | done |
| `mjr_restoreBuffer` | `MjrContext::restore_buffer` | 7.0.0 | done |
| `mjr_setBuffer` | `MjrContext::set_buffer` | 7.0.0 | done |
| `mjr_readPixels` | `MjrContext::read_pixels` | 7.0.0 | done |
| `mjr_drawPixels` | `MjrContext::draw_pixels` | 8.1.0 | planned |
| `mjr_blitBuffer` | `MjrContext::blit_buffer` | 8.1.0 | planned |
| `mjr_setAux` | `MjrContext::set_aux` | 7.0.0 | done |
| `mjr_blitAux` | `MjrContext::blit_aux` | 8.1.0 | planned |
| `mjr_text` | `MjrContext::text` | 8.1.0 | planned |
| `mjr_overlay` | `MjrContext::overlay` | 7.0.0 | done |
| `mjr_maxViewport` | `MjrContext::max_viewport` | 8.1.0 | planned |
| `mjr_rectangle` | `MjrContext::rectangle` | 8.1.0 | planned |
| `mjr_label` | `MjrContext::label` | 8.1.0 | planned |
| `mjr_figure` | `MjvFigure::draw` | 7.0.0 | done |
| `mjr_render` | `MjvScene::render` | 7.0.0 | done |
| `mjr_finish` | `MjrContext::finish` | 8.1.0 | planned |
| `mjr_getError` | `MjrContext::error` | 8.1.0 | planned |
| `mjr_findRect` | `MjrContext::find_rect` | 8.1.0 | planned |

### `mujoco.h`: UI framework

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjui_themeSpacing` | `MjUi::theme_spacing` | 8.2.0 | planned |
| `mjui_themeColor` | `MjUi::theme_color` | 8.2.0 | planned |
| `mjui_add` | `MjUi::add` | 8.2.0 | planned |
| `mjui_addToSection` | `MjUi::add_to_section` | 8.2.0 | planned |
| `mjui_resize` | `MjUi::resize` | 8.2.0 | planned |
| `mjui_update` | `MjUi::update` | 8.2.0 | planned |
| `mjui_event` | `MjUi::event` | 8.2.0 | planned |
| `mjui_render` | `MjUi::render` | 8.2.0 | planned |

### `mujoco.h`: Error and memory

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mju_error` | `log_error` | 7.0.0 | done |
| `mju_warning` | `log_warning` | 7.0.0 | done |
| `mju_clearHandlers` | `mju_clear_handlers` | 8.1.0 | planned |
| `mju_setLogHandler` | `install_logging_hook` | 7.0.0 | done |
| `mju_getLogConfig` | `log_config` | 7.0.0 | done |
| `mju_setLogConfig` | `set_log_config` | 7.0.0 | done |
| `mju_info` | `log_info` | 7.0.0 | done |
| `mju_message` | `log_message` | 7.0.0 | done |
| `mju_malloc` | not needed (Rust owns the memory) | - | n/a |
| `mju_free` | internal (save and texture buffers) | 7.0.0 | done |
| `mj_warning` | `warning` | 8.1.0 | planned |
| `mju_writeLog` | `mju_write_log` | 8.1.0 | planned |
| `mjs_getError` | `MjEditError` | 7.0.0 | done |
| `mjs_getTimer` | `MjSpec::timer` | 7.0.0 | done |
| `mjs_isWarning` | `MjSpec::is_warning` | 8.1.0 | planned |
| `mjs_numWarnings` | `MjSpec::num_warnings` | 7.0.0 | done |
| `mjs_getWarning` | `MjSpec::warning` | 7.0.0 | done |

### `mujoco.h`: Vector math

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mju_zero3` | `mju_zero_3` | 7.0.0 | done |
| `mju_copy3` | `mju_copy_3` | 7.0.0 | done |
| `mju_scl3` | `mju_scl_3` | 7.0.0 | done |
| `mju_add3` | `mju_add_3` | 7.0.0 | done |
| `mju_sub3` | `mju_sub_3` | 7.0.0 | done |
| `mju_addTo3` | `mju_add_to_3` | 7.0.0 | done |
| `mju_subFrom3` | `mju_sub_from_3` | 7.0.0 | done |
| `mju_addToScl3` | `mju_add_to_scl_3` | 7.0.0 | done |
| `mju_addScl3` | `mju_add_scl_3` | 7.0.0 | done |
| `mju_normalize3` | `mju_normalize_3` | 7.0.0 | done |
| `mju_norm3` | `mju_norm_3` | 7.0.0 | done |
| `mju_dot3` | `mju_dot_3` | 7.0.0 | done |
| `mju_dist3` | `mju_dist_3` | 7.0.0 | done |
| `mju_mulMatVec3` | `mju_mul_mat_vec_3` | 7.0.0 | done |
| `mju_mulMatTVec3` | `mju_mul_mat_t_vec_3` | 7.0.0 | done |
| `mju_cross` | `mju_cross` | 7.0.0 | done |
| `mju_zero4` | `mju_zero_4` | 7.0.0 | done |
| `mju_unit4` | `mju_unit_4` | 7.0.0 | done |
| `mju_copy4` | `mju_copy_4` | 7.0.0 | done |
| `mju_normalize4` | `mju_normalize_4` | 7.0.0 | done |
| `mju_zero` | `mju_zero` | 7.0.0 | done |
| `mju_fill` | `mju_fill` | 7.0.0 | done |
| `mju_copy` | `mju_copy` | 7.0.0 | done |
| `mju_sum` | `mju_sum` | 7.0.0 | done |
| `mju_L1` | `mju_l1` | 7.0.0 | done |
| `mju_scl` | `mju_scl` | 7.0.0 | done |
| `mju_add` | `mju_add` | 7.0.0 | done |
| `mju_sub` | `mju_sub` | 7.0.0 | done |
| `mju_addTo` | `mju_add_to` | 7.0.0 | done |
| `mju_subFrom` | `mju_sub_from` | 7.0.0 | done |
| `mju_addToScl` | `mju_add_to_scl` | 7.0.0 | done |
| `mju_addScl` | `mju_add_scl` | 7.0.0 | done |
| `mju_normalize` | `mju_normalize` | 7.0.0 | done |
| `mju_norm` | `mju_norm` | 7.0.0 | done |
| `mju_dot` | `mju_dot` | 7.0.0 | done |
| `mju_mulMatVec` | `mju_mul_mat_vec` | 7.0.0 | done |
| `mju_mulMatTVec` | `mju_mul_mat_t_vec` | 7.0.0 | done |
| `mju_mulVecMatVec` | `mju_mul_vec_mat_vec` | 7.0.0 | done |
| `mju_transpose` | `mju_transpose` | 7.0.0 | done |
| `mju_symmetrize` | `mju_symmetrize` | 7.0.0 | done |
| `mju_eye` | `mju_eye` | 7.0.0 | done |
| `mju_mulMatMat` | `mju_mul_mat_mat` | 7.0.0 | done |
| `mju_mulMatMatT` | `mju_mul_mat_mat_t` | 7.0.0 | done |
| `mju_mulMatTMat` | `mju_mul_mat_t_mat` | 7.0.0 | done |
| `mju_sqrMatTD` | `mju_sqr_mat_td` | 7.0.0 | done |
| `mju_transformSpatial` | `mju_transform_spatial` | 7.0.0 | done |

### `mujoco.h`: Sparse math

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mju_dense2sparse` | `mju_dense2sparse` | 8.0.0 | done |
| `mju_sparse2dense` | `mju_sparse2dense` | 8.0.0 | done |
| `mju_sym2dense` | `mju_sym2dense` | 7.0.0 | done |

### `mujoco.h`: Quaternions

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mju_rotVecQuat` | `mju_rot_vec_quat` | 7.0.0 | done |
| `mju_negQuat` | `mju_neg_quat` | 7.0.0 | done |
| `mju_mulQuat` | `mju_mul_quat` | 7.0.0 | done |
| `mju_mulQuatAxis` | `mju_mul_quat_axis` | 7.0.0 | done |
| `mju_axisAngle2Quat` | `mju_axis_angle_2_quat` | 7.0.0 | done |
| `mju_quat2Vel` | `mju_quat_2_vel` | 7.0.0 | done |
| `mju_subQuat` | `mju_sub_quat` | 7.0.0 | done |
| `mju_quat2Mat` | `mju_quat_2_mat` | 7.0.0 | done |
| `mju_mat2Quat` | `mju_mat_2_quat` | 7.0.0 | done |
| `mju_derivQuat` | `mju_deriv_quat` | 7.0.0 | done |
| `mju_quatIntegrate` | `mju_quat_integrate` | 7.0.0 | done |
| `mju_quatZ2Vec` | `mju_quat_z2_vec` | 7.0.0 | done |
| `mju_mat2Rot` | `mju_mat_2_rot` | 7.0.0 | done |
| `mju_euler2Quat` | `mju_euler_2_quat` | 7.0.0 | done |

### `mujoco.h`: Poses

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mju_mulPose` | `mju_mul_pose` | 7.0.0 | done |
| `mju_negPose` | `mju_neg_pose` | 7.0.0 | done |
| `mju_trnVecPose` | `mju_trn_vec_pose` | 7.0.0 | done |

### `mujoco.h`: Decompositions / Solvers

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mju_cholFactor` | `mju_chol_factor` | 8.0.0 | done |
| `mju_cholSolve` | `mju_chol_solve` | 8.0.0 | done |
| `mju_cholUpdate` | `mju_chol_update` | 8.0.0 | done |
| `mju_cholFactorBand` | `mju_chol_factor_band` | 8.0.0 | done |
| `mju_cholSolveBand` | `mju_chol_solve_band` | 8.0.0 | done |
| `mju_band2Dense` | `mju_band_2_dense` | 8.0.0 | done |
| `mju_dense2Band` | `mju_dense_2_band` | 8.0.0 | done |
| `mju_bandMulMatVec` | `mju_band_mul_mat_vec` | 8.0.0 | done |
| `mju_bandDiag` | `mju_band_diag` | 7.0.0 | done |
| `mju_eig3` | `mju_eig_3` | 7.0.0 | done |
| `mju_boxQP` | `mju_box_qp` | 8.0.0 | done |
| `mju_boxQPmalloc` | not needed (Rust owns the memory) | - | n/a |
| `mju_QP` | `MjQp::solve` | 8.0.0 | done |

### `mujoco.h`: Miscellaneous

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mju_muscleGain` | `mju_muscle_gain` | 7.0.0 | done |
| `mju_muscleBias` | `mju_muscle_bias` | 7.0.0 | done |
| `mju_muscleDynamics` | `mju_muscle_dynamics` | 7.0.0 | done |
| `mju_encodePyramid` | `mju_encode_pyramid` | 8.0.0 | done |
| `mju_decodePyramid` | `mju_decode_pyramid` | 8.0.0 | done |
| `mju_springDamper` | `mju_spring_damper` | 7.0.0 | done |
| `mju_min` | `mju_min` | 7.0.0 | done |
| `mju_max` | `mju_max` | 7.0.0 | done |
| `mju_clip` | `mju_clip` | 7.0.0 | done |
| `mju_sign` | `mju_sign` | 7.0.0 | done |
| `mju_round` | `mju_round` | 7.0.0 | done |
| `mju_type2Str` | `mju_type_2_str` | 8.0.0 | done |
| `mju_str2Type` | `mju_str_2_type` | 8.0.0 | done |
| `mju_writeNumBytes` | `mju_write_num_bytes` | 8.0.0 | done |
| `mju_warningText` | `mju_warning_text` | 8.0.0 | done |
| `mju_isBad` | `mju_is_bad` | 7.0.0 | done |
| `mju_isZero` | `mju_is_zero` | 8.0.0 | done |
| `mju_standardNormal` | `mju_standard_normal` | 8.0.0 | done |
| `mju_f2n` | `mju_f_2_n` | 8.0.0 | done |
| `mju_n2f` | `mju_n_2_f` | 8.0.0 | done |
| `mju_d2n` | `mju_d_2_n` | 8.0.0 | done |
| `mju_n2d` | `mju_n_2_d` | 8.0.0 | done |
| `mju_insertionSort` | `mju_insertion_sort` | 8.0.0 | done |
| `mju_insertionSortInt` | `mju_insertion_sort_int` | 8.0.0 | done |
| `mju_Halton` | `mju_halton` | 7.0.0 | done |
| `mju_strncpy` | not needed (Rust owns the memory) | - | n/a |
| `mju_sigmoid` | `mju_sigmoid` | 7.0.0 | done |

### `mujoco.h`: Signed Distance Functions

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjc_getSDF` | `MjSdf::parent_sdf` | 8.1.0 | planned |
| `mjc_distance` | `MjSdf::distance` | 8.1.0 | planned |
| `mjc_gradient` | `MjSdf::gradient` | 8.1.0 | planned |

### `mujoco.h`: Derivatives

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjd_transitionFD` | `MjData::transition_fd` | 8.0.0 | done |
| `mjd_inverseFD` | `MjData::inverse_fd` | 8.0.0 | done |
| `mjd_subQuat` | `mjd_sub_quat` | 7.0.0 | done |
| `mjd_quatIntegrate` | `mjd_quat_integrate` | 7.0.0 | done |

### `mujoco.h`: Plugins

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjp_defaultPlugin` | `default_plugin` | 8.1.0 | planned |
| `mjp_registerPlugin` | `register_plugin` | 8.1.0 | planned |
| `mjp_pluginCount` | `plugin_count` | 8.1.0 | planned |
| `mjp_getPlugin` | `plugin` | 8.1.0 | planned |
| `mjp_getPluginAtSlot` | `plugin_at_slot` | 8.1.0 | planned |
| `mjp_defaultProvider` | `default_provider` | 8.1.0 | planned |
| `mjp_registerProvider` | `register_provider` | 8.1.0 | planned |
| `mjp_providerCount` | `provider_count` | 8.1.0 | planned |
| `mjp_findProvider` | `find_provider` | 8.1.0 | planned |
| `mjp_getProviderAtSlot` | `provider_at_slot` | 8.1.0 | planned |
| `mjp_registerDecoder` | `register_decoder` | 8.1.0 | planned |
| `mjp_defaultDecoder` | `default_decoder` | 8.1.0 | planned |
| `mjp_findDecoder` | `find_decoder` | 8.1.0 | planned |
| `mjp_registerEncoder` | `register_encoder` | 8.1.0 | planned |
| `mjp_defaultEncoder` | `default_encoder` | 8.1.0 | planned |
| `mjp_findEncoder` | `find_encoder` | 8.1.0 | planned |
| `mjp_registerArchiveProvider` | `register_archive_provider` | 8.1.0 | planned |
| `mjp_findArchiveProvider` | `find_archive_provider` | 8.1.0 | planned |
| `mjp_archiveProviderCount` | `archive_provider_count` | 8.1.0 | planned |

### `mujoco.h`: Resources

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mju_openResource` | `mju_open_resource` | 8.1.0 | planned |
| `mju_closeResource` | `mju_close_resource` | 8.1.0 | planned |
| `mju_readResource` | `mju_read_resource` | 8.1.0 | planned |
| `mju_writeResource` | `mju_write_resource` | 8.1.0 | planned |
| `mju_getResourceDir` | `mju_resource_dir` | 8.1.0 | planned |
| `mju_isModifiedResource` | `mju_is_modified_resource` | 8.1.0 | planned |
| `mju_decodeResource` | `mju_decode_resource` | 8.1.0 | planned |

### `mujoco.h`: Threads

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mju_threadpool` | `MjData::set_threadpool` | 7.0.0 | done |

### `mujoco.h`: Attachment

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjs_attach` | attach methods of MjsBody, MjsFrame and MjsSite | 7.0.0 | done |

### `mujoco.h`: Tree elements

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjs_addBody` | `MjsBody::add_body` | 7.0.0 | done |
| `mjs_addSite` | `MjsBody::add_site` | 7.0.0 | done |
| `mjs_addJoint` | `MjsBody::add_joint` | 7.0.0 | done |
| `mjs_addFreeJoint` | `MjsBody::add_free_joint` | 7.0.0 | done |
| `mjs_addGeom` | `MjsBody::add_geom` | 7.0.0 | done |
| `mjs_addCamera` | `MjsBody::add_camera` | 7.0.0 | done |
| `mjs_addLight` | `MjsBody::add_light` | 7.0.0 | done |
| `mjs_addFrame` | `MjsBody::add_frame` | 7.0.0 | done |
| `mjs_delete` | `SpecItem::delete` | 7.0.0 | done |

### `mujoco.h`: Non-tree elements

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjs_addActuator` | `MjSpec::add_actuator` | 7.0.0 | done |
| `mjs_addSensor` | `MjSpec::add_sensor` | 7.0.0 | done |
| `mjs_addFlex` | `MjSpec::add_flex` | 7.0.0 | done |
| `mjs_addFlexDefault` | `MjSpec::add_flex_with_class` | 8.0.0 | done |
| `mjs_makeFlex` | `MjsBody::add_flexcomp` | 7.0.0 | done |
| `mjs_makeFlexDefault` | `MjsBody::add_flexcomp_with_class` | 8.0.0 | done |
| `mjs_addPair` | `MjSpec::add_pair` | 7.0.0 | done |
| `mjs_addExclude` | `MjSpec::add_exclude` | 7.0.0 | done |
| `mjs_addEquality` | `MjSpec::add_equality` | 7.0.0 | done |
| `mjs_addTendon` | `MjSpec::add_tendon` | 7.0.0 | done |
| `mjs_wrapSite` | `MjsTendon::wrap_site` | 7.0.0 | done |
| `mjs_wrapGeom` | `MjsTendon::wrap_geom` | 7.0.0 | done |
| `mjs_wrapJoint` | `MjsTendon::wrap_joint` | 7.0.0 | done |
| `mjs_wrapPulley` | `MjsTendon::wrap_pulley` | 7.0.0 | done |
| `mjs_addNumeric` | `MjSpec::add_numeric` | 7.0.0 | done |
| `mjs_addText` | `MjSpec::add_text` | 7.0.0 | done |
| `mjs_addTuple` | `MjSpec::add_tuple` | 7.0.0 | done |
| `mjs_addKey` | `MjSpec::add_key` | 7.0.0 | done |
| `mjs_addPlugin` | `MjSpec::add_plugin` | 7.0.0 | done |
| `mjs_addDefault` | `MjSpec::add_default` | 7.0.0 | done |

### `mujoco.h`: Set actuator parameters

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjs_setToMotor` | `MjsActuator::set_to_motor` | 7.0.0 | done |
| `mjs_setToPosition` | `MjsActuator::set_to_position` | 7.0.0 | done |
| `mjs_setToIntVelocity` | `MjsActuator::set_to_int_velocity` | 7.0.0 | done |
| `mjs_setToVelocity` | `MjsActuator::set_to_velocity` | 7.0.0 | done |
| `mjs_setToOrientation` | `MjsActuator::set_to_orientation` | 7.0.0 | done |
| `mjs_setToPID` | `MjsActuator::set_to_pid` | 7.0.0 | done |
| `mjs_setToDamper` | `MjsActuator::set_to_damper` | 7.0.0 | done |
| `mjs_setToCylinder` | `MjsActuator::set_to_cylinder` | 7.0.0 | done |
| `mjs_setToMuscle` | `MjsActuator::set_to_muscle` | 7.0.0 | done |
| `mjs_setToAdhesion` | `MjsActuator::set_to_adhesion` | 7.0.0 | done |
| `mjs_setToDCMotor` | `MjsActuator::set_to_dc_motor` | 7.0.0 | done |

### `mujoco.h`: Assets

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjs_addMesh` | `MjSpec::add_mesh` | 7.0.0 | done |
| `mjs_addHField` | `MjSpec::add_hfield` | 7.0.0 | done |
| `mjs_addSkin` | `MjSpec::add_skin` | 7.0.0 | done |
| `mjs_addTexture` | `MjSpec::add_texture` | 7.0.0 | done |
| `mjs_addMaterial` | `MjSpec::add_material` | 7.0.0 | done |
| `mjs_makeMesh` | `MjSpec::make_mesh` | 8.1.0 | planned |

### `mujoco.h`: Find and get utilities

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjs_getSpec` | internal (owner check) | 7.0.0 | done |
| `mjs_getOriginSpec` | `MjSpec::origin_spec` | 8.1.0 | planned |
| `mjs_getCompiler` | `MjSpec::compiler` | 8.1.0 | planned |
| `mjs_findSpec` | `MjSpec::find_spec` | 8.1.0 | planned |
| `mjs_findBody` | `MjSpec::body` | 7.0.0 | done |
| `mjs_findElement` | MjSpec::geom, MjSpec::joint, ... | 7.0.0 | done |
| `mjs_findChild` | `MjsBody::child` | 7.0.0 | done |
| `mjs_getParent` | internal (owner check) | 7.0.0 | done |
| `mjs_getFrame` | `MjSpec::frame` | 8.1.0 | planned |
| `mjs_findFrame` | `MjSpec::frame` | 7.0.0 | done |
| `mjs_getDefault` | default (all spec items) | 7.0.0 | done |
| `mjs_findDefault` | `MjSpec::default` | 7.0.0 | done |
| `mjs_getSpecDefault` | `MjSpec::spec_default` | 8.1.0 | planned |
| `mjs_getId` | id (all spec items) | 7.0.0 | done |
| `mjs_firstChild` | MjsBody::geom_iter, ... | 7.0.0 | done |
| `mjs_nextChild` | MjsBody::geom_iter, ... | 7.0.0 | done |
| `mjs_firstElement` | MjSpec::geom_iter, ... | 7.0.0 | done |
| `mjs_nextElement` | MjSpec::geom_iter, ... | 7.0.0 | done |
| `mjs_getWrapTarget` | `MjSpec::wrap_target` | 8.1.0 | planned |
| `mjs_getWrapSideSite` | `MjsWrap::side_site` | 7.0.0 | done |
| `mjs_getWrapDivisor` | `MjsWrap::divisor` | 7.0.0 | done |
| `mjs_getWrapCoef` | `MjsWrap::coef` | 7.0.0 | done |

### `mujoco.h`: Attribute setters

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjs_setName` | set_name (all spec items) | 7.0.0 | done |
| `mjs_setBuffer` | field setters of the spec items | 7.0.0 | done |
| `mjs_setString` | field setters of the spec items | 7.0.0 | done |
| `mjs_setStringVec` | field setters of the spec items | 7.0.0 | done |
| `mjs_setInStringVec` | field setters of the spec items | 7.0.0 | done |
| `mjs_appendString` | field setters of the spec items | 7.0.0 | done |
| `mjs_setInt` | field setters of the spec items | 7.0.0 | done |
| `mjs_appendIntVec` | field setters of the spec items | 7.0.0 | done |
| `mjs_setFloat` | field setters of the spec items | 7.0.0 | done |
| `mjs_appendFloatVec` | field setters of the spec items | 7.0.0 | done |
| `mjs_setDouble` | field setters of the spec items | 7.0.0 | done |
| `mjs_setPluginAttributes` | `MjSpec::set_plugin_attributes` | 8.1.0 | planned |

### `mujoco.h`: Attribute getters

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjs_getName` | name (all spec items) | 7.0.0 | done |
| `mjs_getString` | field getters of the spec items | 7.0.0 | done |
| `mjs_getInStringVec` | field getters of the spec items | 8.0.0 | done |
| `mjs_getDouble` | field getters of the spec items | 7.0.0 | done |
| `mjs_getWrapNum` | `MjsTendon::wrap_num` | 7.0.0 | done |
| `mjs_getWrap` | `MjsTendon::wrap` | 7.0.0 | done |
| `mjs_getPluginAttributes` | `MjSpec::plugin_attributes` | 8.1.0 | planned |

### `mujoco.h`: Spec utilities

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjs_setDefault` | set_default (all spec items) | 7.0.0 | done |
| `mjs_setFrame` | set_frame (tree items) | 7.0.0 | done |
| `mjs_resolveOrientation` | `MjSpec::resolve_orientation` | 8.1.0 | planned |
| `mjs_fuseStatic` | `MjSpec::fuse_static` | 7.0.0 | done |
| `mjs_discardVisual` | `MjSpec::discard_visual` | 7.0.0 | done |
| `mjs_dedupAssets` | `MjSpec::dedup_assets` | 7.0.0 | done |
| `mjs_adoptInertial` | `MjsBody::adopt_inertial` | 7.0.0 | done |
| `mjs_bodyToFrame` | `MjSpec::body_to_frame` | 8.1.0 | planned |
| `mjs_setUserValue` | set_user_value (all spec items) | 7.0.0 | done |
| `mjs_setUserValueWithCleanup` | set_user_value (all spec items) | 7.0.0 | done |
| `mjs_getUserValue` | user_value (all spec items) | 7.0.0 | done |
| `mjs_deleteUserValue` | remove_user_value (all spec items) | 7.0.0 | done |
| `mjs_sensorDim` | `MjSpec::sensor_dim` | 8.1.0 | planned |

### `mujoco.h`: Element initialization

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjs_defaultSpec` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultOrientation` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultBody` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultFrame` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultJoint` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultGeom` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultSite` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultCamera` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultLight` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultFlex` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultMesh` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultHField` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultSkin` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultTexture` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultMaterial` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultPair` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultEquality` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultTendon` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultActuator` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultSensor` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultNumeric` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultText` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultTuple` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultKey` | internal (applied by the add methods) | 7.0.0 | done |
| `mjs_defaultPlugin` | internal (applied by the add methods) | 7.0.0 | done |

### `mujoco.h`: Element casting

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjs_asBody` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asGeom` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asJoint` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asSite` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asCamera` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asLight` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asFrame` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asActuator` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asSensor` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asFlex` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asPair` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asEquality` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asExclude` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asTendon` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asNumeric` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asText` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asTuple` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asKey` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asMesh` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asHField` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asSkin` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asTexture` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asMaterial` | internal (typed lookup and iterators) | 7.0.0 | done |
| `mjs_asPlugin` | internal (typed lookup and iterators) | 7.0.0 | done |

### `mjbatch.h`: Batched simulation

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjb_defaultConfig` | `MjBatch::default_config` | 8.2.0 | planned |
| `mjb_makeBatch` | `MjBatch::make_batch` | 8.2.0 | planned |
| `mjb_deleteBatch` | `MjBatch::delete_batch` | 8.2.0 | planned |
| `mjb_nstate` | `MjBatch::nstate` | 8.2.0 | planned |
| `mjb_state` | `MjBatch::state` | 8.2.0 | planned |
| `mjb_stateComponent` | `MjBatch::state_component` | 8.2.0 | planned |
| `mjb_warning` | `MjBatch::warning` | 8.2.0 | planned |
| `mjb_step` | `MjBatch::step` | 8.2.0 | planned |
| `mjb_forward` | `MjBatch::forward` | 8.2.0 | planned |
| `mjb_reset` | `MjBatch::reset` | 8.2.0 | planned |
| `mjb_status` | `MjBatch::status` | 8.2.0 | planned |
| `mjb_error` | `MjBatch::error` | 8.2.0 | planned |
| `mjb_output` | `MjBatch::output` | 8.2.0 | planned |
| `mjb_expand` | `MjBatch::expand` | 8.2.0 | planned |
| `mjb_expanded` | `MjBatch::expanded` | 8.2.0 | planned |
| `mjb_setConst` | `MjBatch::set_const` | 8.2.0 | planned |
| `mjb_setModels` | `MjBatch::set_models` | 8.2.0 | planned |
| `mjb_rollout` | `MjBatch::rollout` | 8.2.0 | planned |
| `mjb_apply` | `MjBatch::apply` | 8.2.0 | planned |
| `mjb_getModel` | `MjBatch::model` | 8.2.0 | planned |
| `mjb_getData` | `MjBatch::data` | 8.2.0 | planned |
| `mjb_nsim` | `MjBatch::nsim` | 8.2.0 | planned |
| `mjb_nthread` | `MjBatch::nthread` | 8.2.0 | planned |
| `mjb_persistent` | `MjBatch::persistent` | 8.2.0 | planned |
| `mjb_model` | `MjBatch::model` | 8.2.0 | planned |

### `mjrfilament.h`: Filament rendering

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mjrf_defaultContextConfig` | `MjrFilament::default_context_config` | 8.3.0 | planned |
| `mjrf_createContext` | `MjrFilament::create_context` | 8.3.0 | planned |
| `mjrf_destroyContext` | `MjrFilament::destroy_context` | 8.3.0 | planned |
| `mjrf_getRendererInfo` | `MjrFilament::renderer_info` | 8.3.0 | planned |
| `mjrf_defaultShadowOpts` | `MjrFilament::default_shadow_opts` | 8.3.0 | planned |
| `mjrf_defaultMaterialOpts` | `MjrFilament::default_material_opts` | 8.3.0 | planned |
| `mjrf_defaultHeadlightOpts` | `MjrFilament::default_headlight_opts` | 8.3.0 | planned |
| `mjrf_defaultSkyboxOpts` | `MjrFilament::default_skybox_opts` | 8.3.0 | planned |
| `mjrf_defaultHazeOpts` | `MjrFilament::default_haze_opts` | 8.3.0 | planned |
| `mjrf_defaultFogOpts` | `MjrFilament::default_fog_opts` | 8.3.0 | planned |
| `mjrf_defaultBloomOpts` | `MjrFilament::default_bloom_opts` | 8.3.0 | planned |
| `mjrf_defaultVignetteOpts` | `MjrFilament::default_vignette_opts` | 8.3.0 | planned |
| `mjrf_defaultReflectionOpts` | `MjrFilament::default_reflection_opts` | 8.3.0 | planned |
| `mjrf_defaultDepthOfFieldOpts` | `MjrFilament::default_depth_of_field_opts` | 8.3.0 | planned |
| `mjrf_defaultDitheringOpts` | `MjrFilament::default_dithering_opts` | 8.3.0 | planned |
| `mjrf_defaultColorGradingOpts` | `MjrFilament::default_color_grading_opts` | 8.3.0 | planned |
| `mjrf_defaultAntialiasingOpts` | `MjrFilament::default_antialiasing_opts` | 8.3.0 | planned |
| `mjrf_defaultAmbientOcclusionOpts` | `MjrFilament::default_ambient_occlusion_opts` | 8.3.0 | planned |
| `mjrf_defaultRenderOpts` | `MjrFilament::default_render_opts` | 8.3.0 | planned |
| `mjrf_modelRenderOpts` | `MjrFilament::model_render_opts` | 8.3.0 | planned |
| `mjrf_defaultRenderRequest` | `MjrFilament::default_render_request` | 8.3.0 | planned |
| `mjrf_defaultReadRequest` | `MjrFilament::default_read_request` | 8.3.0 | planned |
| `mjrf_render` | `MjrFilament::render` | 8.3.0 | planned |
| `mjrf_waitForFrame` | `MjrFilament::wait_for_frame` | 8.3.0 | planned |
| `mjrf_flush` | `MjrFilament::flush` | 8.3.0 | planned |
| `mjrf_setClearColor` | `MjrFilament::set_clear_color` | 8.3.0 | planned |
| `mjrf_defaultFrameStats` | `MjrFilament::default_frame_stats` | 8.3.0 | planned |
| `mjrf_getFrameStats` | `MjrFilament::frame_stats` | 8.3.0 | planned |
| `mjrf_defaultTextureConfig` | `MjrFilament::default_texture_config` | 8.3.0 | planned |
| `mjrf_createTexture` | `MjrFilament::create_texture` | 8.3.0 | planned |
| `mjrf_destroyTexture` | `MjrFilament::destroy_texture` | 8.3.0 | planned |
| `mjrf_defaultTextureData` | `MjrFilament::default_texture_data` | 8.3.0 | planned |
| `mjrf_uploadTexture` | `MjrFilament::upload_texture` | 8.3.0 | planned |
| `mjrf_getTextureWidth` | `MjrFilament::texture_width` | 8.3.0 | planned |
| `mjrf_getTextureHeight` | `MjrFilament::texture_height` | 8.3.0 | planned |
| `mjrf_getTextureSamplerType` | `MjrFilament::texture_sampler_type` | 8.3.0 | planned |
| `mjrf_defaultMeshConfig` | `MjrFilament::default_mesh_config` | 8.3.0 | planned |
| `mjrf_createMesh` | `MjrFilament::create_mesh` | 8.3.0 | planned |
| `mjrf_destroyMesh` | `MjrFilament::destroy_mesh` | 8.3.0 | planned |
| `mjrf_defaultMeshData` | `MjrFilament::default_mesh_data` | 8.3.0 | planned |
| `mjrf_uploadMesh` | `MjrFilament::upload_mesh` | 8.3.0 | planned |
| `mjrf_defaultSceneParams` | `MjrFilament::default_scene_params` | 8.3.0 | planned |
| `mjrf_createScene` | `MjrFilament::create_scene` | 8.3.0 | planned |
| `mjrf_destroyScene` | `MjrFilament::destroy_scene` | 8.3.0 | planned |
| `mjrf_addSceneLight` | `MjrFilament::add_scene_light` | 8.3.0 | planned |
| `mjrf_removeSceneLight` | `MjrFilament::remove_scene_light` | 8.3.0 | planned |
| `mjrf_addSceneRenderable` | `MjrFilament::add_scene_renderable` | 8.3.0 | planned |
| `mjrf_removeSceneRenderable` | `MjrFilament::remove_scene_renderable` | 8.3.0 | planned |
| `mjrf_setSceneSkybox` | `MjrFilament::set_scene_skybox` | 8.3.0 | planned |
| `mjrf_configureSceneFromModel` | `MjrFilament::configure_scene_from_model` | 8.3.0 | planned |
| `mjrf_setSceneMsaa` | `MjrFilament::set_scene_msaa` | 8.3.0 | planned |
| `mjrf_defaultLightParams` | `MjrFilament::default_light_params` | 8.3.0 | planned |
| `mjrf_createLight` | `MjrFilament::create_light` | 8.3.0 | planned |
| `mjrf_destroyLight` | `MjrFilament::destroy_light` | 8.3.0 | planned |
| `mjrf_setLightActive` | `MjrFilament::set_light_active` | 8.3.0 | planned |
| `mjrf_setLightCastShadow` | `MjrFilament::set_light_cast_shadow` | 8.3.0 | planned |
| `mjrf_setLightColor` | `MjrFilament::set_light_color` | 8.3.0 | planned |
| `mjrf_setLightIntensity` | `MjrFilament::set_light_intensity` | 8.3.0 | planned |
| `mjrf_setLightRange` | `MjrFilament::set_light_range` | 8.3.0 | planned |
| `mjrf_setLightCutoff` | `MjrFilament::set_light_cutoff` | 8.3.0 | planned |
| `mjrf_setLightSoftness` | `MjrFilament::set_light_softness` | 8.3.0 | planned |
| `mjrf_setLightBulbRadius` | `MjrFilament::set_light_bulb_radius` | 8.3.0 | planned |
| `mjrf_setLightShadowMapSize` | `MjrFilament::set_light_shadow_map_size` | 8.3.0 | planned |
| `mjrf_setLightPose` | `MjrFilament::set_light_pose` | 8.3.0 | planned |
| `mjrf_getLightType` | `MjrFilament::light_type` | 8.3.0 | planned |
| `mjrf_defaultMaterial` | `MjrFilament::default_material` | 8.3.0 | planned |
| `mjrf_defaultRenderableParams` | `MjrFilament::default_renderable_params` | 8.3.0 | planned |
| `mjrf_createRenderable` | `MjrFilament::create_renderable` | 8.3.0 | planned |
| `mjrf_destroyRenderable` | `MjrFilament::destroy_renderable` | 8.3.0 | planned |
| `mjrf_setRenderableMesh` | `MjrFilament::set_renderable_mesh` | 8.3.0 | planned |
| `mjrf_setRenderableGeomMesh` | `MjrFilament::set_renderable_geom_mesh` | 8.3.0 | planned |
| `mjrf_setRenderableMaterial` | `MjrFilament::set_renderable_material` | 8.3.0 | planned |
| `mjrf_getRenderableMaterial` | `MjrFilament::renderable_material` | 8.3.0 | planned |
| `mjrf_setRenderablePose` | `MjrFilament::set_renderable_pose` | 8.3.0 | planned |
| `mjrf_setRenderableSize` | `MjrFilament::set_renderable_size` | 8.3.0 | planned |
| `mjrf_setRenderableCastShadow` | `MjrFilament::set_renderable_cast_shadow` | 8.3.0 | planned |
| `mjrf_defaultRenderTargetConfig` | `MjrFilament::default_render_target_config` | 8.3.0 | planned |
| `mjrf_createRenderTarget` | `MjrFilament::create_render_target` | 8.3.0 | planned |
| `mjrf_destroyRenderTarget` | `MjrFilament::destroy_render_target` | 8.3.0 | planned |
| `mjrf_resizeRenderTarget` | `MjrFilament::resize_render_target` | 8.3.0 | planned |

### `mjsan.h`: mjsan.h

| MuJoCo 4.2 | MuJoCo-rs | Version | Status |
|---|---|---|---|
| `mj__markStack` | not needed (Rust owns the memory) | - | n/a |
| `mj__freeStack` | not needed (Rust owns the memory) | - | n/a |
