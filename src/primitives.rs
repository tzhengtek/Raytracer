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

#[derive(Serialize, Deserialize, Copy, Clone, Default, Debug)]
pub struct Cylinder {
    pub origin: Point3D,
    pub direction: Vector3D,
    pub radius: f64,
    pub height: f64,
    pub color: Pixel,
    pub shininess: Option<f64>,
}

pub trait Primitive: Sync + Send {
    fn hits(&self, _ray: &mut Ray) -> Option<Point3D>;
    fn get_normal(&self, hitpoint: Point3D) -> Vector3D;
    fn get_color(&self) -> Pixel;
    fn get_shininess(&self) -> f64;
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result;
}

impl Pixel {
    pub fn create_pixel(r: u8, g: u8, b: u8) -> Pixel {
        Pixel { r, g, b }
    }
}

pub trait GeometryBuilder<T> {
    fn center(self, center: Point3D) -> Self;
    fn radius(self, radius: f64) -> Self;
    fn origin(self, origin: Point3D) -> Self;
    fn normal(self, normal: Vector3D) -> Self;
    fn color(self, color: Pixel) -> Self;
    fn shininess(self, shininess: f64) -> Self;
    fn build(self) -> T;
}

impl GeometryBuilder<Sphere> for Sphere {
    fn center(mut self, center: Point3D) -> Self {
        self.center = Some(center);
        self
    }

    fn radius(mut self, radius: f64) -> Self {
        self.radius = Some(radius);
        self
    }

    fn color(mut self, color: Pixel) -> Self {
        self.color = Some(color);
        self
    }

    fn shininess(mut self, shininess: f64) -> Self {
        self.shininess = Some(shininess);
        self
    }

    fn normal(self, _normal: Vector3D) -> Self {
        self
    }

    fn origin(self, _origin: Point3D) -> Self {
        self
    }

    fn build(self) -> Sphere {
        self
    }
}

impl GeometryBuilder<Plane> for Plane {
    fn origin(mut self, origin: Point3D) -> Self {
        self.origin = Some(origin);
        self
    }

    fn normal(mut self, normal: Vector3D) -> Self {
        self.normal = Some(normal);
        self
    }

    fn color(mut self, color: Pixel) -> Self {
        self.color = Some(color);
        self
    }

    fn shininess(mut self, shininess: f64) -> Self {
        self.shininess = Some(shininess);
        self
    }

    fn center(self, _center: Point3D) -> Self {
        self
    }

    fn radius(self, _radius: f64) -> Self {
        self
    }

    fn build(self) -> Plane {
        self
    }
}

impl Sphere {
    pub fn create_sphere(_origin: Point3D, _radius: f64, _color: Pixel, shininess: f64) -> Self {
        Self { center: Some(_origin), radius: Some(_radius), color: Some(_color), shininess: Some(shininess) }
    }
    pub fn new() -> Self {
        Self { center: None, radius: None, color: None, shininess: None }
    }
}

impl Plane {
    pub fn new() -> Self {
        Self { origin: None, normal: None, color: None, shininess: None }
    }
}

impl fmt::Debug for dyn Primitive {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.fmt(f)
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
    }

    fn get_shininess(&self) -> f64 {
        self.shininess.unwrap()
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
        let _origin = Vectorbuilder::new()
                                    .set_x(_ray.origin.x)
                                    .set_y(_ray.origin.y)
                                    .set_z(_ray.origin.z)
                                    .build();
        let _center =  Vectorbuilder::new()
                                    .set_x(self.center?.x)
                                    .set_y(self.center?.y)
                                    .set_z(self.center?.z)
                                    .build();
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
