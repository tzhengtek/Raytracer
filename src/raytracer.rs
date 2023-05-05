//
// EPITECH PROJECT, 2023
// raytracer.rs
// File description:
// raytracer
//

use std::f64::consts::PI;

use crate::math;
use crate::formula;

#[derive(Copy, Clone, Default)]
pub struct Ray {
    pub origin: math::Point3D,
    pub direction: math::Vector3D
}

#[derive(Copy, Clone, Default)]
pub struct Sphere {
    pub center: math::Point3D,
    pub radius: f64,
}

#[derive(Copy, Clone, Default)]
pub struct Rectangle3D {
    pub origin: math::Point3D,
    pub bottom_side: math::Vector3D,
    pub left_side: math::Vector3D,
}

#[derive(Copy, Clone, Default)]
pub struct Camera {
    pub width: i32,
    pub height: i32,
    pub origin: math::Point3D,
    pub direction: math::Vector3D,
    pub fov: u16,
}

#[derive(Copy, Clone, Default)]
pub struct Pixel {
    pub r: u8,
    pub g: u8,
    pub b: u8
}


impl Ray {
    pub fn create_ray(origin: math::Point3D, direction: math::Vector3D) -> Self {
        Self { origin: origin, direction: direction }
    }
}

impl Sphere {
    pub fn create_sphere(center: math::Point3D, radius: f64) -> Self {
        Self { center: center, radius: radius }
    }

    pub fn hits(self, _ray: Ray) -> Option<math::Vector3D> {
        let _origin = math::Vector3D::create_vector(_ray.origin.x, _ray.origin.y, _ray.origin.z);
        let _center = math::Vector3D::create_vector(self.center.x, self.center.y, self.center.z);
        let _a = _ray.direction.dot_product(_ray.direction);
        let _b = 2.0 * (_ray.direction.dot_product(_origin - _center));
        let _c = (_origin - _center).dot_product(_origin - _center) - self.radius.powf(2.0);
        let result = formula::quadratic_solve(_a, _b, _c);
        match result {
            None => None,
            Some(k) => Some(math::Vector3D::create_vector(
                                _ray.origin.x + _ray.direction.x * k,
                                _ray.origin.y + _ray.direction.y * k,
                                _ray.origin.z + _ray.direction.z * k))
        }
    }
}

impl Camera {
    pub fn new(width: i32, height: i32) -> Self {
        let origin = math::Point3D { x: 0.0, y: 0.0, z: 0.0 };
        let direction = math::Vector3D { x: 0.0, y: 0.0, z: 10.0 };
        Self { origin: origin, width: width, height, direction: direction, fov: 90}
    }
    pub fn ray(self, x: usize, y: usize) -> Ray {
        let dist = (self.height as f64 / 2.0) / ((PI / 180.0) * (self.fov as f64 * 0.5)).tan();
        let mut dir = self.direction.normalize() * dist;
        dir += math::Vector3D {
            x: x as f64 - self.width as f64 / 2.0,
            y: self.height as f64 / 2.0 - y as f64,
            z: 0.0
        };
        Ray::create_ray(self.origin, dir)
    }
}
