//! Room and model transforms, partial scene updates and scene printing.
use std::ffi::CString;
use std::fs::File;
use std::path::Path;

use crate::wrappers::mj_model::traits::ModelType;
use crate::wrappers::mj_primitive::MjtNum;
use crate::wrappers::mj_model::MjModel;
use crate::wrappers::mj_data::MjData;
use crate::error::MjSceneError;
use crate::mujoco_c::*;

use super::{MjvCamera, MjvGLCamera, MjvOption, MjvPerturb, MjvScene, MjtMouse};

/// Rotates `vec` in the horizontal plane by the angle between `(0, 1)` and the first two
/// components of `forward`. Wraps [`mjv_alignToCamera`].
pub fn align_to_camera(vec: &[MjtNum; 3], forward: &[MjtNum; 3]) -> [MjtNum; 3] {
    let mut res = [0.0; 3];
    // SAFETY: all pointers refer to arrays of the length that C accesses.
    unsafe { mjv_alignToCamera(&mut res, vec, forward) };
    res
}

/// Room and model space.
impl MjvScene {
    /// Transforms a position and a unit quaternion from room to model space.
    /// Wraps [`mjv_room2model`].
    ///
    /// # Note
    /// MuJoCo reports an error and stops the process when the scale of the scene is not positive.
    pub fn room_to_model(&self, position: &[MjtNum; 3], quaternion: &[MjtNum; 4]) -> ([MjtNum; 3], [MjtNum; 4]) {
        let (mut model_position, mut model_quaternion) = ([0.0; 3], [0.0; 4]);
        // SAFETY: all pointers refer to arrays of the length that C accesses.
        unsafe { mjv_room2model(&mut model_position, &mut model_quaternion, position, quaternion, self.ffi()) };
        (model_position, model_quaternion)
    }

    /// Transforms a position and a unit quaternion from model to room space.
    /// Wraps [`mjv_model2room`].
    ///
    /// # Note
    /// The same conditions as for [`MjvScene::room_to_model`].
    pub fn model_to_room(&self, position: &[MjtNum; 3], quaternion: &[MjtNum; 4]) -> ([MjtNum; 3], [MjtNum; 4]) {
        let (mut room_position, mut room_quaternion) = ([0.0; 3], [0.0; 4]);
        // SAFETY: all pointers refer to arrays of the length that C accesses.
        unsafe { mjv_model2room(&mut room_position, &mut room_quaternion, position, quaternion, self.ffi()) };
        (room_position, room_quaternion)
    }

    /// Returns the head position, the forward and the up direction of the camera in model space,
    /// averaged over the two cameras of the scene. Wraps [`mjv_cameraInModel`].
    ///
    /// # Note
    /// MuJoCo reports an error and stops the process when the scene cameras were never filled by
    /// [`MjvScene::update`].
    pub fn camera_in_model(&self) -> ([MjtNum; 3], [MjtNum; 3], [MjtNum; 3]) {
        let (mut head, mut forward, mut up) = ([0.0; 3], [0.0; 3], [0.0; 3]);
        // SAFETY: all pointers refer to arrays of the length that C accesses.
        unsafe { mjv_cameraInModel(&mut head, &mut forward, &mut up, self.ffi()) };
        (head, forward, up)
    }

    /// Same as [`MjvScene::camera_in_model`], but in room space. Wraps [`mjv_cameraInRoom`].
    ///
    /// # Note
    /// The same condition as for [`MjvScene::camera_in_model`].
    pub fn camera_in_room(&self) -> ([MjtNum; 3], [MjtNum; 3], [MjtNum; 3]) {
        let (mut head, mut forward, mut up) = ([0.0; 3], [0.0; 3], [0.0; 3]);
        // SAFETY: all pointers refer to arrays of the length that C accesses.
        unsafe { mjv_cameraInRoom(&mut head, &mut forward, &mut up, self.ffi()) };
        (head, forward, up)
    }

