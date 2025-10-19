use crate::color::Color;

pub const WIDTH: usize = 800;
pub const HEIGHT: usize = 600;

pub struct FrameBuffer {
    pub buffer: Vec<u32>,
    width: usize,
    height: usize,
}

impl FrameBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            buffer: vec![0; width * height],
            width,
            height,
        }
    }

    pub fn clear(&mut self, color: Color) {
        let packed = color.to_u32();
        self.buffer.fill(packed);
    }

    pub fn set_pixel(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            let index = y as usize * self.width + x as usize;
            self.buffer[index] = color.to_u32();
        }
    }
}
