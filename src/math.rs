//
// EPITECH PROJECT, 2023
// raytracer.rust
// File description:
// Vector3D
//

use serde::{Deserialize, Serialize};
use std::{ops, f64::consts::PI};

use crate::primitives::Pixel;

#[derive(Serialize, Deserialize, Debug, Copy, Clone, Default)]
pub struct Point3D {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Point3D {
    pub fn create_point(x: f64, y: f64, z: f64) -> Self {
        Self { x: x, y: y, z:z }
    }
    pub fn distance(self, _rhs: Point3D) -> f64 {
        ((self.x - _rhs.x).powf(2.0) + (self.y - _rhs.y).powf(2.0) + (self.z - _rhs.z).powf(2.0)).sqrt()
    }
}

#[derive(Serialize, Deserialize, Copy, Clone, Default, Debug)]
pub struct Vector3D {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Serialize, Deserialize, Copy, Clone, Default, Debug)]
pub struct Vectorbuilder {
    vector: Vector3D,
}

impl Vectorbuilder {
    pub fn new() -> Self {
        Self { vector: Vector3D::create_vector(0.0, 0.0, 0.0) }
    }

    pub fn set_x(&mut self, x: f64) -> Self {
        self.vector.x = x;
        *self
    }

    pub fn set_y(&mut self, y: f64) -> Self {
        self.vector.y = y;
        *self
    }

    pub fn set_z(&mut self, z: f64) -> Self {
        self.vector.z = z;
        *self
    }

    pub fn build(&self) -> Vector3D {
        self.vector
    }
}

impl Vector3D {
    pub fn create_vector(x: f64, y: f64, z: f64) -> Self {
        Self { x: x, y: y, z:z }
    }
    pub fn length(self) -> f64 {
        (self.x.powf(2.0) + self.y.powf(2.0) + self.z.powf(2.0)).sqrt()
    }
    pub fn normalize(self) -> Vector3D {
        Self {x: self.x / self.length(), y: self.y / self.length(), z: self.z / self.length()}
    }
    pub fn dot_product(self, _rhs: Vector3D) -> f64 {
        self.x * _rhs.x + self.y * _rhs.y  + self.z * _rhs.z
    }
    pub fn cross_product(self, _rhs: Vector3D) -> Vector3D {
        Self    {   x: self.y * _rhs.z - self.z * _rhs.y,
                        y: self.z * _rhs.x - self.x * _rhs.z,
                        z: self.x * _rhs.y - self.y * _rhs.x,
                    }
    }
    pub fn get_incidence_angle(self, _rhs: Vector3D) -> f64 {
        let dot_result = self.dot_product(_rhs);
        let norm_result = self.length() * _rhs.length();
        return ((dot_result / norm_result).acos()) * 180.0/PI;
    }
    pub fn reflect(self, _rhs: Vector3D) -> Vector3D {
        let normal = _rhs.normalize();
        2.0 * (self.dot_product(normal)) * normal - self
    }
}

impl ops::Add<Vector3D> for Vector3D {
    type Output = Vector3D;

    fn add(self, _rhs: Vector3D) -> Vector3D {
        Self {x: self.x + _rhs.x, y: self.y + _rhs.y, z: self.z + _rhs.z}
    }
}

impl ops::Sub<Vector3D> for Vector3D {
    type Output = Vector3D;

    fn sub(self, _rhs: Vector3D) -> Vector3D {
        Self {x: self.x - _rhs.x, y: self.y - _rhs.y, z: self.z - _rhs.z}
    }
}

impl ops::Mul<f64> for Vector3D {
    type Output = Vector3D;

    fn mul(self, _rhs: f64) -> Vector3D {
        Self {x: self.x * _rhs, y: self.y * _rhs, z: self.z * _rhs}
    }
}

impl ops::Div<f64> for Vector3D {
    type Output = Vector3D;

    fn div(self, _rhs: f64) -> Vector3D {
        Self {x: self.x / _rhs, y: self.y / _rhs, z: self.z / _rhs}
    }
}

impl ops::Mul<Vector3D> for f64 {
    type Output = Vector3D;

    fn mul(self, _rhs: Vector3D) -> Vector3D {
        Vector3D {x: self * _rhs.x, y: self * _rhs.y, z: self * _rhs.z}
    }
}

