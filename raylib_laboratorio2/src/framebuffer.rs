use raylib::prelude::*;

pub struct Framebuffer {
    pub width: i32,
    pub height: i32,
    pub background_color: Color,
    pub color_buffer: Image,
    cells: Vec<Color>, 
}

impl Framebuffer {
    pub fn new(width: i32, height: i32, background_color: Color) -> Self {
        let color_buffer = Image::gen_image_color(width, height, background_color);
        let cells = vec![background_color; (width * height) as usize];

        Framebuffer {
            width,
            height,
            background_color,
            color_buffer,
            cells,
        }
    }

    pub fn clear(&mut self) {
        // Corrección: Llamada directa a gen_image_color
        self.color_buffer = Image::gen_image_color(self.width, self.height, self.background_color);
        self.cells = vec![self.background_color; (self.width * self.height) as usize];
    }

    pub fn point(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.color_buffer.draw_pixel(x, y, color);
            let idx = (y * self.width + x) as usize;
            self.cells[idx] = color;
        }
    }

    pub fn get_color(&self, x: i32, y: i32) -> Color {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.cells[(y * self.width + x) as usize]
        } else {
            self.background_color
        }
    }

    pub fn swap_buffers(&self, window: &mut RaylibHandle, raylib_thread: &RaylibThread) {
        let screen_w = window.get_screen_width() as f32;
        let screen_h = window.get_screen_height() as f32;

        if let Ok(texture) = window.load_texture_from_image(raylib_thread, &self.color_buffer) {
            let mut renderer = window.begin_drawing(raylib_thread);
            renderer.clear_background(Color::BLACK);

            let scale_x = screen_w / self.width as f32;
            let scale_y = screen_h / self.height as f32;
            let scale = scale_x.min(scale_y);

            renderer.draw_texture_ex(&texture, Vector2::new(0.0, 0.0), 0.0, scale, Color::WHITE);
        }
    }

}
