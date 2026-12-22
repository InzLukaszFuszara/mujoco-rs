//! Signed distance functions of geoms.
use std::sync::Arc;
use std::ptr;

use crate::mujoco_c::*;

use super::mj_model::{MjModel, MjModelLayout, MjtGeom, MjtSDFType};
use super::mj_model::traits::ModelType;
use super::mj_plugin::plugin_at_slot;
use super::mj_primitive::MjtNum;
use super::mj_data::MjData;

/// Source of the signed distance of one geom.
#[derive(Debug, Clone, Copy)]
struct Shape {
    plugin: *const mjpPlugin,
    id: i32,
    geom_type: MjtGeom,
}

impl Shape {
    /// Returns the shape of the geom, or [`None`] when the geom has no signed distance function.
    fn new(model: &MjModel, geom_id: usize) -> Option<Self> {
        let geom_type = MjtGeom::from(model.geom_type()[geom_id]);
        let mesh = usize::try_from(model.geom_dataid()[geom_id]);

        if let Ok(instance) = usize::try_from(model.geom_plugin()[geom_id]) {
            // mjc_getSDF stops the process when the plugin has no signed distance function.
            let plugin = plugin_at_slot(usize::try_from(model.plugin()[instance]).ok()?)?;
            if plugin.capabilityflags & mjtPluginCapabilityBit::mjPLUGIN_SDF as i32 == 0 {
                return None;
            }
            // SAFETY: the geom is in range and has an SDF plugin.
            let plugin = unsafe { mjc_getSDF(model.ffi(), geom_id as i32) };
            return Some(Self { plugin, id: instance as i32, geom_type: MjtGeom::mjGEOM_SDF });
        }

        let id = match geom_type {
            MjtGeom::mjGEOM_MESH | MjtGeom::mjGEOM_SDF => {
                mesh.ok().filter(|&mesh| model.mesh_octnum()[mesh] > 0)?
            },
            MjtGeom::mjGEOM_HFIELD => return None,
            _ => geom_id
        };
        Some(Self { plugin: ptr::null(), id: id as i32, geom_type })
    }
}

/// Signed distance function of a geom, or a combination of two of them. Wraps [`mjSDF`].
///
/// Points are in the local frame of the (first) geom. The local frame of a mesh geom is the
/// frame of the compiled mesh.
#[derive(Debug, Clone)]
pub struct MjSdf {
    shapes: [Shape; 2],
    kind: MjtSDFType,
    relpos: [MjtNum; 3],
    relmat: [MjtNum; 9],
    layout: Arc<MjModelLayout>,
}

impl MjSdf {
    /// Creates the signed distance function of the geom `geom_id`. Returns [`None`] for a height
    /// field, for a mesh without an octree, and for a plugin without the SDF capability.
    /// Wraps [`mjc_getSDF`].
    ///
    /// # Panics
    /// Panics if `geom_id` is not below the number of geoms.
    pub fn new(model: &MjModel, geom_id: usize) -> Option<Self> {
        let shape = Shape::new(model, geom_id)?;
        Some(Self {
            shapes: [shape; 2],
            kind: MjtSDFType::mjSDFTYPE_SINGLE,
            relpos: [0.0; 3],
            relmat: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            layout: Arc::clone(model.layout()),
        })
    }

    /// Combines the signed distance functions of the geoms `first` and `second` as `kind`
    /// selects. `y = relmat * x + relpos` transforms a point `x` from the frame of the first geom
    /// to the frame of the second one. Returns [`None`] when [`MjSdf::new`] returns it for
    /// either geom.
    ///
    /// # Panics
    /// Panics if either id is not below the number of geoms.
    pub fn combined(
        model: &MjModel, first: usize, second: usize,
        kind: MjtSDFType, relpos: [MjtNum; 3], relmat: [MjtNum; 9]
    ) -> Option<Self>
    {
        Some(Self {
            shapes: [Shape::new(model, first)?, Shape::new(model, second)?],
            kind, relpos, relmat,
            layout: Arc::clone(model.layout()),
        })
    }

    /// Returns the signed distance at `point`, negative inside. Wraps [`mjc_distance`].
    ///
    /// # Panics
    /// Panics if the model of `data` is not compatible with the model of this function.
    pub fn distance<M: ModelType>(&self, data: &MjData<M>, point: &[MjtNum; 3]) -> MjtNum {
        // SAFETY: the model matches, and the closure argument holds valid pointers.
        self.with_ffi(data, |sdf| unsafe { mjc_distance(data.model().ffi(), data.ffi(), sdf, point) })
    }

    /// Returns the gradient of the signed distance at `point`. Wraps [`mjc_gradient`].
    ///
    /// # Panics
    /// Panics if the model of `data` is not compatible with the model of this function.
    pub fn gradient<M: ModelType>(&self, data: &MjData<M>, point: &[MjtNum; 3]) -> [MjtNum; 3] {
        let mut gradient = [0.0; 3];
        // SAFETY: the model matches, and the closure argument holds valid pointers.
        self.with_ffi(data, |sdf| unsafe {
            mjc_gradient(data.model().ffi(), data.ffi(), sdf, &mut gradient, point);
        });
        gradient
    }