impl ops::Div<Vector3D> for f64 {
    type Output = Vector3D;

    fn div(self, _rhs: Vector3D) -> Vector3D {
        Vector3D {x: self / _rhs.x, y: self / _rhs.y, z: self / _rhs.z}
    }
}

impl ops::AddAssign<Vector3D> for Vector3D {
    fn add_assign(&mut self, _rhs: Vector3D) {
        *self = Self {
            x: self.x + _rhs.x,
            y: self.y + _rhs.y,
            z: self.z + _rhs.z,
        };
    }
}

impl ops::SubAssign<Vector3D> for Vector3D {
    fn sub_assign(&mut self, _rhs: Vector3D) {
        *self = Self {
            x: self.x - _rhs.x,
            y: self.y - _rhs.y,
            z: self.z - _rhs.z,
        };
    }
}

impl ops::MulAssign<f64> for Vector3D {
    fn mul_assign(&mut self, _rhs: f64) {
        *self = Self {
            x: self.x * _rhs,
            y: self.y * _rhs,
            z: self.z * _rhs,
        };
    }
}

impl ops::DivAssign<f64> for Vector3D {
    fn div_assign(&mut self, _rhs: f64) {
        *self = Self {
            x: self.x / _rhs,
            y: self.y / _rhs,
            z: self.z / _rhs,
        };
    }
}

impl ops::Sub<Point3D> for Point3D {
    type Output = Vector3D;
    fn sub(self, _rhs: Point3D) -> Vector3D {
        Vector3D    {   x: (self.x - _rhs.x),
                        y: (self.y - _rhs.y),
                        z: (self.z - _rhs.z)
                    }
    }
}

impl ops::Add<Vector3D> for Point3D {
    type Output = Point3D;

    fn add(self, _rhs: Vector3D) -> Point3D {
        Self {x: self.x + _rhs.x, y: self.y + _rhs.y, z: self.z + _rhs.z}
    }
}

impl ops::Sub<Vector3D> for Point3D {
    type Output = Point3D;

    fn sub(self, _rhs: Vector3D) -> Point3D {
        Self {x: self.x - _rhs.x, y: self.y - _rhs.y, z: self.z - _rhs.z}
    }
}

impl ops::Add<Point3D> for Vector3D {
    type Output = Point3D;

    fn add(self, _rhs: Point3D) -> Point3D {
        Point3D {x: self.x + _rhs.x, y: self.y + _rhs.y, z: self.z + _rhs.z}
    }
}

impl ops::Sub<Point3D> for Vector3D {
    type Output = Point3D;

    fn sub(self, _rhs: Point3D) -> Point3D {
        Point3D {x: self.x - _rhs.x, y: self.y - _rhs.y, z: self.z - _rhs.z}
    }
}

impl ops::MulAssign<f64> for Pixel {
    fn mul_assign(&mut self, _rhs: f64) {
        *self = Self {
            r: (self.r as f64 * _rhs) as u8,
            g: (self.g as f64 * _rhs) as u8,
            b: (self.b as f64 * _rhs) as u8,
        };
    }
}

impl ops::Mul<Pixel> for f64 {
    type Output = Pixel;
    fn mul(self, _rhs: Pixel) -> Pixel {
        Pixel {
            r: (_rhs.r as f64 * self) as u8,
            g: (_rhs.g as f64 * self) as u8,
            b: (_rhs.b as f64 * self) as u8,
        }
    }
}

impl ops::Div<f64> for Pixel {
    type Output = Pixel;
    fn div(self, _rhs: f64) -> Pixel {
        Pixel {
            r: (self.r as f64 / _rhs) as u8,
            g: (self.g as f64 / _rhs) as u8,
            b: (self.b as f64 / _rhs) as u8,
        }
    }
}

impl ops::Add<Pixel> for Pixel {
    type Output = Pixel;
    fn add(self, _rhs: Pixel) -> Pixel {
        Pixel {
            r: (self.r as u16 + _rhs.r as u16).clamp(0, 255) as u8,
            g: (self.g as u16 + _rhs.g as u16).clamp(0, 255) as u8,
            b: (self.b as u16 + _rhs.b as u16).clamp(0, 255) as u8
        }
    }
}
