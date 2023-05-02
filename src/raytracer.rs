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

pub struct Sphere {
    pub center: math::Point3D,
    pub radius: f64,
}

impl Ray {
    pub fn new() -> Self {
        Default::default()
    }
    pub fn create_ray(origin: math::Point3D, direction: math::Vector3D) -> Self {
        Self { origin: origin, direction: direction }
    }
}

impl Sphere {
    pub fn create_sphere(center: math::Point3D, radius: f64) -> Self {
        Self { center: center, radius: radius }
    }

    pub fn hits(self, _ray: Ray) -> bool {
        let _origin = math::Vector3D::create_vector(_ray.origin.x, _ray.origin.y, _ray.origin.z);
        let _center = math::Vector3D::create_vector(self.center.x, self.center.y, self.center.z);
        let _a = _ray.direction.dot_product(_ray.direction);
        let _b = 2.0 * (_ray.direction.dot_product(_origin - _center));
        let _c = (_origin - _center).dot_product(_origin - _center) - self.radius.powf(2.0);
        let discriminant = formula::quadratic_solve(_a, _b, _c);
        println!("{}", discriminant);
        return true;
    }
}