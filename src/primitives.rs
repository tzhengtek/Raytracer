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
    pub center: Option<Point3D>,
    pub radius: Option<f64>,
    pub color: Option<Pixel>,
    pub shininess: Option<f64>,
}

#[derive(Serialize, Deserialize, Copy, Clone, Default, Debug)]
pub struct Plane {
    pub origin: Option<Point3D>,
    pub normal: Option<Vector3D>,
    pub color: Option<Pixel>,
    pub shininess: Option<f64>,
}

#[derive(Copy, Clone, Default, Debug)]
pub struct SpherBuilder {
    sphere: Sphere,
}

pub trait Primitive: Sync + Send {
    fn hits(&self, _ray: &mut Ray) -> Option<Point3D>;
    fn get_normal(&self, hitpoint: Point3D) -> Vector3D;
    fn get_color(&self) -> Pixel;
    fn get_shininess(&self) -> f64;
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result;
}

impl Sphere {
    pub fn create_sphere(_origin: Point3D, _radius: f64, _color: Pixel, shininess: f64) -> Self {
        Self { center: Some(_origin), radius: Some(_radius), color: Some(_color), shininess: Some(shininess) }
    }
}

impl fmt::Debug for dyn Primitive {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.fmt(f)
    }
}

impl Primitive for Plane {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}\n", self)
    }

    fn get_color(&self) -> Pixel {
        self.color.unwrap()
    }

    fn hits(&self, _ray: &mut Ray) -> Option<Point3D> {
        _ray.direction = _ray.direction.normalize();
        let _normal = self.normal;
        let dot_result = _ray.direction.dot_product(_normal.unwrap());
        if dot_result.abs() > (10.0 as f64).powf(-6.0) {
            let diff = self.origin.unwrap() - _ray.origin;
            let k = diff.dot_product(_normal.unwrap()) / dot_result;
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
        self.normal.unwrap()
    }

    fn get_shininess(&self) -> f64 {
        self.shininess.unwrap()
    }
}

impl Primitive for Sphere {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}\n", self)
    }

    fn get_color(&self) -> Pixel {
        self.color.unwrap()
    }

    fn hits(&self, _ray: &mut Ray) -> Option<Point3D> {
        let _origin = Vector3D::create_vector(_ray.origin.x, _ray.origin.y, _ray.origin.z);
        let _center = Vector3D::create_vector(self.center?.x, self.center?.y, self.center?.z);
        let _dist = _origin - _center;
        _ray.direction = _ray.direction.normalize();
        let _a = _ray.direction.dot_product(_ray.direction);
        let _b = 2.0 * (_ray.direction.dot_product(_dist));
        let _c = (_dist).dot_product(_dist) - self.radius?.powf(2.0);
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
        (hitpoint - self.center.unwrap()).normalize()
    }

    fn get_shininess(&self) -> f64 {
        self.shininess.unwrap()
    }
}
