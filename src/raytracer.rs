//
// EPITECH PROJECT, 2023
// raytracer.rs
// File description:
// raytracer
//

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
    pub r: u8,
    pub g: u8,
    pub b: u8
}

pub struct AmbiantLight {
    pub intensity: f64,
}

pub struct PointLight {
    pub position:math::Point3D,
    pub intensity: f64,
}

pub struct DirectionalLight {
    pub direction:math::Vector3D,
    pub intensity: f64,
    pub r: u8,
    pub g: u8,
    pub b: u8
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
    pub fn create_sphere(center: math::Point3D, radius: f64, r: u8, g: u8, b: u8) -> Self {
        Self { center: center, radius: radius, r: r, g: g, b: b }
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
    pub fn create_ambiant_light(intensity: f64) -> Self {
        Self { intensity: intensity }
    }
}

impl PointLight {
    pub fn create_point_light(origin: math::Point3D, intensity: f64) -> Self {
        Self { position: origin, intensity: intensity }
    }
}

impl DirectionalLight {
    pub fn create_directional_light(direction: math::Vector3D, intensity: f64, r: u8, g: u8, b: u8) -> Self {
        Self { direction: direction, intensity: intensity, r: r, g: g, b: b }
    }
}
