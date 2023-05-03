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

pub struct Rectangle3D {
    pub origin: Math::Point3D,
    pub bottom_side: Math::Vector3D,
    pub left_side: Math::Vector3D,
}

pub struct Camera {
    pub origin: Math::Point3D,
    pub screen:Rectangle3D,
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
        // let _b = -2 * 
        return true;
    }
}

impl Rectangle3D {
    pub fn create_rectangle(origin: Math::Point3D, bottom_side: Math::Vector3D, left_side:Math::Vector3D) -> Self {
        Self { origin: origin, bottom_side: bottom_side, left_side: left_side}
    }
    pub fn point_at(self, mut u: f64, mut v: f64) -> Math::Point3D {
        u = u.clamp(0.0, 1.0);
        v = v.clamp(0.0, 1.0);
        Math::Point3D {
            x: self.origin.x + (self.bottom_side.x + self.left_side.x) * u,
            y: self.origin.y + (self.bottom_side.y + self.left_side.y) * v,
            z: self.origin.z
        }
    }
}

impl Camera {
    pub fn ray(self, mut u: f64, mut v: f64) -> Ray {
        u = u.clamp(0.0, 1.0);
        v = v.clamp(0.0, 1.0);
        let pos = self.screen.point_at(u, v);
        let vec: Math::Vector3D = Math::Vector3D {
            x: pos.x - self.origin.x,
            y: pos.y - self.origin.y,
            z: pos.z - self.origin.z
        };
        Ray::create_ray(self.origin, vec)
    }
}
