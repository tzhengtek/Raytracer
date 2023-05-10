//
// EPITECH PROJECT, 2023
// raytracer.rs
// File description:
// raytracer
//

use serde::Deserialize;
use serde::Serialize;
use crate::math;
use crate::formula;

#[derive(Copy, Clone, Default)]
pub struct Ray {
    pub origin: math::Point3D,
    pub direction: math::Vector3D
}

pub struct AmbiantLight {
    pub position:math::Point3D,
    pub intensity: f64,
}

impl Ray {
    pub fn create_ray(_origin: math::Point3D, _direction: math::Vector3D) -> Self {
        Self { origin: _origin, direction: _direction }
    }
}

impl AmbiantLight {
    pub fn create_ambiant_light(origin: math::Point3D, intensity: f64) -> Self {
        Self { position: origin, intensity: intensity }
    }
}
