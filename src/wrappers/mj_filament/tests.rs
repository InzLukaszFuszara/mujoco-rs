//! Tests of the Filament renderer. A test that creates a context needs a display with a recent
//! OpenGL version, because MuJoCo ends the process without one:
//!
//! `cargo test --features filament mj_filament -- --include-ignored --test-threads 1`
use crate::wrappers::mj_model::{MjModel, MjtGeom, MjtLightType, MjtTexture};
use super::*;

/// Size of the images.
const WIDTH: i32 = 80;
const HEIGHT: i32 = 60;

/// Largest change of a color that the dithering causes.
const NOISE: u8 = 3;

/// Identity rotation.
const IDENTITY: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// Returns a camera at `y = -4` that looks along the y axis. The z axis points up.
fn camera() -> MjvGLCamera {
    MjvGLCamera {
        pos: [0.0, -4.0, 0.0], forward: [0.0, 1.0, 0.0], up: [0.0, 0.0, 1.0],
        frustum_center: 0.0, frustum_width: 0.0, frustum_bottom: -0.05, frustum_top: 0.05,
        frustum_near: 0.1, frustum_far: 100.0, orthographic: 0, projection: 0, distortion: [0.0; _],
    }
}

/// Viewport that covers a target.
fn viewport() -> MjrRectangle {
    MjrRectangle { left: 0, bottom: 0, width: WIDTH, height: HEIGHT }
}

fn context() -> MjrfContext {
    let config = MjrfContextConfig::default().with_graphics_api(MjrGraphicsApi::mjGRAPHICS_API_OPENGL);
    MjrfContext::new(&config).unwrap()
}

fn target(context: &MjrfContext) -> MjrfRenderTarget {
    let config = MjrfRenderTargetConfig { width: WIDTH, height: HEIGHT, ..Default::default() };
    MjrfRenderTarget::new(context, &config).unwrap()
}

/// Returns a unit sphere at the origin.
fn sphere(context: &MjrfContext) -> MjrfRenderable {
    let mut sphere = MjrfRenderable::new(context, &MjrfRenderableParams::default()).unwrap();
    sphere.set_geom_mesh(MjtGeom::mjGEOM_SPHERE, 16, 32, 1).unwrap();
    sphere.set_pose([0.0; 3], IDENTITY);
    sphere.set_size([1.0; 3]);
    // A renderable without a material is black.
    sphere.set_material(&MjrfMaterial::default()).unwrap();
    sphere
}

/// Returns a white directional light that shines along the view of [`camera`].
fn front_light(context: &MjrfContext) -> MjrfLight {
    let params = MjrfLightParams::default()
        .with_type(MjtLightType::mjLIGHT_DIRECTIONAL).with_intensity(100_000.0).with_color([1.0; 3]);
    let mut light = MjrfLight::new(context, &params).unwrap();
    light.set_pose([0.0, -4.0, 0.0], [0.0, 1.0, 0.0]);
    light
}

/// Returns a triangle that faces the camera and covers the center of the image.
fn triangle_config() -> MjrfMeshConfig {
    use {mjrVertexAttributeType::*, mjrVertexAttributeUsage::*};
    let mut config = MjrfMeshConfig { max_vertices: 3, max_indices: 3, num_attributes: 2, ..Default::default() };
    config.attributes[0] = MjrVertexAttribute::new(mjVERTEX_ATTRIBUTE_USAGE_POSITION, mjVERTEX_ATTRIBUTE_TYPE_FLOAT3);
    config.attributes[1] = MjrVertexAttribute::new(mjVERTEX_ATTRIBUTE_USAGE_NORMAL, mjVERTEX_ATTRIBUTE_TYPE_FLOAT3);
    config
}

fn triangle_data() -> MjrfMeshData {
    MjrfMeshData::default()
        .with_vertices(vec![[-1.0f32, 0.0, -1.0], [1.0, 0.0, -1.0], [0.0, 0.0, 1.0]])
        .with_vertices(vec![[0.0f32, -1.0, 0.0]; 3])
}

