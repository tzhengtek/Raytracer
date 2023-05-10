//
// EPITECH PROJECT, 2023
// parser.rust
// File description:
// parser
//

use serde::Deserializer;
use serde::{Deserialize, Serialize};
use crate::math::{Point3D, Vector3D};
use std::collections::HashMap;
use std::fs;
use crate::raytracer::*;

pub trait Primitive {
    // fn new(_origin: Point3D, _direction:) -> Self;
    fn hits(self, _ray: &mut Ray) -> Option<Point3D>;
    fn get_normal(self, hitpoint: Point3D) -> Vector3D;
}

fn parse_primitive<'de, D>(deserializer: D) -> Result<Vec<Box<dyn Primitive>>, D::Error>
where
    D: Deserializer<'de>
{
    let s: HashMap<String, Vec<serde_json::value::Value>> = Deserialize::deserialize(deserializer)?;
    println!("{:?}", s["spheres"][0]);
    
    let sphere: Sphere = serde_json::from_value(s["spheres"][0].clone()).unwrap();
    println!("{:?}", sphere);
    // todo!();
    todo!("{:?}", s);
}

#[derive(Deserialize)]
pub struct Scene {
    pub camera: ConfCamera,
    #[serde(deserialize_with = "parse_primitive")]
    pub primitives: Vec<Box<dyn Primitive>>,
    pub lights: Ligths,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct Ligths {
    pub ambient: f64,
    pub diffuse: f64,
    pub points: Point3D,
    pub directional: bool,
}

// #[derive(Serialize, Deserialize, Debug)]
// pub struct Primitive {
//     pub spheres: Vec<ConfSphere>,
//     pub planes: Vec<ConfPlane>,
// }

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct ConfSphere {
    pub position: Point3D,
    pub r: f64,
    pub color: Color,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ConfPlane {
    pub origin: Point3D,
    pub normal: Vector3D,
    pub color: Color,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct ConfCamera {
    pub resolution: Resolution,
    pub position: Point3D,
    pub rotation: Point3D,
    pub fov: f32
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct Resolution {
    pub width: i32,
    pub height: i32,
}


//

// use crate::math;
// use crate::formula;

// #[derive(Copy, Clone, Default)]
// pub struct Ray {
//     pub origin: math::Point3D,
//     pub direction: math::Vector3D
// }

// #[derive(Copy, Clone, Default)]
// pub struct Sphere {
//     pub center: math::Point3D,
//     pub radius: f64,
// }

// #[derive(Copy, Clone, Default)]
// pub struct Plane {
//     pub origin: math::Point3D,
//     pub normal: math::Vector3D,
//     pub color: Pixel,
// }

// pub struct AmbiantLight {
//     pub position:math::Point3D,
//     pub intensity: f64,
// }

// #[derive(Copy, Clone, Default)]
// pub struct Pixel {
//     pub r: u8,
//     pub g: u8,
//     pub b: u8
// }

// impl Plane {
//     pub fn create_plane(_origin: math::Point3D, _normal: math::Vector3D, _color: Pixel) -> Self {
//         Self {origin: _origin, normal: _normal, color: _color}
//     }

//     pub fn hits(&self, mut _ray: Ray) -> Option<math::Point3D> {
//         _ray.direction = _ray.direction.normalize();
//         let _normal = self.normal.normalize();
//         let dot_result = _ray.direction.dot_product(_normal);
//         if dot_result.abs() > 0.0 {
//             let diff = self.origin - _ray.origin;
//             let k = diff.dot_product(_normal) / dot_result;
//             if k > 0.0 {
//                 return Some(math::Point3D::create_point(
//                     _ray.origin.x + _ray.direction.x * k,
//                     _ray.origin.y + _ray.direction.y * k,
//                     _ray.origin.z + _ray.direction.z * k));
//             }
//         }
//         return None;
//     }

//     pub fn get_normal(self, _hitpoint: math::Point3D) -> math::Vector3D {
//         self.normal
//     }
// }

// impl Sphere {
//     pub fn create_sphere(center: math::Point3D, radius: f64) -> Self {
//         Self { center: center, radius: radius }
//     }

//     pub fn hits(self, mut _ray: Ray) -> Option<math::Point3D> {
//         let _origin = math::Vector3D::create_vector(_ray.origin.x, _ray.origin.y, _ray.origin.z);
//         let _center = math::Vector3D::create_vector(self.center.x, self.center.y, self.center.z);
//         let _dist = _origin - _center;
//         _ray.direction = _ray.direction.normalize();
//         let _a = _ray.direction.dot_product(_ray.direction);
//         let _b = 2.0 * (_ray.direction.dot_product(_dist));
//         let _c = (_dist).dot_product(_dist) - self.radius.powf(2.0);
//         let result = formula::quadratic_solve(_a, _b, _c);
//         match result {
//             None => None,
//             Some(k) => {
//                 Some(math::Point3D::create_point(
//                     _ray.origin.x + _ray.direction.x * k,
//                     _ray.origin.y + _ray.direction.y * k,
//                     _ray.origin.z + _ray.direction.z * k))
//                 },
//         }
//     }

//     pub fn get_normal(self, hitpoint:math::Point3D) -> math::Vector3D {
//         (hitpoint - self.center).normalize()
//     }
// }

pub fn configparser(input: String) -> Scene {
    let file = fs::read_to_string(input).expect("Couldn't read file");
    let scene: Scene = serde_json::from_str(&file.to_string()).unwrap();
    return scene;
}
