//
// EPITECH PROJECT, 2023
// parser.rust
// File description:
// parser
//

use serde::{Deserialize, Serialize};
use crate::math::Point3D;
use std::fs;

#[derive(Serialize, Deserialize, Debug)]
pub struct Scene {
    pub camera: ConfCamera,
    pub primitives: Primitive,

    pub threads: u16

    pub lights: Vec<Ligths>,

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

#[derive(Serialize, Deserialize, Debug)]
pub struct Primitive {
    pub spheres: Vec<ConfSphere>,
    pub planes: Vec<ConfPlane>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct ConfSphere {
    pub position: Point3D,
    pub r: f64,
    pub color: Color,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConfPlane {
    pub axis: String,
    pub position: f32,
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

pub fn configparser(input: String) -> Scene {
    let file = fs::read_to_string(input).expect("Couldn't read file");
    let scene: Scene = serde_json::from_str(&file.to_string()).unwrap();
    return scene;
}