/// Renders one request and returns the RGB values at the center and at the bottom left corner.
fn render(context: &MjrfContext, target: &MjrfRenderTarget, request: MjrfRenderRequest<'_>) -> [[u8; 3]; 2] {
    let pixels = context.render(&[request.with_target(target)], Some(target)).unwrap().into_pixels().unwrap();
    let (width, height) = target.size();
    assert_eq!(pixels.len(), (width * height * 4) as usize);
    let at = |x: i32, y: i32| *pixels[((y * width + x) * 4) as usize..].first_chunk::<3>().unwrap();
    [at(width / 2, height / 2), at(0, 0)]
}

/// Returns a request that shows the exact segmentation colors.
fn segmentation(scene: &MjrfScene) -> MjrfRenderRequest<'_> {
    MjrfRenderRequest::new(scene, camera(), viewport())
        .with_draw_mode(MjrDrawMode::mjDRAW_MODE_SEGMENTATION_BY_ID)
}

/// The defaults must match the values that the header documents.
#[test]
fn test_option_defaults() {
    assert_eq!(MjrfShadowOpts::default().type_, MjrShadowType::mjSHADOW_TYPE_HARD as i32);
    assert!(MjrfMaterialOpts::default().enable_textures);
    // The library uses 0 for the intensity, although the header documents 100,000.
    assert!(!MjrfHeadlightOpts::default().enable);
    assert!(MjrfSkyboxOpts::default().enable);
    assert_eq!((MjrfHazeOpts::default().ratio, MjrfHazeOpts::default().slices), (0.3, 28));
    assert_eq!((MjrfFogOpts::default().density, MjrfFogOpts::default().cutoff), (0.1, f32::INFINITY));
    assert_eq!((MjrfBloomOpts::default().strength, MjrfBloomOpts::default().levels), (0.1, 6));
    assert_eq!(MjrfVignetteOpts::default().mid_point, 0.5);
    assert!(MjrfReflectionOpts::default().enable);
    assert_eq!(MjrfDepthOfFieldOpts::default().max_aperture_diameter, 0.01);
    assert_eq!(MjrfDitheringOpts::default().type_, MjrDitheringType::mjDITHERING_TYPE_TEMPORAL as i32);
    assert_eq!(MjrfColorGradingOpts::default().tone_mapper, MjrToneMapper::mjTONE_MAPPER_PBR_NEUTRAL as i32);
    assert!(MjrfAntialiasingOpts::default().fxaa_enable);
    assert_eq!(MjrfAmbientOcclusionOpts::default().low_pass_filter, MjrQuality::mjQUALITY_MEDIUM as i32);
    assert!(MjrfRenderOpts::default().post_processing);
    assert_eq!(*MjrfMaterial::default().color(), [1.0; 4]);
    assert_eq!(MjrfLightParams::default().image_diffuse_scale(), 1.0);
    assert_eq!(MjrfFrameStats::default().frame_rate, 0.0);
}

