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

#[derive(Copy, Clone, Default, Debug)]
pub struct Sphere {
    pub center: Option<math::Point3D>,
    pub radius: Option<f64>,
}

#[derive(Copy, Clone, Default, Debug)]
pub struct SpherBuilder {
    sphere: Sphere,
}

pub struct AmbiantLight {
    pub position:math::Point3D,
    pub intensity: f64,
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
        Self { center: Some(center), radius: Some(radius) }
    }

    pub fn hits(self, mut _ray: Ray) -> Option<math::Point3D> {
        let _origin = math::Vector3D::create_vector(_ray.origin.x, _ray.origin.y, _ray.origin.z);
        let _center = math::Vector3D::create_vector(self.center?.x, self.center?.y, self.center?.z);
        let _dist = _origin - _center;
        _ray.direction = _ray.direction.normalize();
        let _a = _ray.direction.dot_product(_ray.direction);
        let _b = 2.0 * (_ray.direction.dot_product(_dist));
        let _c = (_dist).dot_product(_dist) - self.radius?.powf(2.0);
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
        let center = self.center.unwrap_or_else(|| panic!("Sphere center not set!"));
        (hitpoint - center).normalize()
    }

    fn new() -> Self {
        Self {
            center: None,
            radius: None,
        }
    }
}

impl SpherBuilder {
    fn new() -> Self {
        Self {
            sphere: Sphere::new(),
        }
    }
    fn buiildradius(mut self, radius: f64) -> Self {
        self.sphere.radius = Some(radius);
        self
    }
    fn buildcenter(mut self, center: math::Point3D) -> Self {
        self.sphere.center = Some(center);
        self
    }
    fn build(self) -> Sphere {
        self.sphere
    }
}

impl AmbiantLight {
    pub fn create_ambiant_light(origin: math::Point3D, intensity: f64) -> Self {
        Self { position: origin, intensity: intensity }
    }
}
