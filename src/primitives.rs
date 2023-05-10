//
// EPITECH PROJECT, 2023
// primitives.rs
// File description:
// primitives
//

use crate::formula;
use crate::math;
use crate::raytracer::Ray;

#[derive(Copy, Clone, Default)]
pub struct Pixel {
    pub r: u8,
    pub g: u8,
    pub b: u8
}

#[derive(Copy, Clone, Default)]
pub struct Sphere {
    pub center: math::Point3D,
    pub radius: f64,
}

#[derive(Copy, Clone, Default)]
pub struct Plane {
    pub origin: math::Point3D,
    pub normal: math::Vector3D,
    pub color: Pixel,
}

trait Primitive {
    // fn new(name: String) -> Self;
    fn hits(self, _ray: &mut Ray) -> Option<math::Point3D>;
    fn get_normal(self, hitpoint: math::Point3D) -> math::Vector3D;
}

impl Sphere {
    pub fn create_sphere(_center: math::Point3D, _radius: f64) -> Self {
        Self { center: _center, radius: _radius }
    }
}

impl Primitive for Plane {
    // pub fn create_plane(_origin: math::Point3D, _normal: math::Vector3D, _color: Pixel) -> Self {
    //     Self {origin: _origin, normal: _normal, color: _color}
    // }

    fn hits(self, _ray: &mut Ray) -> Option<math::Point3D> {
            _ray.direction = _ray.direction.normalize();
        let _normal = self.normal;
        let dot_result = _ray.direction.dot_product(_normal);
        if dot_result.abs() > (1.0 as f64).powf(-6.0) {
            let diff = self.origin - _ray.origin;
            let k = diff.dot_product(_normal) / dot_result;
            if k > (1.0 as f64).powf(-6.0) {
                return Some(math::Point3D::create_point(
                    _ray.origin.x + _ray.direction.x * k,
                    _ray.origin.y + _ray.direction.y * k,
                    _ray.origin.z + _ray.direction.z * k));
            }
        }
        return None;
    }

    fn get_normal(self, _hitpoint: math::Point3D) -> math::Vector3D {
        self.normal
    }
}

impl Primitive for Sphere {
    // fn new(name: String) -> Self {
    //     Sphere
    // }

    fn hits(self, _ray: &mut Ray) -> Option<math::Point3D> {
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
                Some(math::Point3D::create_point(
                    _ray.origin.x + _ray.direction.x * k,
                    _ray.origin.y + _ray.direction.y * k,
                    _ray.origin.z + _ray.direction.z * k))
                },
        }
    }

    fn get_normal(self, hitpoint:math::Point3D) -> math::Vector3D {
        (hitpoint - self.center).normalize()
    }
}
