use raylib::prelude::{
    Color, Image, RaylibDraw, RaylibDrawHandle, RaylibTexture2D, Rectangle, Texture2D,
};

use crate::point::Point;

pub struct Framebuffer {
    pub width: i32,
    pub height: i32,
    pixels: Vec<Color>,
    image: Image,
}

impl Framebuffer {
    pub fn new(width: i32, height: i32, background_color: Color) -> Framebuffer {
        let image = Image::gen_image_color(width, height, background_color);
        let pixels = vec![background_color; (width * height) as usize];

        Framebuffer {
            width,
            height,
            pixels,
            image,
        }
    }

    pub fn clear(&mut self, color: Color) {
        self.pixels.fill(color);

        for y in 0..self.height {
            for x in 0..self.width {
                self.image.draw_pixel(x, y, color);
            }
        }
    }

    pub fn point(&mut self, point: Point, color: Color) {
        if point.x < 0 || point.y < 0 {
            return;
        }

        if point.x >= self.width || point.y >= self.height {
            return;
        }

        let index = (point.y * self.width + point.x) as usize;
        self.pixels[index] = color;
        self.image.draw_pixel(point.x, point.y, color);
    }

    pub fn get_color(&self, point: Point) -> Option<Color> {
        if point.x < 0 || point.y < 0 {
            return None;
        }

        if point.x >= self.width || point.y >= self.height {
            return None;
        }

        let index = (point.y * self.width + point.x) as usize;
        Some(self.pixels[index])
    }

    pub fn image(&self) -> &Image {
        &self.image
    }

    pub fn update_texture(&self, texture: &mut Texture2D) {
        texture
            .update_texture(&self.image.get_image_data_u8(false))
            .unwrap();
    }

    pub fn draw_scaled(&self, draw: &mut RaylibDrawHandle, texture: &Texture2D) {
        let source = Rectangle::new(0.0, 0.0, self.width as f32, self.height as f32);
        let target = Rectangle::new(
            0.0,
            0.0,
            draw.get_screen_width() as f32,
            draw.get_screen_height() as f32,
        );

        draw.draw_texture_pro(texture, source, target, (0.0, 0.0), 0.0, Color::WHITE);
    }
}
