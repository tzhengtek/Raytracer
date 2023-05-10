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
    fn to_remove(self);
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
pub struct Point {
    pub origin: Point3D,
    pub color: Pixel,
    pub ambient: f64
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Directionnal {
    pub direction: Vector3D,
    pub color: Pixel,
}

impl Lights for Directionnal {
    fn to_remove(self) {}

    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}\n", self)
    }

}

impl Lights for Point {
    fn to_remove(self) {}

    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}\n", self)
    }

}