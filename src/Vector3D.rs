//
// EPITECH PROJECT, 2023
// raytracer.rust
// File description:
// Vector3D
//

struct Vector3D {
    x: f64,
    y: f64,
    z: f64,
}

impl Vector3D {
    pub fn new() = Vector3D {x: 0.0, y: 0.0, z: 0.0}
    pub fn createVector(pointX: f64, pointY: f64, pointZ: f64) -> Self {
        Self { pointX, pointY, pointZ }
    }
}
