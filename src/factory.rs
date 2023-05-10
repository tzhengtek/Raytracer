//
// EPITECH PROJECT, 2023
// factory.rs
// File description:
// factory
//

use std::collections::HashMap;
use crate::primitives::{Plane, Primitive, Sphere};

type Create = fn(serde_json::value::Value) -> Result<Box<dyn Primitive>, String>;
pub struct Factory {
    pub create: HashMap<String, Create>
}

impl Factory {
    pub fn new() -> Self {
        let mut factory: Factory = Self { create: HashMap::new() };
        factory.create.insert("spheres".to_string(), Factory::create_sphere);
        factory.create.insert("planes".to_string(), Factory::create_plane);
        factory
    }

    pub fn create_primitives(&self, name: &String, value: serde_json::value::Value) -> Result<Box<dyn Primitive>, String> {
        match self.create.get(name) {
            Some(function) => function(value),
            None => Err(format!("Primitive doesn't exist {}", name)),
        }
    }

    fn create_sphere(value: serde_json::value::Value) -> Result<Box<dyn Primitive>, String> {
        match serde_json::from_value::<Sphere>(value) {
            Ok(object) => Ok(Box::new(object)),
            Err(error) => Err(error.to_string()),
        }
    }

    fn create_plane(value: serde_json::value::Value) -> Result<Box<dyn Primitive>, String> {
        match serde_json::from_value::<Plane>(value) {
            Ok(object) => Ok(Box::new(object)),
            Err(error) => Err(error.to_string()),
        }
    }
}