    /// Runs `call` with the FFI struct of this function.
    fn with_ffi<M: ModelType, R>(&self, data: &MjData<M>, call: impl FnOnce(&mjSDF) -> R) -> R {
        assert!(self.layout == *data.model().layout(), "the model is not compatible with the SDF");
        let mut plugins = self.shapes.map(|shape| shape.plugin);
        let mut ids = self.shapes.map(|shape| shape.id);
        let mut geom_types = self.shapes.map(|shape| shape.geom_type);
        // C only reads through these pointers, although their type is mutable.
        call(&mjSDF {
            plugin: plugins.as_mut_ptr(),
            id: ids.as_mut_ptr(),
            type_: self.kind,
            relpos: self.relpos.as_ptr().cast_mut(),
            relmat: self.relmat.as_ptr().cast_mut(),
            geomtype: geom_types.as_mut_ptr(),
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::assert_relative_eq;
    use super::*;

    const XML: &str = r#"
        <mujoco>
          <asset>
            <mesh name="cube" vertex="-1 -1 -1  1 -1 -1  -1 1 -1  1 1 -1  -1 -1 1  1 -1 1  -1 1 1  1 1 1"/>
            <mesh name="plain" vertex="-1 -1 -1  1 -1 -1  -1 1 -1  -1 -1 1"/>
            <hfield name="h" nrow="2" ncol="2" size="1 1 1 .1"/>
          </asset>
          <worldbody>
            <geom type="sphere" size=".5"/>
            <geom type="box" size="1 2 3"/>
            <geom type="mesh" mesh="plain"/>
            <geom type="hfield" hfield="h"/>
            <geom type="sdf" mesh="cube"/>
          </worldbody>
        </mujoco>"#;

    #[test]
    fn test_primitives() {
        let model = MjModel::from_xml_string(XML).unwrap();
        let data = MjData::new(&model);
        let sphere = MjSdf::new(&model, 0).unwrap();
        assert_relative_eq!(sphere.distance(&data, &[3.0, 4.0, 0.0]), 4.5, epsilon = 1e-9);
        let gradient = sphere.gradient(&data, &[3.0, 4.0, 0.0]);
        for (got, expected) in gradient.iter().zip([0.6, 0.8, 0.0]) {
            assert_relative_eq!(*got, expected, epsilon = 1e-6);
        }
        let cube = MjSdf::new(&model, 1).unwrap();
        assert_relative_eq!(cube.distance(&data, &[0.0, 0.0, 5.0]), 2.0, epsilon = 1e-9);
        assert!(cube.distance(&data, &[0.5, 0.0, 0.0]) < 0.0);

        assert!(MjSdf::new(&model, 2).is_none(), "a mesh without an octree");
        assert!(MjSdf::new(&model, 3).is_none(), "a height field");
    }

    #[test]
    fn test_octree() {
        let model = MjModel::from_xml_string(XML).unwrap();
        let data = MjData::new(&model);
        let cube = MjSdf::new(&model, 4).unwrap();
        // The octree interpolates, hence the coarse tolerance.
        assert_relative_eq!(cube.distance(&data, &[0.0, 0.0, 1.05]), 0.05, epsilon = 0.05);
        assert!(cube.distance(&data, &[0.0, 0.0, 0.5]) < -0.3);
    }

    #[test]
    fn test_plugin() {
        use crate::wrappers::mj_plugin::load_all_plugin_libraries;
        let Ok(library) = std::env::var("MUJOCO_DYNAMIC_LINK_DIR") else { return };
        load_all_plugin_libraries(std::path::Path::new(&library).join("../bin/mujoco_plugin"), None).unwrap();

        let model = MjModel::from_xml_string(r#"<mujoco>
            <extension><plugin plugin="mujoco.sdf.torus"><instance name="torus">
              <config key="radius1" value="0.35"/><config key="radius2" value="0.15"/>
            </instance></plugin></extension>
            <asset><mesh name="torus"><plugin instance="torus"/></mesh></asset>
            <worldbody><geom size="1"/><geom type="sdf" mesh="torus"><plugin instance="torus"/></geom></worldbody>
        </mujoco>"#).unwrap();
        let data = MjData::new(&model);
        let torus = MjSdf::new(&model, 1).unwrap();
        assert_relative_eq!(torus.distance(&data, &[0.0; 3]), 0.2, epsilon = 1e-9);
        assert_relative_eq!(torus.distance(&data, &[0.35, 0.0, 0.0]), -0.15, epsilon = 1e-9);
    }

    #[test]
    fn test_intersection() {
        let model = MjModel::from_xml_string(XML).unwrap();
        let data = MjData::new(&model);
        // The second sphere stands at x = 0.4, so y = x - 0.4.
        let lens = MjSdf::combined(
            &model, 0, 0, MjtSDFType::mjSDFTYPE_INTERSECTION,
            [-0.4, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
        ).unwrap();
        assert_relative_eq!(lens.distance(&data, &[0.0, 0.0, 0.0]), -0.1, epsilon = 1e-9);
        assert_relative_eq!(lens.distance(&data, &[1.0, 0.0, 0.0]), 0.5, epsilon = 1e-9);
    }

    #[test]
    #[should_panic(expected = "not compatible")]
    fn test_rejects_other_model() {
        let model = MjModel::from_xml_string(XML).unwrap();
        let other = MjModel::from_xml_string("<mujoco/>").unwrap();
        MjSdf::new(&model, 0).unwrap().distance(&MjData::new(&other), &[0.0; 3]);
    }
}
