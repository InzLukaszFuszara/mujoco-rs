//! Example on how to draw a simulation with the Filament renderer.
//! The scene is built by the program: one renderable per geom, two lights and a floor texture.
//! The camera moves as if the user drags the mouse. The images are written to the files `filament_<step>.ppm` in the temporary directory.
use mujoco_rs::prelude::*;
use std::io::Write;
use std::fs::File;

const EXAMPLE_MODEL: &str = r#"
<mujoco>
  <worldbody>
    <geom type="plane" size="3 3 .1"/>
    <body pos="-.6 0 1">
      <freejoint/>
      <geom type="sphere" size=".3" rgba=".9 .2 .1 1"/>
    </body>
    <body pos=".1 0 1.2" euler="30 20 0">
      <freejoint/>
      <geom type="box" size=".25 .2 .3" rgba=".1 .6 .2 1"/>
    </body>
    <body pos=".9 0 1.4" euler="0 60 0">
      <freejoint/>
      <geom type="capsule" size=".15 .3" rgba=".1 .3 .9 .5"/>
    </body>
  </worldbody>
</mujoco>
"#;

/// Size of the images.
const WIDTH: i32 = 640;
const HEIGHT: i32 = 480;

/// Number of simulation steps between two images.
const NSTEP: usize = 60;

/// Camera motion after each image, as fractions of the window height.
const MOTIONS: [(MjtMouse, f64, f64); 5] = [
    (MjtMouse::mjMOUSE_ROTATE_H, 0.2, 0.0),
    (MjtMouse::mjMOUSE_ROTATE_V, 0.0, -0.1),
    (MjtMouse::mjMOUSE_ZOOM, 0.0, -0.3),
    (MjtMouse::mjMOUSE_MOVE_H, 0.1, 0.0),
    (MjtMouse::mjMOUSE_ROTATE_H, -0.4, 0.0),
];

/// Number of squares along a side of the floor texture.
const NSQUARE: usize = 16;

fn main() {
    let model = MjModel::from_xml_string(EXAMPLE_MODEL).unwrap();
    let mut data = MjData::new(&model);

    /* Create the context, the target and the scene */
    let context = MjrfContext::new(&MjrfContextConfig::default().with_graphics_api(MjrGraphicsApi::mjGRAPHICS_API_OPENGL)).unwrap();
    let target = MjrfRenderTarget::new(&context, &MjrfRenderTargetConfig {
        width: WIDTH, height: HEIGHT, color_format: MjrPixelFormat::mjPIXEL_FORMAT_RGB8 as i32,
        ..Default::default()
    }).unwrap();
    let mut scene = MjrfScene::new(&context).unwrap();

    /* Add the lights. The scene keeps them after the variables go out of scope */
    for (position, direction, intensity) in [
        ([-2.0, -2.0, 4.0], [0.4, 0.4, -0.8], 80_000.0),
        ([3.0, -1.0, 3.0], [-0.6, 0.2, -0.7], 20_000.0),
    ] {
        let params = MjrfLightParams::default()
            .with_type(MjtLightType::mjLIGHT_DIRECTIONAL)
            .with_color([1.0; 3])
            .with_intensity(intensity);
        let mut light = MjrfLight::new(&context, &params).unwrap();
        light.set_pose(position, direction);
        scene.add_light(&light).unwrap();
    }

    /* Create a checker texture for the floor */
    let mut texture = MjrfTexture::new(&context, &MjrfTextureConfig {
        width: NSQUARE as i32, height: NSQUARE as i32,
        format: MjrPixelFormat::mjPIXEL_FORMAT_RGB8 as i32,
        ..Default::default()
    }).unwrap();
    let pixels = (0..NSQUARE * NSQUARE)
        .flat_map(|i| [if (i / NSQUARE + i).is_multiple_of(2) { 90 } else { 200 }; 3])
        .collect();
    texture.upload(pixels).unwrap();

    /* Add one renderable per geom */
    let mut renderables = (0..model.geom_type().len()).map(|i| {
        let mut renderable = MjrfRenderable::new(&context, &MjrfRenderableParams::default()).unwrap();
        renderable.set_geom_mesh(model.geom_type()[i].into(), 16, 32, 4).unwrap();

        // The renderer needs the size along each axis.
        let [x, y, z] = model.geom_size()[i].map(|x| x as f32);
        renderable.set_size(match model.geom_type()[i] {
            MjtGeomBase::mjGEOM_SPHERE => [x, x, x],
            MjtGeomBase::mjGEOM_CAPSULE => [x, x, y],
            _ => [x, y, z],
        });

        let mut material = MjrfMaterial::default()
            .with_color(model.geom_rgba()[i])
            .with_metallic(0.0)
            .with_roughness(0.7);
        if model.geom_type()[i] == MjtGeomBase::mjGEOM_PLANE {
            material = material.with_texture(MjrfTextureRole::Color, &texture);
        }
        renderable.set_material(&material).unwrap();
        scene.add_renderable(&renderable).unwrap();
        renderable
    }).collect::<Vec<_>>();

    let mut camera = MjvCamera::new_free(&model);
    (camera.distance, camera.azimuth, camera.elevation) = (5.0, 90.0, -25.0);
    let viewport = MjrRectangle { left: 0, bottom: 0, width: WIDTH, height: HEIGHT };

    data.forward();
    for (image, (action, dx, dy)) in MOTIONS.into_iter().enumerate() {
        /* Copy the poses from the simulation */
        for (renderable, (position, rotation)) in renderables.iter_mut().zip(data.geom_xpos().iter().zip(data.geom_xmat())) {
            renderable.set_pose(position.map(|x| x as f32), rotation.map(|x| x as f32));
        }

        /* Render and read the pixels */
        let request = MjrfRenderRequest::new(&scene, camera.to_gl_camera(&data), viewport).with_target(&target);
        let pixels = context.render(&[request], Some(&target)).unwrap().into_pixels().unwrap();

        let path = std::env::temp_dir().join(format!("filament_{image}.ppm"));
        let mut file = File::create(&path).unwrap();
        writeln!(file, "P6 {WIDTH} {HEIGHT} 255").unwrap();
        file.write_all(&pixels).unwrap();
        println!("t = {:.2} s: {}", data.time(), path.display());

        camera.move_(action, &model, dx, dy);
        for _ in 0..NSTEP {
            data.step();
        }
    }
}
