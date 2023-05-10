//
// EPITECH PROJECT, 2023
// camera.rs
// File description:
// camera
//

use std::f64::consts::PI;
use crate::math;
use crate::raytracer::Ray;

#[derive(Copy, Clone, Default)]
pub struct Camera {
    pub width: i32,
    pub height: i32,
    pub origin: math::Point3D,
    pub direction: math::Vector3D,
    pub fov: f32,
}

impl Camera {
    pub fn new(width: i32, height: i32) -> Self {
        let origin = math::Point3D { x: 0.0, y: 0.0, z: 0.0 };
        let direction = math::Vector3D { x: 0.0, y: 0.0, z: 10.0 };
        Self { origin: origin, width: width, height, direction: direction, fov: 90.0}
    }

    pub fn create_camera(width: i32, height: i32, origin: math::Point3D, mut direction: math::Vector3D, fov: f32) -> Self {
        if direction.x == 0.0 && direction.y == 0.0 && direction.z == 0.0 {
            direction.z = 1.0;
        }
        Self { width: width, height: height, origin: origin, direction: direction, fov: fov}
    }

    pub fn ray(self, x: usize, y: usize) -> Ray {
        let dist = (self.height as f64 / 2.0) / ((PI / 180.0) * (self.fov as f64 * 0.5)).tan();
        let mut dir = self.direction.normalize() * dist;
        dir += math::Vector3D {
            x: x as f64 - self.width as f64 / 2.0 + self.origin.x as f64,
            y: self.height as f64 / 2.0 - y as f64 + self.origin.y as f64,
            z: 0.0 + self.origin.z as f64
        };
        Ray::create_ray(self.origin, dir)
    }
}