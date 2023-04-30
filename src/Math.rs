// //
// // EPITECH PROJECT, 2023
// // raytracer.rust
// // File description:
// // Vector3D
// //

// use std::ops;

// pub mod Math {

//     #[derive(Copy, Clone, Default)]
//     pub struct Point3D {
//         pub x: f64,
//         pub y: f64,
//         pub z: f64,
//     }

//     impl Point3D {
//         pub fn new() -> Self {
//             Self {x: 0.0, y: 0.0, z: 0.0}
//         }
//         pub fn create_point(x: f64, y: f64, z: f64) -> Self {
//             Self { x: x, y: y, z:z }
//         }
//     }

//     #[derive(Copy, Clone, Default)]
//     pub struct Vector3D {
//         pub x: f64,
//         pub y: f64,
//         pub z: f64,
//     }

//     impl Vector3D {
//         pub fn new() -> Self {
//             Self {x: 0.0, y: 0.0, z: 0.0}
//         }
//         pub fn create_vector(x: f64, y: f64, z: f64) -> Self {
//             Self { x: x, y: y, z:z }
//         }
//         pub fn length(self) -> f64 {
//             (self.x.powf(2.0) + self.y.powf(2.0) + self.z.powf(2.0)).sqrt()
//         }
//         pub fn dot(self, _rhs: Vector3D) -> f64 {
//             self.x * _rhs.x + self.y * _rhs.y  + self.z * _rhs.z
//         }

//     }
// }

// impl ops::Add<Math::Vector3D> for Math::Vector3D {
//     type Output = Math::Vector3D;

//     fn add(self, _rhs: Math::Vector3D) -> Math::Vector3D {
//         Self {x: self.x + _rhs.x, y: self.y + _rhs.y, z: self.z + _rhs.z}
//     }
// }

// impl ops::Sub<Math::Vector3D> for Math::Vector3D {
//     type Output = Math::Vector3D;

//     fn sub(self, _rhs: Math::Vector3D) -> Math::Vector3D {
//         Self {x: self.x - _rhs.x, y: self.y - _rhs.y, z: self.z - _rhs.z}
//     }
// }

// impl ops::Mul<Math::Vector3D> for Math::Vector3D {
//     type Output = Math::Vector3D;

//     fn mul(self, _rhs: Math::Vector3D) -> Math::Vector3D {
//         Self {x: self.x * _rhs.x, y: self.y * _rhs.y, z: self.z * _rhs.z}
//     }
// }

// impl ops::Div<Math::Vector3D> for Math::Vector3D {
//     type Output = Math::Vector3D;

//     fn div(self, _rhs: Math::Vector3D) -> Math::Vector3D {
//         Self {x: self.x / _rhs.x, y: self.y / _rhs.y, z: self.z / _rhs.z}
//     }
// }

// impl ops::Mul<f64> for Math::Vector3D {
//     type Output = Math::Vector3D;

//     fn mul(self, _rhs: f64) -> Math::Vector3D {
//         Self {x: self.x * _rhs, y: self.y * _rhs, z: self.z * _rhs}
//     }
// }

// impl ops::Div<f64> for Math::Vector3D {
//     type Output = Math::Vector3D;

//     fn div(self, _rhs: f64) -> Math::Vector3D {
//         Self {x: self.x / _rhs, y: self.y / _rhs, z: self.z / _rhs}
//     }
// }

// impl ops::AddAssign<Math::Vector3D> for Math::Vector3D {
//     fn add_assign(&mut self, _rhs: Math::Vector3D) {
//         *self = Self {
//             x: self.x + _rhs.x,
//             y: self.y + _rhs.y,
//             z: self.z + _rhs.z,
//         };
//     }
// }

// impl ops::SubAssign<Math::Vector3D> for Math::Vector3D {
//     fn sub_assign(&mut self, _rhs: Math::Vector3D) {
//         *self = Self {
//             x: self.x - _rhs.x,
//             y: self.y - _rhs.y,
//             z: self.z - _rhs.z,
//         };
//     }
// }

// impl ops::MulAssign<Math::Vector3D> for Math::Vector3D {
//     fn mul_assign(&mut self, _rhs: Math::Vector3D) {
//         *self = Self {
//             x: self.x * _rhs.x,
//             y: self.y * _rhs.y,
//             z: self.z * _rhs.z,
//         };
//     }
// }

// impl ops::DivAssign<Math::Vector3D> for Math::Vector3D {
//     fn div_assign(&mut self, _rhs: Math::Vector3D) {
//         *self = Self {
//             x: self.x / _rhs.x,
//             y: self.y / _rhs.y,
//             z: self.z / _rhs.z,
//         };
//     }
// }

// impl ops::MulAssign<f64> for Math::Vector3D {
//     fn mul_assign(&mut self, _rhs: f64) {
//         *self = Self {
//             x: self.x * _rhs,
//             y: self.y * _rhs,
//             z: self.z * _rhs,
//         };
//     }
// }

// impl ops::DivAssign<f64> for Math::Vector3D {
//     fn div_assign(&mut self, _rhs: f64) {
//         *self = Self {
//             x: self.x / _rhs,
//             y: self.y / _rhs,
//             z: self.z / _rhs,
//         };
//     }
// }