/// The options must follow the model and not only repeat the defaults.
#[test]
fn test_model_render_options() {
    let options = |headlight: i32| {
        let xml = format!(r#"<mujoco><visual><headlight active="{headlight}"/></visual></mujoco>"#);
        MjrfRenderOpts::from(&MjModel::from_xml_string(&xml).unwrap())
    };
    assert_ne!(options(0).headlight.enable, options(1).headlight.enable);
}

/// Filament ends the process for a camera without a volume.
#[test]
fn test_projection_check() {
    assert!(has_projection(&camera(), viewport()));
    assert!(has_projection(&MjvGLCamera { orthographic: 1, frustum_near: -1.0, ..camera() }, viewport()));
    for invalid in [
        MjvGLCamera { frustum_near: 0.0, ..camera() },
        MjvGLCamera { frustum_near: 100.0, ..camera() },
        MjvGLCamera { frustum_far: 0.05, ..camera() },
        MjvGLCamera { frustum_top: -0.05, ..camera() },
        MjvGLCamera { frustum_center: 1e30, ..camera() },
        MjvGLCamera { frustum_width: f32::NAN, ..camera() },
        MjvGLCamera { orthographic: 1, frustum_near: 100.0, ..camera() },
    ] {
        assert!(!has_projection(&invalid, viewport()), "{invalid:?}");
    }
}

/// A lit sphere covers the center of the image and not the corner.
#[test]
#[ignore = "needs a display with OpenGL"]
fn test_render_sphere() {
    let mut context = context();
    assert_eq!(context.renderer_info().renderer(), "filament");
    assert_eq!(context.renderer_info().backend(), "opengl");
    let target = target(&context);
    let mut scene = MjrfScene::new(&context).unwrap();
    let mut sphere = sphere(&context);
    sphere.set_material(&MjrfMaterial::default().with_color([1.0, 0.0, 0.0, 1.0])).unwrap();
    scene.add_renderable(&sphere).unwrap();

    let draw = |context: &MjrfContext, scene: &MjrfScene| {
        render(context, &target, MjrfRenderRequest::new(scene, camera(), viewport()))
    };
    let [dark, _] = draw(&context, &scene);
    let mut light = front_light(&context);
    assert_eq!(light.light_type(), MjtLightType::mjLIGHT_DIRECTIONAL);
    scene.add_light(&light).unwrap();
    let [lit, corner] = draw(&context, &scene);
    assert!(lit[0] > dark[0] + 50 && lit[0] > lit[1] + 50, "lit {lit:?}, dark {dark:?}");
    assert_eq!(corner, [0; 3]);

    light.set_active(false);
    assert!(draw(&context, &scene)[0][0].abs_diff(dark[0]) <= NOISE);
    light.set_active(true);
    light.set_color([0.0, 1.0, 0.0]);
    assert!(draw(&context, &scene)[0][0] < lit[0]);

    context.set_clear_color([0.0, 0.0, 1.0]);
    let [_, corner] = draw(&context, &scene);
    assert!(corner[2] > 200 && corner[0] < 50, "{corner:?}");
}

/// The scene keeps an object after the program drops it, and gives it back when the scene drops.
#[test]
#[ignore = "needs a display with OpenGL"]
fn test_scene_ownership() {
    let context = context();
    let target = target(&context);
    let mut scene = MjrfScene::new(&context).unwrap();
    let mut sphere = sphere(&context);
    sphere.set_material(&MjrfMaterial::default().with_segmentation_id(0x03_02_01)).unwrap();
    scene.add_renderable(&sphere).unwrap();
    scene.add_renderable(&sphere).unwrap();
    let mut other = MjrfScene::new(&context).unwrap();
    assert_eq!(other.add_renderable(&sphere), Err(MjrfError::InAnotherScene));
    assert!(!other.remove_renderable(&sphere));

    // The lower 24 bits of the identifier are the color.
    let mut visible = render(&context, &target, segmentation(&scene))[0];
    visible.sort();
    assert_eq!(visible, [1, 2, 3]);
    assert!(scene.remove_renderable(&sphere));
    assert_ne!(render(&context, &target, segmentation(&scene))[0], [1, 2, 3]);

    scene.add_renderable(&sphere).unwrap();
    drop(scene);
    other.add_renderable(&sphere).unwrap();
    drop(sphere);
    let mut visible = render(&context, &target, segmentation(&other))[0];
    visible.sort();
    assert_eq!(visible, [1, 2, 3]);

    // The objects keep the context.
    drop(context);
    other.set_msaa(4);
}

/// Objects of two contexts do not mix, because each C context destroys its own objects.
#[test]
#[ignore = "needs a display with OpenGL"]
fn test_foreign_objects() {
    let (context, other) = (context(), context());
    let mut scene = MjrfScene::new(&context).unwrap();
    assert_eq!(scene.add_renderable(&sphere(&other)), Err(MjrfError::ForeignObject));
    let light = MjrfLight::new(&other, &MjrfLightParams::default()).unwrap();
    assert_eq!(scene.add_light(&light), Err(MjrfError::ForeignObject));
    let foreign = target(&other);
    let request = MjrfRenderRequest::new(&scene, camera(), viewport()).with_target(&foreign);
    assert_eq!(context.render(&[request], Some(&foreign)).unwrap_err(), MjrfError::ForeignObject);
}

/// The requests that end the process in C return an error.
#[test]
#[ignore = "needs a display with OpenGL"]
fn test_render_request_checks() {
    let context = context();
    let mut target = target(&context);
    let scene = MjrfScene::new(&context).unwrap();
    let request = |viewport| MjrfRenderRequest::new(&scene, camera(), viewport);
    let error = |requests: &[MjrfRenderRequest<'_>], read| context.render(requests, read).unwrap_err();

    assert_eq!(error(&[], None), MjrfError::NoRequests);
    assert_eq!(error(&[request(viewport())], Some(&target)), MjrfError::ReadMismatch);
    assert_eq!(error(&[request(viewport()).with_target(&target)], None), MjrfError::ReadMismatch);
    for outside in [
        MjrRectangle { left: 1, ..viewport() },
        MjrRectangle { bottom: -1, ..viewport() },
        MjrRectangle { width: 0, ..viewport() },
        MjrRectangle { left: i32::MAX, ..viewport() },
    ] {
        assert_eq!(error(&[request(outside).with_target(&target)], Some(&target)), MjrfError::InvalidViewport);
    }
    let flat = MjvGLCamera { frustum_near: 0.0, ..camera() };
    let request = MjrfRenderRequest::new(&scene, flat, viewport()).with_target(&target);
    assert_eq!(error(&[request], Some(&target)), MjrfError::InvalidCamera);

    // A window request of a context without a window draws nothing.
    let request = MjrfRenderRequest::new(&scene, camera(), viewport());
    assert_eq!(context.render(&[request], None).unwrap().into_pixels(), None);

    assert!(matches!(target.resize(0, 10), Err(MjrfError::DimensionOutOfRange { value: 0, .. })));
    assert!(matches!(target.resize(10, 16385), Err(MjrfError::DimensionOutOfRange { value: 16385, .. })));
    target.resize(WIDTH / 2, HEIGHT / 2).unwrap();
    let small = MjrRectangle { width: WIDTH / 2, height: HEIGHT / 2, ..viewport() };
    render(&context, &target, MjrfRenderRequest::new(&scene, camera(), small));
}

/// The formats of a target define the number of bytes, and some of them are not readable.
#[test]
#[ignore = "needs a display with OpenGL"]
fn test_target_formats() {
    let context = context();
    let scene = MjrfScene::new(&context).unwrap();
    let read = |format: MjrPixelFormat| {
        let config = MjrfRenderTargetConfig {
            width: WIDTH, height: HEIGHT, color_format: format as i32, ..Default::default()
        };
        let target = MjrfRenderTarget::new(&context, &config)?;
        let request = MjrfRenderRequest::new(&scene, camera(), viewport()).with_target(&target);
        Ok(context.render(&[request], Some(&target))?.into_pixels().unwrap().len())
    };
    let num_pixels = (WIDTH * HEIGHT) as usize;
    assert_eq!(read(MjrPixelFormat::mjPIXEL_FORMAT_RGB8), Ok(num_pixels * 3));
    assert_eq!(read(MjrPixelFormat::mjPIXEL_FORMAT_R32F), Ok(num_pixels * 4));
    assert_eq!(read(MjrPixelFormat::mjPIXEL_FORMAT_R8), Err(MjrfError::UnsupportedFormat(1)));
    assert_eq!(read(MjrPixelFormat::mjPIXEL_FORMAT_UNKNOWN), Err(MjrfError::CreationFailed("render target")));
}

/// A mesh of the program covers the same pixels with and without indices.
#[test]
#[ignore = "needs a display with OpenGL"]
fn test_mesh() {
    let context = context();
    let target = target(&context);
    let mut scene = MjrfScene::new(&context).unwrap();
    let mut object = MjrfRenderable::new(&context, &MjrfRenderableParams::default()).unwrap();
    object.set_pose([0.0; 3], IDENTITY);
    object.set_size([1.0; 3]);
    object.set_material(&MjrfMaterial::default().with_segmentation_id(0x05_05_05)).unwrap();
    scene.add_renderable(&object).unwrap();

    for data in [
        triangle_data().with_indices_u16(vec![0, 1, 2]).with_computed_bounds(),
        triangle_data().with_bounds([-1.0, -0.1, -1.0], [1.0, 0.1, 1.0]),
    ] {
        let mut mesh = MjrfMesh::new(&context, &triangle_config()).unwrap();
        // SAFETY: the indices are less than 3.
        unsafe { mesh.upload(data) }.unwrap();
        object.set_mesh(&mesh, 0, 3).unwrap();
        assert_eq!(object.set_mesh(&mesh, 1, 3), Err(MjrfError::MeshRangeOutOfBounds {
            offset: 1, count: 3, num_indices: 3,
        }));
        // The renderable keeps the mesh.
        drop(mesh);
        let [center, corner] = render(&context, &target, segmentation(&scene));
        assert_eq!(center, [5; 3]);
        assert_ne!(corner, [5; 3]);
    }
}

/// Data that does not fit the parameters of the mesh would make C read past the arrays.
#[test]
#[ignore = "needs a display with OpenGL"]
fn test_mesh_checks() {
    let context = context();
    let upload = |config: MjrfMeshConfig, data| {
        let mut mesh = MjrfMesh::new(&context, &config)?;
        // SAFETY: the indices are less than 3.
        unsafe { mesh.upload(data) }
    };
    let mismatch = |name, expected, got| Err(MjrfError::LengthMismatch { name, expected, got });

    let short = MjrfMeshData::default().with_vertices(vec![[0.0f32; 3]; 3]);
    assert_eq!(upload(triangle_config(), short), mismatch("vertex arrays", 2, 1));
    let short = MjrfMeshData::default().with_vertices(vec![[0.0f32; 3]; 3]).with_vertices(vec![[0.0f32; 3]; 2]);
    assert_eq!(upload(triangle_config(), short), mismatch("bytes of a vertex array", 36, 24));
    let data = triangle_data().with_indices_u16(vec![0, 1]);
    assert_eq!(upload(triangle_config(), data), mismatch("indices", 3, 2));
    let data = triangle_data().with_indices_u32(vec![0, 1, 2]);
    assert_eq!(upload(triangle_config(), data), Err(MjrfError::IndexTypeMismatch));
    let long = MjrfMeshConfig { max_indices: 6, ..triangle_config() };
    assert_eq!(upload(long, triangle_data()), mismatch("indices", 6, 0));

    let mut flat = MjrfMeshConfig { num_attributes: 1, ..triangle_config() };
    flat.attributes[0].type_ = MjrVertexAttributeType::mjVERTEX_ATTRIBUTE_TYPE_FLOAT2 as i32;
    let data = MjrfMeshData::default().with_vertices(vec![[0.0f32; 2]; 3]).with_computed_bounds();
    assert_eq!(upload(flat, data), Err(MjrfError::BoundsNotComputable));

    let empty = MjrfMeshConfig { max_indices: 0, ..triangle_config() };
    assert!(matches!(upload(empty, triangle_data()), Err(MjrfError::MeshSizeOutOfRange { value: 0, .. })));
    let invalid = MjrfMeshConfig { num_attributes: 17, ..triangle_config() };
    assert_eq!(upload(invalid, triangle_data()), Err(MjrfError::CreationFailed("mesh")));
}

/// A texture changes the color, and the material that C returns still has it.
#[test]
#[ignore = "needs a display with OpenGL"]
fn test_material_texture() {
    let context = context();
    let target = target(&context);
    let mut scene = MjrfScene::new(&context).unwrap();
    let mut sphere = sphere(&context);
    scene.add_renderable(&sphere).unwrap();
    scene.add_light(&front_light(&context)).unwrap();
    let request = |scene| MjrfRenderRequest::new(scene, camera(), viewport());

    let config = MjrfTextureConfig {
        width: 2, height: 2, format: MjrPixelFormat::mjPIXEL_FORMAT_RGB8 as i32, ..Default::default()
    };
    let mut texture = MjrfTexture::new(&context, &config).unwrap();
    assert_eq!((texture.width(), texture.height()), (2, 2));
    assert_eq!(texture.upload(vec![0; 11]), Err(MjrfError::LengthMismatch { name: "pixels", expected: 12, got: 11 }));
    texture.upload([0, 255, 0].repeat(4)).unwrap();
    let material = MjrfMaterial::default().with_texture(MjrfTextureRole::Color, &texture).with_specular(0.25);
    sphere.set_material(&material).unwrap();
    // The renderable keeps the texture.
    drop((texture, material));
    let [center, _] = render(&context, &target, request(&scene));
    assert!(center[1] > center[0] + 50 && center[1] > center[2] + 50, "{center:?}");

    let mut material = sphere.material();
    assert_eq!(material.specular(), 0.25);
    assert!(material.has_texture(MjrfTextureRole::Color) && !material.has_texture(MjrfTextureRole::Orm));
    material.set_texture(MjrfTextureRole::Color, None);
    sphere.set_material(&material).unwrap();
    let [center, _] = render(&context, &target, request(&scene));
    assert!(center[0].abs_diff(center[1]) < 10, "{center:?}");
}

/// Filament ends the process for a sampler type that the material, light or skybox cannot use.
#[test]
#[ignore = "needs a display with OpenGL"]
fn test_sampler_types() {
    let context = context();
    let texture = |sampler: MjtTexture| {
        let config = MjrfTextureConfig {
            width: 4, height: 4, format: MjrPixelFormat::mjPIXEL_FORMAT_RGB8 as i32,
            sampler_type: sampler as i32, ..Default::default()
        };
        let mut texture = MjrfTexture::new(&context, &config).unwrap();
        texture.upload(vec![255; 48]).unwrap();
        texture
    };
    let flat = texture(MjtTexture::mjTEXTURE_2D);
    let cube = texture(MjtTexture::mjTEXTURE_CUBE);
    let skybox = texture(MjtTexture::mjTEXTURE_SKYBOX);
    assert_eq!(cube.sampler_type(), MjtTexture::mjTEXTURE_CUBE);

    let mut sphere = sphere(&context);
    let color = |texture| MjrfMaterial::default().with_texture(MjrfTextureRole::Color, texture);
    let incompatible = Err(MjrfError::IncompatibleTexture("material"));
    assert_eq!(sphere.set_material(&color(&skybox)), incompatible);
    assert_eq!(sphere.set_material(&color(&cube).with_metallic(0.5)), incompatible);
    assert_eq!(sphere.set_material(&color(&cube).with_decor(true)), incompatible);
    assert_eq!(sphere.set_material(&color(&cube).with_texture(MjrfTextureRole::Orm, &flat)), incompatible);
    assert_eq!(sphere.set_material(&color(&flat).with_texture(MjrfTextureRole::Normal, &cube)), incompatible);
    sphere.set_material(&color(&cube)).unwrap();

    let image_light = |texture| {
        let params = MjrfLightParams::default().with_type(MjtLightType::mjLIGHT_IMAGE)
            .with_intensity(1000.0).with_texture(texture);
        MjrfLight::new(&context, &params)
    };
    assert_eq!(image_light(&flat).unwrap_err(), MjrfError::IncompatibleTexture("image light"));
    let light = image_light(&cube).unwrap();

    let mut scene = MjrfScene::new(&context).unwrap();
    assert_eq!(scene.set_skybox(Some(&flat)), Err(MjrfError::IncompatibleTexture("skybox")));
    scene.set_skybox(Some(&skybox)).unwrap();
    scene.add_light(&light).unwrap();
    scene.add_renderable(&sphere).unwrap();
    // Each draw mode selects other materials.
    for draw_mode in [
        MjrDrawMode::mjDRAW_MODE_DEFAULT, MjrDrawMode::mjDRAW_MODE_WIREFRAME, MjrDrawMode::mjDRAW_MODE_ISLANDS,
    ] {
        let request = MjrfRenderRequest::new(&scene, camera(), viewport()).with_draw_mode(draw_mode);
        render(&context, &target(&context), request);
    }
    scene.set_skybox(None).unwrap();
}

/// The image that ships with MuJoCo is a valid KTX file.
#[test]
#[ignore = "needs a display with OpenGL"]
fn test_ktx_texture() {
    let context = context();
    let library = std::path::PathBuf::from(std::env::var_os("MUJOCO_DYNAMIC_LINK_DIR").unwrap());
    let bytes = std::fs::read(library.join("../bin/assets/ibl.ktx")).unwrap();
    let config = MjrfTextureConfig {
        width: bytes.len() as i32, height: 0, format: MjrPixelFormat::mjPIXEL_FORMAT_KTX as i32,
        sampler_type: MjtTexture::mjTEXTURE_CUBE as i32, ..Default::default()
    };
    let mut texture = MjrfTexture::new(&context, &config).unwrap();
    assert_eq!(texture.upload(bytes.clone()), Err(MjrfError::UnsupportedFormat(config.format)));
    // SAFETY: the file is a valid KTX 1 file with six faces.
    unsafe { texture.upload_ktx(bytes) }.unwrap();
    // The size comes from the header of the file.
    assert_eq!((texture.width(), texture.height()), (32, 32));
}

/// Each geom type and number of divisions either has a mesh or returns an error.
#[test]
#[ignore = "needs a display with OpenGL"]
fn test_geom_meshes() {
    let context = context();
    let mut object = sphere(&context);
    for geom in [
        MjtGeom::mjGEOM_PLANE, MjtGeom::mjGEOM_CAPSULE, MjtGeom::mjGEOM_ELLIPSOID, MjtGeom::mjGEOM_CYLINDER,
        MjtGeom::mjGEOM_BOX, MjtGeom::mjGEOM_ARROW, MjtGeom::mjGEOM_ARROW1, MjtGeom::mjGEOM_ARROW2,
        MjtGeom::mjGEOM_LINE, MjtGeom::mjGEOM_LINEBOX,
    ] {
        object.set_geom_mesh(geom, 1, 1, 1).unwrap();
    }
    for geom in [MjtGeom::mjGEOM_HFIELD, MjtGeom::mjGEOM_MESH, MjtGeom::mjGEOM_SDF, MjtGeom::mjGEOM_FLEX, MjtGeom::mjGEOM_NONE] {
        assert_eq!(object.set_geom_mesh(geom, 4, 4, 4), Err(MjrfError::UnsupportedGeom(geom)));
    }
    for divisions in [[0, 4, 4], [4, -1, 4], [4, 4, 1001]] {
        let [nstack, nslice, nquad] = divisions;
        assert!(object.set_geom_mesh(MjtGeom::mjGEOM_SPHERE, nstack, nslice, nquad).is_err());
    }
    object.set_geom_mesh(MjtGeom::mjGEOM_SPHERE, 1000, 1000, 1000).unwrap();
}

/// The setters must reach the light: a spot light that points away does not light the sphere.
#[test]
#[ignore = "needs a display with OpenGL"]
fn test_light_setters() {
    let context = context();
    let target = target(&context);
    let mut scene = MjrfScene::new(&context).unwrap();
    let sphere = sphere(&context);
    scene.add_renderable(&sphere).unwrap();
    let params = MjrfLightParams::default().with_type(MjtLightType::mjLIGHT_SPOT)
        .with_color([1.0; 3]).with_intensity(100_000.0).with_cutoff(60.0);
    let mut light = MjrfLight::new(&context, &params).unwrap();
    light.set_pose([0.0, -4.0, 0.0], [0.0, 1.0, 0.0]);
    scene.add_light(&light).unwrap();

    let mut brightness = |change: fn(&mut MjrfLight)| {
        change(&mut light);
        render(&context, &target, MjrfRenderRequest::new(&scene, camera(), viewport()))[0][0]
    };
    let lit = brightness(|_| {});
    assert!(lit > 50, "{lit}");
    assert!(brightness(|light| light.set_pose([0.0, -4.0, 0.0], [0.0, -1.0, 0.0])) < lit / 2);
    assert!(brightness(|light| light.set_pose([0.0, -4.0, 0.0], [0.0, 1.0, 0.0])).abs_diff(lit) <= NOISE);
    assert!(brightness(|light| light.set_range(1.0)) < lit / 2);
    assert!(brightness(|light| light.set_range(10.0)).abs_diff(lit) <= NOISE);
    assert!(brightness(|light| light.set_intensity(1.0)) < lit / 2);
    assert!(brightness(|light| light.set_intensity(100_000.0)).abs_diff(lit) <= NOISE);
    // These values are out of the documented ranges.
    brightness(|light| {
        light.set_cutoff(500.0);
        light.set_softness(5.0);
        light.set_bulb_radius(-1.0);
        light.set_shadow_map_size(-5);
        light.set_cast_shadow(true);
    });
    assert!(scene.remove_light(&light));
    assert!(!scene.remove_light(&light));
}

/// The headlight of a model lights the scene, and the scene does not keep the model.
#[test]
#[ignore = "needs a display with OpenGL"]
fn test_configure_from_model() {
    let context = context();
    let target = target(&context);
    let mut scene = MjrfScene::new(&context).unwrap();
    scene.add_renderable(&sphere(&context)).unwrap();
    let draw = |scene: &MjrfScene| {
        render(&context, &target, MjrfRenderRequest::new(scene, camera(), viewport()))[0]
    };
    let before = draw(&scene);
    let model = MjModel::from_xml_string(
        r#"<mujoco><visual><headlight active="1" diffuse="1 1 1"/></visual></mujoco>"#
    ).unwrap();
    scene.configure_from_model(&model);
    drop(model);
    let after = draw(&scene);
    assert!(after[0] > before[0] + 50, "before {before:?}, after {after:?}");
    context.flush();
}