    /// Returns the frustum height at unit distance from the camera, averaged over the two cameras
    /// of the scene. Wraps [`mjv_frustumHeight`].
    ///
    /// # Note
    /// The same condition as for [`MjvScene::camera_in_model`].
    pub fn frustum_height(&self) -> MjtNum {
        // SAFETY: the scene is valid.
        unsafe { mjv_frustumHeight(self.ffi()) }
    }

    /// Moves the model in room space. `dx` and `dy` are the mouse displacement as fractions of the
    /// window height, and `room_up` is the up direction of the room. Wraps [`mjv_moveModel`].
    ///
    /// # Note
    /// The same condition as for [`MjvScene::camera_in_model`].
    pub fn move_model(&mut self, model: &MjModel, action: MjtMouse, dx: MjtNum, dy: MjtNum, room_up: &[MjtNum; 3]) {
        // SAFETY: the scene and the model are valid, and room_up has the length that C reads.
        unsafe { mjv_moveModel(model.ffi(), action as i32, dx, dy, room_up, self.ffi_mut()) };
    }
}

/// Partial updates. [`MjvScene::update`] runs all of them.
impl MjvScene {
    /// Appends the geoms of the categories in `catmask` to the scene. Wraps [`mjv_addGeoms`].
    ///
    /// # Panics
    /// - Panics if `data` was created from a model that is not compatible with this scene.
    /// - Panics if `perturb.select` is not below the number of bodies.
    /// - Panics if `vis.quality.numslices` of the model is negative or [`i32::MAX`].
    pub fn add_geoms<M: ModelType>(
        &mut self, data: &mut MjData<M>, opt: &MjvOption, perturb: &MjvPerturb, catmask: i32
    ) {
        self.assert_geom_inputs(data, perturb);
        // SAFETY: the model matches the scene, and the perturbed body is in range.
        unsafe { mjv_addGeoms(data.model().ffi(), data.ffi_mut(), opt, perturb, catmask, self.ffi_mut()) };
    }

    /// Rebuilds the list of lights. Wraps [`mjv_makeLights`].
    ///
    /// # Panics
    /// Panics if `data` was created from a model that is not compatible with this scene.
    pub fn make_lights<M: ModelType>(&mut self, data: &MjData<M>) {
        self.assert_compatible(data.model());
        // SAFETY: the model matches the scene.
        unsafe { mjv_makeLights(data.model().ffi(), data.ffi(), self.ffi_mut()) };
    }

    /// Updates the two cameras of the scene from `camera`. Wraps [`mjv_updateCamera`].
    ///
    /// # Note
    /// MuJoCo reports an error and stops the process when `camera` is a tracking camera whose
    /// `trackbodyid` is out of range.
    ///
    /// # Panics
    /// - Panics if `data` was created from a model that is not compatible with this scene.
    /// - Panics if `camera` is a fixed camera whose `fixedcamid` is out of range.
    pub fn update_camera<M: ModelType>(&mut self, data: &MjData<M>, camera: &mut MjvCamera) {
        self.assert_compatible(data.model());
        camera.assert_fixed_id(data.model());
        // SAFETY: the model matches the scene, and the fixed camera is in range.
        unsafe { mjv_updateCamera(data.model().ffi(), data.ffi(), camera, self.ffi_mut()) };
    }

    /// Updates the vertices and the normals of the skins. Wraps [`mjv_updateSkin`].
    ///
    /// # Note
    /// MuJoCo logs a warning, because it deprecates this function. [`MjvScene::update`] updates
    /// the skins too.
    ///
    /// # Panics
    /// Panics if `data` was created from a model that is not compatible with this scene.
    pub fn update_skin<M: ModelType>(&mut self, data: &MjData<M>) {
        self.assert_compatible(data.model());
        // SAFETY: the model matches the scene.
        unsafe { mjv_updateSkin(data.model().ffi(), data.ffi(), self.ffi_mut()) };
    }
}

