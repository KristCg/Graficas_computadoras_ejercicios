mod camera;
mod cube;
mod framebuffer;
mod hittable;
mod light;
mod ray;
mod scene;
mod texture;
mod textured_cube;
mod vec3;

use camera::Camera;
use cube::Cube;
use framebuffer::Framebuffer;
use light::PointLight;
use raylib::prelude::*;
use scene::Scene;
use texture::CheckerTexture;
use textured_cube::TexturedCube;
use vec3::Vec3;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn render_scene(scene: &Scene, camera: &Camera) -> Framebuffer {
    let mut framebuffer = Framebuffer::new(WIDTH as i32, HEIGHT as i32);

    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let ray = camera.get_ray(x, y);
            let color = scene.trace(&ray);
            framebuffer.set_pixel(x as i32, y as i32, color);
        }
    }

    framebuffer
}

fn build_camera() -> Camera {
    let origin = Vec3::new(2.2, 1.8, 4.0);
    let look_at = Vec3::new(0.0, 0.0, 0.0);
    let world_up = Vec3::new(0.0, 1.0, 0.0);
    Camera::new(origin, look_at, world_up, 45.0, WIDTH, HEIGHT)
}

fn build_plain_cube_scene() -> Scene {
    let mut scene = Scene::new(Vec3::new(0.05, 0.05, 0.1), 0.15);

    let cube = Cube::new(Vec3::new(0.0, 0.0, 0.0), 2.0, Vec3::new(0.85, 0.35, 0.1));
    scene.add_object(Box::new(cube));

    scene.add_light(PointLight::new(
        Vec3::new(4.0, 5.0, 3.0),
        1.0,
        Vec3::new(1.0, 1.0, 1.0),
    ));
    scene.add_light(PointLight::new(
        Vec3::new(-3.0, 2.0, -2.0),
        0.3,
        Vec3::new(0.5, 0.6, 1.0),
    ));

    scene
}

fn build_textured_cube_scene() -> Scene {
    let mut scene = Scene::new(Vec3::new(0.05, 0.05, 0.1), 0.15);

    let checker = CheckerTexture::new(
        Vec3::new(0.95, 0.95, 0.95), 
        Vec3::new(0.1, 0.1, 0.15),   
        4.0,                         
    );
    let cube = TexturedCube::new(Vec3::new(0.0, 0.0, 0.0), 2.0, checker);
    scene.add_object(Box::new(cube));

    scene.add_light(PointLight::new(
        Vec3::new(4.0, 5.0, 3.0),
        1.0,
        Vec3::new(1.0, 1.0, 1.0),
    ));
    scene.add_light(PointLight::new(
        Vec3::new(-3.0, 2.0, -2.0),
        0.3,
        Vec3::new(0.5, 0.6, 1.0),
    ));

    scene
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WIDTH as i32, HEIGHT as i32)
        .title("Raytracer de cubos - Rust + raylib")
        .build();
    rl.set_target_fps(60);

    let camera = build_camera();

    let plain_fb = render_scene(&build_plain_cube_scene(), &camera);
    let textured_fb = render_scene(&build_textured_cube_scene(), &camera);

    plain_fb.export("cubo.png");
    textured_fb.export("cubo_texturizado.png");

    let plain_texture = plain_fb.to_texture(&mut rl, &thread);
    let textured_texture = textured_fb.to_texture(&mut rl, &thread);

    let mut showing_textured = false;

    while !rl.window_should_close() {
        if rl.is_key_pressed(KeyboardKey::KEY_SPACE) {
            showing_textured = !showing_textured;
        }

        let current_texture = if showing_textured {
            &textured_texture
        } else {
            &plain_texture
        };

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);
        d.draw_texture(current_texture, 0, 0, Color::WHITE);

        let label = if showing_textured {
            "Cubo texturizado (checker)"
        } else {
            "Cubo solido"
        };
        d.draw_text(label, 12, 12, 22, Color::RAYWHITE);
        d.draw_text(
            "Presiona ESPACIO para alternar de figura",
            12,
            HEIGHT as i32 - 30,
            18,
            Color::LIGHTGRAY,
        );
    }
}

