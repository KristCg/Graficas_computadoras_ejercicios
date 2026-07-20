use raylib::prelude::*;

pub struct Framebuffer {
    pub width: i32,
    pub height: i32,
    pub background_color: Color,
    pub color_buffer: Image,
}

impl Framebuffer {
    pub fn new(width: i32, height: i32, background_color: Color) -> Self {
        let color_buffer = Image::gen_image_color(width, height, background_color);
        Framebuffer {
            width,
            height,
            background_color,
            color_buffer,
        }
    }
    pub fn set_pixel(&mut self, x: i32, y: i32, color: Color) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return;
        }
        self.color_buffer.draw_pixel(x, y, color);
    }
    pub fn export(&mut self, filename: &str) {
        self.color_buffer.export_image(filename);
    }
}