/// Printing.
impl MjvScene {
    /// Prints the scene to a text file. Wraps [`mj_printScene`].
    ///
    /// # Errors
    /// - [`MjSceneError::InvalidUtf8Path`] if the path contains invalid UTF-8.
    /// - [`MjSceneError::IoError`] if the file cannot be opened for writing.
    ///
    /// # Panics
    /// When the path contains '\0' characters, a panic occurs.
    pub fn print<T: AsRef<Path>>(&self, filename: T) -> Result<(), MjSceneError> {
        let c_filename = writable_path(filename.as_ref())?;
        // SAFETY: the scene and the path are valid.
        unsafe { mj_printScene(self.ffi(), c_filename.as_ptr()) };
        Ok(())
    }

    /// Same as [`MjvScene::print`], with a printf-style format string for a single float value.
    /// Wraps [`mj_printFormattedScene`].
    ///
    /// # Errors
    /// The same as for [`MjvScene::print`].
    ///
    /// # Panics
    /// When either string contains '\0' characters, a panic occurs.
    pub fn print_formatted<T: AsRef<Path>>(&self, filename: T, float_format: &str) -> Result<(), MjSceneError> {
        let c_float_format = CString::new(float_format).unwrap();
        let c_filename = writable_path(filename.as_ref())?;
        // SAFETY: the scene and the strings are valid, and C checks the format.
        unsafe { mj_printFormattedScene(self.ffi(), c_filename.as_ptr(), c_float_format.as_ptr()) };
        Ok(())
    }
}

/// Creates the file at `path` and returns the path as a C string.
///
/// MuJoCo only logs a warning when it cannot open the file.
fn writable_path(path: &Path) -> Result<CString, MjSceneError> {
    let c_path = CString::new(path.to_str().ok_or(MjSceneError::InvalidUtf8Path)?).unwrap();
    File::create(path).map_err(|e| MjSceneError::IoError { path: path.to_path_buf(), kind: e.kind() })?;
    Ok(c_path)
}

impl MjvCamera {
    /// Converts the camera to an OpenGL camera. Wraps [`mjv_camera2GLCamera`].
    ///
    /// # Note
    /// MuJoCo reports an error and stops the process under the conditions of [`MjvCamera::frame`].
    ///
    /// # Panics
    /// Panics under the conditions of [`MjvCamera::frame`].
    pub fn to_gl_camera<M: ModelType>(&self, data: &MjData<M>) -> MjvGLCamera {
        self.assert_frame_ids(data.model());
        // SAFETY: the camera ids are in range for the model.
        unsafe { mjv_camera2GLCamera(data.model().ffi(), data.ffi(), self) }
    }
}

#[cfg(test)]
mod tests {
    use crate::assert_relative_eq;

    use crate::wrappers::mj_visualization::MjtCatBit;
    use super::*;

    const XML: &str = r#"
        <mujoco>
          <worldbody>
            <light pos="0 0 3"/>
            <light pos="1 0 3"/>
            <camera name="side" pos="0 -2 1" xyaxes="1 0 0 0 0 1" fovy="60"/>
            <geom type="plane" size="1 1 .1"/>
            <body pos="0 0 1"><freejoint/><geom size=".1"/></body>
          </worldbody>
        </mujoco>"#;

    /// Creates the data and a scene whose cameras stand at the fixed camera of the model.
    fn setup() -> (MjData<Box<MjModel>>, MjvScene) {
        let mut data = MjData::new(Box::new(MjModel::from_xml_string(XML).unwrap()));
        data.forward();
        let mut scene = MjvScene::new(data.model(), 100);
        scene.update_camera(&data, &mut MjvCamera::new_fixed(0));
        (data, scene)
    }

