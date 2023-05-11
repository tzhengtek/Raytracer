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
use crate::lights::LightAttribute;
use crate::lights::Lights;
use crate::math::Point3D;
use crate::primitives::Pixel;
use crate::primitives::Primitive;
use std::collections::HashMap;
use std::fs;

fn parse_primitives<'de, D>(deserializer: D) -> Result<Vec<Box<dyn Primitive + Sync + Send>>, D::Error>
where
    D: Deserializer<'de>
{
    let primitives: HashMap<String, Vec<serde_json::value::Value>> = Deserialize::deserialize(deserializer)?;
    let factory = Factory::new();
    let mut result: Vec<Box<dyn Primitive + Send + Sync>> = Vec::new();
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

fn parse_lights<'de, D>(deserializer: D) -> Result<Vec<Box<dyn Lights + Sync + Send>>, D::Error>
where
    D: Deserializer<'de>
{
    let primitives: HashMap<String, Vec<serde_json::value::Value>> = Deserialize::deserialize(deserializer)?;
    let factory = Factory::new();
    let mut result: Vec<Box<dyn Lights + Sync + Send>> = Vec::new();
    for (name, value) in &primitives {
        for object in value {
            match factory.create_lights(name, object.clone()) {
                Ok(value) => result.push(value),
                Err(message) => return Err(de::Error::custom(message)),
            };
        }
    };
    Ok(result)
}


#[derive(Deserialize)]
pub struct Scene {
    pub camera: ConfCamera,
    #[serde(deserialize_with = "parse_primitives")]
    pub primitives: Vec<Box<dyn Primitive + Sync + Send>>,
    #[serde(deserialize_with = "parse_lights")]
    pub lights: Vec<Box<dyn Lights + Sync + Send>>,
    pub ambient: LightAttribute,
    pub threads: u16,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct Dir {
    pub a: f64,
    pub b: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct ConfCamera {
    pub resolution: Resolution,
    pub position: Point3D,
    pub rotation: crate::math::Vector3D,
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
