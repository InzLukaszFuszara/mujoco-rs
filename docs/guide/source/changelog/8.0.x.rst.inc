8.0.0 (MuJoCo 4.2.0)
======================

.. rubric:: Breaking changes

- MuJoCo-rs now builds against MuJoCo 4.2.0 FFI, which rolls up the upstream 4.0.0, 4.0.1, 4.1.0
  and 4.2.0 releases.
  This directly affects all the wrappers. A separate changelog will not be provided.
  See MuJoCo's changelog for this release:
  https://mujoco.readthedocs.io/en/4.2.0/changelog.html
- :docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>constraint_update`
  no longer has the ``flg_cone_hessian`` parameter.
- :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjsFlex::<method>set_material`
  now splits its argument on whitespace and stores one material for each
  part. ``with_material`` is removed from
  :docs-rs:`~mujoco_rs::wrappers::mj_editing::<struct>MjsFlex`.
- The C++ viewer (``cpp-viewer`` feature) needs a MuJoCo 4.2.0 build of the modified fork. The
  ``mujoco`` submodule still holds the previous version.

.. rubric:: Error handling

- Added :docs-rs:`~~mujoco_rs::error::<enum>MjDataError::<variant>LengthRangeFailed` :sup:`new`.
- Added :docs-rs:`~mujoco_rs::error::<enum>MjQpError` :sup:`new`, the error of a quadratic program.

.. rubric:: New features and improvements

- |mj_data|:

  - Mass matrix: :docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>mul_m` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>mul_m2` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>add_m` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>solve_m` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>solve_m2` :sup:`new`.
  - Jacobians: :docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>mul_jac_vec` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>mul_jac_t_vec` :sup:`new`,
    :docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>jac_dot` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>jac_point_axis` :sup:`new`.
  - Derivatives: :docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>transition_fd` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>inverse_fd` :sup:`new`.
  - Controls and actuators: :docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>reset_ctrl` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_data::<struct>MjData::<method>set_length_range` :sup:`new`.

- |mj_model|:

  - :docs-rs:`~~mujoco_rs::wrappers::mj_model::<struct>MjModel::<method>plugin_config` :sup:`new`.

- |mj_spec| and |mjs_body|:

  - :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjSpec::<method>add_flex_with_class` :sup:`new` and
    :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjsBody::<method>add_flexcomp_with_class` :sup:`new`.
  - :docs-rs:`~~mujoco_rs::wrappers::mj_editing::<struct>MjsFlex::<method>append_material` :sup:`new`.

- New functions for matrix decompositions, band matrices and quadratic programs:

  - :docs-rs:`~mujoco_rs::wrappers::fun::solver::<struct>MjQp` :sup:`new` and
    :docs-rs:`~mujoco_rs::wrappers::fun::solver::<struct>MjBandShape` :sup:`new`;
  - :docs-rs:`~mujoco_rs::wrappers::fun::solver::<fn>mju_box_qp` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::solver::<fn>mju_dense2sparse` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::solver::<fn>mju_sparse2dense` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::solver::<fn>mju_chol_factor` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::solver::<fn>mju_chol_solve` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::solver::<fn>mju_chol_update` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::solver::<fn>mju_chol_factor_band` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::solver::<fn>mju_chol_solve_band` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::solver::<fn>mju_band_2_dense` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::solver::<fn>mju_dense_2_band` :sup:`new` and
    :docs-rs:`~mujoco_rs::wrappers::fun::solver::<fn>mju_band_mul_mat_vec` :sup:`new`.

- New utility functions: :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_encode_pyramid` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_decode_pyramid` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_type_2_str` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_str_2_type` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_write_num_bytes` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_warning_text` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_is_zero` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_standard_normal` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_insertion_sort` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_insertion_sort_int` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_f_2_n` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_n_2_f` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_d_2_n` :sup:`new`,
    :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_n_2_d` :sup:`new` and
    :docs-rs:`~mujoco_rs::wrappers::fun::utility::<fn>mju_ray_skin` :sup:`new`.
- The Rust viewer shows the friction mix and the solver mix options, the speculative and the primal
  noslip flags, and the post-processing flag.

.. rubric:: Other changes

- The ``rust_viewer`` and ``rust_viewer_threaded`` examples now damp the mat through
  ``<elasticity damping>``. MuJoCo 4.2.0 rejects ``<edge damping>`` with the ``discrete`` integrator.
- Added ``ROADMAP.md``, which lists each MuJoCo 4.2 function and its MuJoCo-rs name.


