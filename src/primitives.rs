//
// EPITECH PROJECT, 2023
// primitives.rs
// File description:
// primitives
//

use std::fmt;
use serde::Deserialize;
use serde::Serialize;
use crate::formula;
use crate::math::*;
use crate::raytracer::Ray;

#[derive(Serialize, Deserialize, Copy, Clone, Default, Debug)]
pub struct Pixel {
    pub r: u8,
    pub g: u8,
    pub b: u8
}

#[derive(Serialize, Deserialize, Copy, Clone, Default, Debug)]
pub struct Sphere {
    pub center: Point3D,
    pub radius: f64,
    pub color: Pixel
}

#[derive(Serialize, Deserialize, Copy, Clone, Default, Debug)]
pub struct Cone {
    pub origin: Point3D,
    pub angle: f64,
    pub direction: Vector3D,
    pub height: f64,
    pub color: Pixel
}

#[derive(Serialize, Deserialize, Copy, Clone, Default, Debug)]
pub struct Plane {
    pub origin: Point3D,
    pub normal: Vector3D,
    pub color: Pixel,
}

#[derive(Serialize, Deserialize, Copy, Clone, Default, Debug)]
pub struct Cylinder {
    pub origin: Point3D,
    pub direction: Vector3D,
    pub radius: f64,
    pub height: f64,
    pub color: Pixel,
}

pub trait Primitive: Sync + Send {
    fn hits(&self, _ray: &mut Ray) -> Option<Point3D>;
    fn get_normal(&self, hitpoint: Point3D) -> Vector3D;
    fn get_color(&self) -> Pixel;
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result;
}

impl Sphere {
    pub fn create_sphere(_origin: Point3D, _radius: f64, _color: Pixel) -> Self {
        Self { center: _origin, radius: _radius, color: _color }
    }
}

impl fmt::Debug for dyn Primitive {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.fmt(f)
    }
}

impl Primitive for Cone {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}\n", self)
    }

    fn get_color(&self) -> Pixel {
        self.color
    }

    fn hits(&self, _ray: &mut Ray) -> Option<Point3D> {
        let direction = _ray.direction.normalize();
        let _origin = Vector3D::create_vector(_ray.origin.x, _ray.origin.y, _ray.origin.z);
        let _center = Vector3D::create_vector(self.origin.x, self.origin.y, self.origin.z);
        let _dist = _center - _origin;
        let _a = direction.dot_product(self.direction).powf(2.0) - self.angle.powf(2.0);
        let _b = 2.0 * (direction.dot_product(self.direction) * _dist.dot_product(self.direction) - direction.dot_product(_dist) * self.angle.powf(2.0));
        let _c = _dist.dot_product(self.direction).powf(2.0) - _dist.dot_product(_dist) * self.angle.powf(2.0);
        let result = formula::quadratic_solve(_a, _b, _c);
        eprintln!("{:?} {:?} {:?}", _a, _b, _c);
        match result {
            None => None,
            Some(k) => {
                Some(Point3D::create_point(
                    _ray.origin.x + _ray.direction.x * k,
                    _ray.origin.y + _ray.direction.y * k,
                    _ray.origin.z + _ray.direction.z * k))
                }
        }
    }

    fn get_normal(&self, hitpoint: Point3D) -> Vector3D {
        (hitpoint - self.origin).normalize()
        // let direction = self.direction.normalize();
        // if (_hitpoint - self.top_center).length() < self.radius {
        //     return direction;
        // }
        // if (_hitpoint - self.top_center).length() > self.radius {
        //     return -1.0 * direction;
        // }
        // let t = (_hitpoint - self.bottom_center).dot_product(direction);
        // let point = self.bottom_center + t * direction;
        // (_hitpoint - point).normalize()
    }
}

impl Primitive for Cylinder {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}\n", self)
    }

    fn get_color(&self) -> Pixel {
        self.color
    }

    fn hits(&self, _ray: &mut Ray) -> Option<Point3D> {
        let direction = _ray.direction.normalize();
        let _a = direction.x.powf(2.0) + direction.z.powf(2.0);
        let _b = 2.0 * ((_ray.origin.x - self.origin.x) * direction.x + (_ray.origin.z - self.origin.z) * direction.z);
        let _c = (_ray.origin.x - self.origin.x).powf(2.0) + (_ray.origin.z - self.origin.z).powf(2.0) - self.radius.powf(2.0);
        let result = formula::quadratic_solve(_a, _b, _c);
        match result {
            None => None,
            Some(k) => {
                Some(Point3D::create_point(
                    _ray.origin.x + _ray.direction.x * k,
                    _ray.origin.y + _ray.direction.y * k,
                    _ray.origin.z + _ray.direction.z * k))
                }
        }
    }

    fn get_normal(&self, hitpoint: Point3D) -> Vector3D {
        (hitpoint - self.origin).normalize()
        // let direction = self.direction.normalize();
        // if (_hitpoint - self.top_center).length() < self.radius {
        //     return direction;
        // }
        // if (_hitpoint - self.top_center).length() > self.radius {
        //     return -1.0 * direction;
        // }
        // let t = (_hitpoint - self.bottom_center).dot_product(direction);
        // let point = self.bottom_center + t * direction;
        // (_hitpoint - point).normalize()
    }
}

impl Primitive for Plane {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}\n", self)
    }

    fn get_color(&self) -> Pixel {
        self.color
    }

    fn hits(&self, _ray: &mut Ray) -> Option<Point3D> {
        _ray.direction = _ray.direction.normalize();
        let _normal = self.normal;
        let dot_result = _ray.direction.dot_product(_normal);
        if dot_result.abs() > (10.0 as f64).powf(-6.0) {
            let diff = self.origin - _ray.origin;
            let k = diff.dot_product(_normal) / dot_result;
            if k > (10.0 as f64).powf(-6.0) {
                return Some(Point3D::create_point(
                    _ray.origin.x + _ray.direction.x * k,
                    _ray.origin.y + _ray.direction.y * k,
                    _ray.origin.z + _ray.direction.z * k));
            }
        }
        return None;
    }

    fn get_normal(&self, _hitpoint: Point3D) -> Vector3D {
        self.normal
    }
}

impl Primitive for Sphere {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}\n", self)
    }

    fn get_color(&self) -> Pixel {
        self.color
    }

    fn hits(&self, _ray: &mut Ray) -> Option<Point3D> {
        let _origin = Vector3D::create_vector(_ray.origin.x, _ray.origin.y, _ray.origin.z);
        let _center = Vector3D::create_vector(self.center.x, self.center.y, self.center.z);
        let _dist = _origin - _center;
        _ray.direction = _ray.direction.normalize();
        let _a = _ray.direction.dot_product(_ray.direction);
        let _b = 2.0 * (_ray.direction.dot_product(_dist));
        let _c = (_dist).dot_product(_dist) - self.radius.powf(2.0);
        let result = formula::quadratic_solve(_a, _b, _c);
        match result {
            None => None,
            Some(k) => {
                Some(Point3D::create_point(
                    _ray.origin.x + _ray.direction.x * k,
                    _ray.origin.y + _ray.direction.y * k,
                    _ray.origin.z + _ray.direction.z * k))
                },
        }
    }

    fn get_normal(&self, hitpoint:Point3D) -> Vector3D {
        (hitpoint - self.center).normalize()
    }
}
