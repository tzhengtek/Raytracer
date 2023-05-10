//
// EPITECH PROJECT, 2023
// parser.rust
// File description:
// parser
//

use serde::Deserializer;
use serde::de;
use serde::{Deserialize, Serialize};
use crate::factory::Factory;
use crate::math::{Point3D, Vector3D};
use crate::primitives::Primitive;
use std::collections::HashMap;
use std::fs;

fn parse_primitive<'de, D>(deserializer: D) -> Result<Vec<Box<dyn Primitive>>, D::Error>
where
    D: Deserializer<'de>
{
    let primitives: HashMap<String, Vec<serde_json::value::Value>> = Deserialize::deserialize(deserializer)?;
    let factory = Factory::new();
    let mut result: Vec<Box<dyn Primitive>> = Vec::new();
    for (name, value) in &primitives {
        for object in value {
            match factory.create_primitives(name, object.clone()) {
                Ok(value) => result.push(value),
                Err(message) => return Err(de::Error::custom(message)),
            };
        }
    };
    Ok(result)
}

#[derive(Deserialize, Debug)]
pub struct Scene {
    pub camera: ConfCamera,
    #[serde(deserialize_with = "parse_primitive")]
    pub primitives: Vec<Box<dyn Primitive>>,
    pub lights: Ligths,
    pub threads: u16,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Ligths {
    pub types: i32,
    pub diffuse: f64,
    pub ambient: f64,
    pub point: Point3D,
    pub color: Color,
    pub directional: Dir
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct Dir {
    pub a: f64,
    pub b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct ConfSphere {
    pub position: Point3D,
    pub r: f64,
    pub color: Color,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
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
    pub rotation: Vector3D,
    pub fov: f32
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct Resolution {
    pub width: i32,
    pub height: i32,
}

pub fn configparser(input: &String) -> Result<Scene, String> {
    let file = fs::read_to_string(input).expect("Couldn't read file");
    match serde_json::from_str(&file.to_string()) {
        Ok(scene) => Ok(scene),
        Err(message) => Err(message.to_string()),
    }
}
