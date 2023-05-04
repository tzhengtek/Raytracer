//
// EPITECH PROJECT, 2023
// parser.rust
// File description:
// parser
//

use serde::{Deserialize, Serialize};
use std::fs;
// use std::io::Read;
// use std::path::Path;

#[derive(Serialize, Deserialize, Debug)]
pub struct Scene {
    camera: Camera,
    primitives: Primitive,
    lights: Ligths,
}

#[derive(Serialize, Deserialize, Debug)]
struct Ligths {
    ambient: f32,
    diffuse: f32,
    points: Vec<Point>,
    directional: bool,
}

#[derive(Serialize, Deserialize, Debug)]
struct Primitive {
    spheres: Vec<Sphere>,
    planes: Vec<Plane>,
}


#[derive(Serialize, Deserialize, Debug)]
struct Sphere {
    position: Point,
    r: f32,
    color: Color,
}

#[derive(Serialize, Deserialize, Debug)]
struct Plane {
    axis: String,
    position: f32,
    color: Color,
}

#[derive(Serialize, Deserialize, Debug)]
struct Color {
    r: u8,
    g: u8,
    b: u8,
}

#[derive(Serialize, Deserialize, Debug)]
struct Camera {
    resolution: Resolution,
    position: Point,
    rotation: Point,
    fov: f32
}

#[derive(Serialize, Deserialize, Debug)]
struct Resolution {
    width: f32,
    height: f32,
}

#[derive(Serialize, Deserialize, Debug)]
struct Point {
    x: f32,
    y: f32,
    z: f32,
}

pub fn configparser(input: String) -> Scene {
    let file = fs::read_to_string(input).expect("Couldn't read file");
    let scene: Scene = serde_json::from_str(&file.to_string()).unwrap();
    println!("{:?}", scene);
    return scene;
}
