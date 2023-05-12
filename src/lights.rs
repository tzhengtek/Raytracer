//
// EPITECH PROJECT, 2023
// lights.rs
// File description:
// lights
//

use std::fmt;
use serde::{Serialize, Deserialize};
use crate::primitives::Pixel;
use crate::math::{Point3D, Vector3D};

pub trait Lights {
    fn get_light_origin(&self) -> Option<Point3D>;
    fn get_light_direction(&self) -> Option<Vector3D>;
    fn get_light_diffuse(&self) -> LightAttribute;
    fn get_light_specular(&self) -> LightAttribute;
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result;
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Ambiant {

}

impl fmt::Debug for dyn Lights {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.fmt(f)
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct LightAttribute {
    pub color: Pixel,
    pub intensity: f64
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Point {
    pub origin: Point3D,
    pub diffuse: LightAttribute,
    pub specular: LightAttribute,
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Directionnal {
    pub direction: Vector3D,
    pub diffuse: LightAttribute,
    pub specular: LightAttribute,
}

impl Lights for Directionnal {
    fn get_light_origin(&self) -> Option<Point3D> {
        None
    }

    fn get_light_direction(&self) -> Option<Vector3D> {
        Some(self.direction)
    }

    fn get_light_diffuse(&self) -> LightAttribute {
        self.diffuse
    }

    fn get_light_specular(&self) -> LightAttribute {
        self.specular
    }

    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}\n", self)
    }
}

impl Lights for Point {
    fn get_light_origin(&self) -> Option<Point3D> {
        Some(self.origin)
    }

    fn get_light_direction(&self) -> Option<Vector3D> {
        None
    }

    fn get_light_diffuse(&self) -> LightAttribute {
        self.diffuse
    }

    fn get_light_specular(&self) -> LightAttribute {
        self.specular
    }

    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}\n", self)
    }

}