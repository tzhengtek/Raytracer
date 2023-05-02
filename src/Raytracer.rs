//
// EPITECH PROJECT, 2023
// Raytracer.rs
// File description:
// Raytracer
//

use crate::Math;

#[derive(Copy, Clone, Default)]

pub struct Ray {
    pub origin: Math::Point3D,
    pub direction: Math::Vector3D
}

pub struct Sphere {
    pub center: Math::Point3D,
    pub radius: f64,
}

impl Ray {
    pub fn new() -> Self {
        Default::default()
    }
    pub fn create_ray(origin: Math::Point3D, direction: Math::Vector3D) -> Self {
        Self { origin: origin, direction: direction }
    }
}

impl Sphere {
    pub fn create_sphere(center: Math::Point3D, radius: f64) -> Self {
        Self { center: center, radius: radius }
    }

    pub fn hits(self, _ray: Ray) -> bool {
        let _a = _ray.direction.length().powf(2.0);
        let _b = -2 * 
        return true;
    }
}