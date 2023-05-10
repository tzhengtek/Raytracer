//
// EPITECH PROJECT, 2023
// raytracer.rs
// File description:
// raytracer
//

use serde::Deserialize;
use serde::Serialize;
use crate::math;
use crate::formula;


#[derive(Copy, Clone, Default)]
pub struct Ray {
    pub origin: math::Point3D,
    pub direction: math::Vector3D
}

#[derive(Serialize, Deserialize, Copy, Clone, Default, Debug)]
pub struct Sphere {
    pub center: math::Point3D,
    pub color: Pixel,
    pub radius: f64,
}

#[derive(Copy, Clone, Default)]
pub struct Plane {
    pub origin: math::Point3D,
    pub normal: math::Vector3D,
    pub color: Pixel,
}

pub struct AmbiantLight {
    pub position:math::Point3D,
    pub intensity: f64,
}

#[derive(Serialize, Deserialize, Copy, Clone, Default, Debug)]
pub struct Pixel {
    pub r: u8,
    pub g: u8,
    pub b: u8
}

impl Ray {
    pub fn create_ray(_origin: math::Point3D, _direction: math::Vector3D) -> Self {
        Self { origin: _origin, direction: _direction }
    }
}

impl Plane {
    pub fn create_plane(_origin: math::Point3D, _normal: math::Vector3D, _color: Pixel) -> Self {
        Self {origin: _origin, normal: _normal, color: _color}
    }

    pub fn hits(&self, mut _ray: Ray) -> Option<math::Point3D> {
        _ray.direction = _ray.direction.normalize();
        let _normal = self.normal.normalize();
        let dot_result = _ray.direction.dot_product(_normal);
        if dot_result.abs() > 0.0 {
            let diff = self.origin - _ray.origin;
            let k = diff.dot_product(_normal) / dot_result;
            if k > 0.0 {
                return Some(math::Point3D::create_point(
                    _ray.origin.x + _ray.direction.x * k,
                    _ray.origin.y + _ray.direction.y * k,
                    _ray.origin.z + _ray.direction.z * k));
            }
        }
        return None;
    }

    pub fn get_normal(self, _hitpoint: math::Point3D) -> math::Vector3D {
        self.normal
    }
}

impl Sphere {
    pub fn create_sphere(center: math::Point3D, radius: f64, color: Pixel) -> Self {
        Self { center, radius, color }
    }

    pub fn hits(self, mut _ray: Ray) -> Option<math::Point3D> {
        let _origin = math::Vector3D::create_vector(_ray.origin.x, _ray.origin.y, _ray.origin.z);
        let _center = math::Vector3D::create_vector(self.center.x, self.center.y, self.center.z);
        let _dist = _origin - _center;
        _ray.direction = _ray.direction.normalize();
        let _a = _ray.direction.dot_product(_ray.direction);
        let _b = 2.0 * (_ray.direction.dot_product(_dist));
        let _c = (_dist).dot_product(_dist) - self.radius.powf(2.0);
        let result = formula::quadratic_solve(_a, _b, _c);
        match result {
            None => None,
            Some(k) => {
                println!("{}", k);
                Some(math::Point3D::create_point(
                    _ray.origin.x + _ray.direction.x * k,
                    _ray.origin.y + _ray.direction.y * k,
                    _ray.origin.z + _ray.direction.z * k))
                },
        }
    }

    pub fn get_normal(self, hitpoint:math::Point3D) -> math::Vector3D {
        (hitpoint - self.center).normalize()
    }
}

impl AmbiantLight {
    pub fn create_ambiant_light(origin: math::Point3D, intensity: f64) -> Self {
        Self { position: origin, intensity: intensity }
    }
}
