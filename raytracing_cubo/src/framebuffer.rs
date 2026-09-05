use crate::vec3::Vec3;
use raylib::prelude::*;

pub struct Framebuffer {
    pub width: i32,
    pub height: i32,
    image: Image,
}

impl Framebuffer {
    pub fn new(width: i32, height: i32) -> Self {
        Framebuffer {
            width,
            height,
            image: Image::gen_image_color(width, height, Color::BLACK),
        }
    }

    pub fn set_pixel(&mut self, x: i32, y: i32, color: Vec3) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return;
        }
        let color = color.clamp01();
        let r = (color.x * 255.0) as u8;
        let g = (color.y * 255.0) as u8;
        let b = (color.z * 255.0) as u8;
        self.image.draw_pixel(x, y, Color::new(r, g, b, 255));
    }

    pub fn to_texture(&self, rl: &mut RaylibHandle, thread: &RaylibThread) -> Texture2D {
        rl.load_texture_from_image(thread, &self.image)
            .expect("No se pudo subir el framebuffer como textura")
    }

    pub fn export(&self, path: &str) {
        self.image.export_image(path);
    }
}