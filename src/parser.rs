//
// EPITECH PROJECT, 2023
// parser.rust
// File description:
// parser
//

use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Serialize, Deserialize, Debug)]
pub struct Scene {
    pub camera: Camera,
    pub primitives: Primitive,
    pub lights: Ligths,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Ligths {
    pub ambient: f32,
    pub diffuse: f32,
    pub points: Vec<Point>,
    pub directional: bool,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Primitive {
    pub spheres: Vec<Sphere>,
    pub planes: Vec<Plane>,
}


#[derive(Serialize, Deserialize, Debug)]
pub struct Sphere {
    pub position: Point,
    pub r: f32,
    pub color: Color,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Plane {
    pub axis: String,
    pub position: f32,
    pub color: Color,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Camera {
    pub resolution: Resolution,
    pub position: Point,
    pub rotation: Point,
    pub fov: f32
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Resolution {
    pub width: f32,
    pub height: f32,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub fn configparser(input: String) -> Scene {
    let file = fs::read_to_string(input).expect("Couldn't read file");
    let scene: Scene = serde_json::from_str(&file.to_string()).unwrap();
    return scene;
}