    #[test]
    fn test_align_to_camera() {
        // A camera that looks along +x turns the +y direction into +x.
        let res = align_to_camera(&[0.0, 1.0, 5.0], &[2.0, 0.0, 0.3]);
        for (got, expected) in res.iter().zip([1.0, 0.0, 5.0]) {
            assert_relative_eq!(*got, expected, epsilon = 1e-12);
        }
    }

    #[test]
    fn test_camera_frame_and_frustum() {
        let (data, scene) = setup();
        let (head, forward, up) = scene.camera_in_model();
        for (got, expected) in head.iter().chain(&forward).chain(&up)
            .zip([0.0, -2.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0])
        {
            assert_relative_eq!(*got, expected, epsilon = 1e-6);
        }
        // height = 2 * tan(fovy / 2) at unit distance.
        assert_relative_eq!(scene.frustum_height(), 2.0 * 30f64.to_radians().tan(), epsilon = 1e-6);

        let camera = MjvCamera::new_fixed(0).to_gl_camera(&data);
        assert_relative_eq!(camera.pos[1], -2.0, epsilon = 1e-6);
        assert_relative_eq!(camera.forward[1], 1.0, epsilon = 1e-6);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn test_gl_camera_rejects_invalid_id() {
        let (data, _) = setup();
        MjvCamera::new_fixed(1).to_gl_camera(&data);
    }

    #[test]
    fn test_room_and_model_space() {
        let (data, mut scene) = setup();
        // SAFETY: only the transform changes.
        unsafe {
            let ffi = scene.ffi_mut();
            ffi.enabletransform = 1;
            ffi.translate = [1.0, 0.0, 0.0];
            ffi.scale = 2.0;
        }
        let quaternion = [1.0, 0.0, 0.0, 0.0];
        let (room, _) = scene.model_to_room(&[1.0, 2.0, 3.0], &quaternion);
        for (got, expected) in room.iter().zip([3.0, 4.0, 6.0]) {
            assert_relative_eq!(*got, expected, epsilon = 1e-6);
        }
        let (model, _) = scene.room_to_model(&room, &quaternion);
        for (got, expected) in model.iter().zip([1.0, 2.0, 3.0]) {
            assert_relative_eq!(*got, expected, epsilon = 1e-6);
        }
        let head = scene.camera_in_room().0;
        assert_relative_eq!(head[1], -2.0, epsilon = 1e-6);

        let before = scene.ffi().translate;
        scene.move_model(data.model(), MjtMouse::mjMOUSE_MOVE_V, 0.1, 0.0, &[0.0, 0.0, 1.0]);
        assert!(scene.ffi().translate[0] > before[0]);
    }

    #[test]
    fn test_partial_updates() {
        let (mut data, mut scene) = setup();
        scene.make_lights(&data);
        // The headlight comes first.
        assert_eq!(scene.lights().len(), 3);

        let (option, perturb) = (MjvOption::default(), MjvPerturb::default());
        scene.add_geoms(&mut data, &option, &perturb, MjtCatBit::mjCAT_STATIC as i32);
        assert_eq!(scene.ffi().ngeom, 1);
        scene.add_geoms(&mut data, &option, &perturb, MjtCatBit::mjCAT_DYNAMIC as i32);
        assert_eq!(scene.ffi().ngeom, 2);
        scene.update_skin(&data);
    }

    #[test]
    fn test_print_scene() {
        let (_, scene) = setup();
        let path = std::env::temp_dir().join(format!("mujoco_rs_scene_{}.txt", std::process::id()));
        scene.print(&path).unwrap();
        assert!(std::fs::read_to_string(&path).unwrap().contains("CAMERA 1"));
        scene.print_formatted(&path, "%.2f").unwrap();
        assert!(std::fs::read_to_string(&path).unwrap().contains("-2.00"));
        std::fs::remove_file(&path).unwrap();

        let missing = std::env::temp_dir().join("mujoco_rs_no_such_directory/scene.txt");
        assert!(matches!(scene.print(missing), Err(MjSceneError::IoError { .. })));
    }
}
