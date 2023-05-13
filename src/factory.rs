//
// EPITECH PROJECT, 2023
// factory.rs
// File description:
// factory
//

use std::collections::HashMap;
use crate::{primitives::{Plane, Primitive, Sphere, Cylinder, Cone}, lights::{Lights, Point, Directionnal}};

type CreatePrimitive = fn(serde_json::value::Value) -> Result<Box<dyn Primitive + Sync + Send>, String>;
type CreateLight = fn(serde_json::value::Value) -> Result<Box<dyn Lights + Sync + Send>, String>;
pub struct Factory {
    pub primitives_factory: HashMap<String, CreatePrimitive>,
    pub lights_factory: HashMap<String, CreateLight>
}

impl Factory {
    pub fn new() -> Self {
        let mut factory: Factory = Self { primitives_factory: HashMap::new(), lights_factory: HashMap::new() };
        factory.primitives_factory.insert("spheres".to_string(), Factory::create_sphere);
        factory.primitives_factory.insert("planes".to_string(), Factory::create_plane);
        factory.primitives_factory.insert("cylinders".to_string(), Factory::create_cylinder);
        factory.primitives_factory.insert("cones".to_string(), Factory::create_cone);
        factory.lights_factory.insert("points".to_string(), Factory::create_point_lights);
        factory.lights_factory.insert("directionals".to_string(), Factory::create_directionnal_lights);
        factory
    }

    pub fn create_primitives(&self, name: &String, value: serde_json::value::Value) -> Result<Box<dyn Primitive + Sync + Send>, String> {
        match self.primitives_factory.get(name) {
            Some(function) => function(value),
            None => Err(format!("Primitive doesn't exist {}", name)),
        }
    }

    pub fn create_lights(&self, name: &String, value: serde_json::value::Value) -> Result<Box<dyn Lights + Sync + Send>, String> {
        match self.lights_factory.get(name) {
            Some(function) => function(value),
            None => Err(format!("Lights doesn't exist {}", name)),
        }
    }

    fn create_sphere(value: serde_json::value::Value) -> Result<Box<dyn Primitive + Sync + Send>, String> {
        match serde_json::from_value::<Sphere>(value) {
            Ok(object) => Ok(Box::new(object)),
            Err(error) => Err(error.to_string()),
        }
    }

    fn create_plane(value: serde_json::value::Value) -> Result<Box<dyn Primitive + Sync + Send>, String> {
        match serde_json::from_value::<Plane>(value) {
            Ok(object) => Ok(Box::new(object)),
            Err(error) => Err(error.to_string()),
        }
    }

    fn create_cylinder(value: serde_json::value::Value) -> Result<Box<dyn Primitive + Sync + Send>, String> {
        match serde_json::from_value::<Cylinder>(value) {
            Ok(object) => Ok(Box::new(object)),
            Err(error) => Err(error.to_string()),
        }
    }

    fn create_cone(value: serde_json::value::Value) -> Result<Box<dyn Primitive + Sync + Send>, String> {
        match serde_json::from_value::<Cone>(value) {
            Ok(object) => Ok(Box::new(object)),
            Err(error) => Err(error.to_string()),
        }
    }

    fn create_point_lights(value: serde_json::value::Value) -> Result<Box<dyn Lights + Sync + Send>, String> {
        match serde_json::from_value::<Point>(value) {
            Ok(object) => Ok(Box::new(object)),
            Err(error) => Err(error.to_string()),
        }
    }

    fn create_directionnal_lights(value: serde_json::value::Value) -> Result<Box<dyn Lights + Sync + Send>, String> {
        match serde_json::from_value::<Directionnal>(value) {
            Ok(object) => Ok(Box::new(object)),
            Err(error) => Err(error.to_string()),
        }
    }
}
