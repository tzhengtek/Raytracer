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
}

#[derive(Copy, Clone, Default)]
pub struct Rectangle3D {
    pub origin: math::Point3D,
    pub bottom_side: math::Vector3D,
    pub left_side: math::Vector3D,
}

#[derive(Copy, Clone, Default)]
pub struct Camera {
    pub origin: math::Point3D,
    pub screen:Rectangle3D,
}

pub struct AmbiantLight {
    pub position:math::Point3D,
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

    pub fn hits(self, mut _ray: Ray) -> Option<math::Point3D> {
        let _origin = math::Vector3D::create_vector(_ray.origin.x, _ray.origin.y, _ray.origin.z);
        let _center = math::Vector3D::create_vector(self.center.x, self.center.y, self.center.z);
        _ray.direction = _ray.direction.normalize();
        let _a = _ray.direction.dot_product(_ray.direction);
        // eprintln!("a = {}", _a);
        let _b = 2.0 * (_ray.direction.dot_product(_origin - _center));
        let _c = (_origin - _center).dot_product(_origin - _center) - self.radius.powf(2.0);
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
        // let _vector = math::Vector3D::create_vector(
        math::Vector3D::create_vector(
            (hitpoint.x - self.center.x) / self.radius,
            (hitpoint.y - self.center.y) / self.radius,
            (hitpoint.z - self.center.z) / self.radius)
        // return _vector.normalize();
    }
}

impl Rectangle3D {
    pub fn create_rectangle(origin: math::Point3D, bottom_side: math::Vector3D, left_side:math::Vector3D) -> Self {
        Self { origin: origin, bottom_side: bottom_side, left_side: left_side}
    }
    pub fn point_at(self, mut u: f64, mut v: f64) -> math::Point3D {
        u = u.clamp(0.0, 1.0);
        v = v.clamp(0.0, 1.0);
        self.origin + self.bottom_side * u + self.left_side * v
    }
}

impl Camera {
    pub fn new() -> Self {
        let origin = math::Point3D { x: 0.0, y: 0.0, z: 0.0 };
        let screen = Rectangle3D {
            origin: math::Point3D {
                x: -0.96,
                y: -0.54,
                z: 1.0
            },
            bottom_side: math::Vector3D {
                x: 1.92,
                y: 0.0,
                z: 0.0
            },
            left_side: math::Vector3D {
                x: 0.0,
                y: 1.08,
                z: 0.0
            }
        };
        Camera { origin: origin, screen: screen }
    }
    pub fn ray(self, mut u: f64, mut v: f64) -> Ray {
        u = u.clamp(0.0, 1.0);
        v = v.clamp(0.0, 1.0);
        let pos = self.screen.point_at(u, v);
        let vec: math::Vector3D = math::Vector3D {
            x: pos.x - self.origin.x,
            y: pos.y - self.origin.y,
            z: pos.z - self.origin.z
        };
        Ray::create_ray(self.origin, vec)
    }
}

impl AmbiantLight {
    pub fn create_ambiant_light(origin: math::Point3D) -> Self {
        Self { position: origin }
    }
}
