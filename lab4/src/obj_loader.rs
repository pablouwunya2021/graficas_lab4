use std::fs::File;
use std::io::{BufRead, BufReader};
use std::f32::consts::PI;

#[derive(Clone, Copy)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub struct Model {
    pub vertices: Vec<Vec3>,
    pub faces: Vec<[usize; 3]>,
}

pub fn load_obj(path: &str) -> Model {
    let file = File::open(path).expect("No se pudo abrir el archivo OBJ");
    let reader = BufReader::new(file);

    let mut vertices = Vec::new();
    let mut faces = Vec::new();

    for line in reader.lines() {
        let line = line.unwrap();
        let parts: Vec<&str> = line.split_whitespace().collect();

        if parts.is_empty() {
            continue;
        }

        match parts[0] {
            "v" => {
                let x: f32 = parts[1].parse().unwrap();
                let y: f32 = parts[2].parse().unwrap();
                let z: f32 = parts[3].parse().unwrap();
                vertices.push(Vec3 { x, y, z });
            }
            "f" => {
                let mut face = [0usize; 3];
                for i in 0..3 {
                    let vertex = parts[i + 1].split('/').next().unwrap();
                    face[i] = vertex.parse::<usize>().unwrap() - 1;
                }
                faces.push(face);
            }
            _ => {}
        }
    }

impl Vec3 {
    pub fn rotate_y(&self, angle: f32) -> Vec3 {
        let rad = angle.to_radians();
        Vec3 {
            x: self.x * rad.cos() - self.z * rad.sin(),
            y: self.y,
            z: self.x * rad.sin() + self.z * rad.cos(),
        }
    }

    pub fn rotate_x(&self, angle: f32) -> Vec3 {
        let rad = angle.to_radians();
        Vec3 {
            x: self.x,
            y: self.y * rad.cos() - self.z * rad.sin(),
            z: self.y * rad.sin() + self.z * rad.cos(),
        }
    }
}

    Model { vertices, faces }
}
