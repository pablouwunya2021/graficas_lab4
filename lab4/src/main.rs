mod framebuffer;
mod color;
mod triangle;
mod obj_loader;

use framebuffer::{FrameBuffer, WIDTH, HEIGHT};
use color::Color;
use obj_loader::{load_obj, Vec3};
use triangle::draw_triangle;
use minifb::{Key, Window, WindowOptions};

fn main() {
    let mut window = Window::new(
        "Software Renderer - Rust",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )
    .unwrap();

    let mut framebuffer = FrameBuffer::new(WIDTH, HEIGHT);
    let model = load_obj("nave.obj");

    // Variables para controlar cámara
    let mut angle_y = 0.0;
    let mut angle_x = 0.0;
    let mut zoom = 100.0;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        framebuffer.clear(Color::new(0, 0, 0));

        // --- Controles ---
        if window.is_key_down(Key::Left) {
            angle_y -= 2.0;
        }
        if window.is_key_down(Key::Right) {
            angle_y += 2.0;
        }
        if window.is_key_down(Key::Up) {
            angle_x -= 2.0;
        }
        if window.is_key_down(Key::Down) {
            angle_x += 2.0;
        }
        if window.is_key_down(Key::W) {
            zoom += 5.0;
        }
        if window.is_key_down(Key::S) {
            zoom -= 5.0;
            if zoom < 10.0 {
                zoom = 10.0; // evitar zoom negativo
            }
        }

        // --- Dibujar modelo rotado ---
        for face in &model.faces {
            let v0 = model.vertices[face[0]]
                .rotate_y(angle_y)
                .rotate_x(angle_x);
            let v1 = model.vertices[face[1]]
                .rotate_y(angle_y)
                .rotate_x(angle_x);
            let v2 = model.vertices[face[2]]
                .rotate_y(angle_y)
                .rotate_x(angle_x);

            let x0 = (v0.x * zoom + WIDTH as f32 / 2.0) as i32;
            let y0 = (v0.y * zoom + HEIGHT as f32 / 2.0) as i32;
            let x1 = (v1.x * zoom + WIDTH as f32 / 2.0) as i32;
            let y1 = (v1.y * zoom + HEIGHT as f32 / 2.0) as i32;
            let x2 = (v2.x * zoom + WIDTH as f32 / 2.0) as i32;
            let y2 = (v2.y * zoom + HEIGHT as f32 / 2.0) as i32;

            draw_triangle(&mut framebuffer, x0, y0, x1, y1, x2, y2, Color::new(255, 255, 0));
        }

        window
            .update_with_buffer(&framebuffer.buffer, WIDTH, HEIGHT)
            .unwrap();
    }
}
