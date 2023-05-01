use std::ops;
// pub mod Math;
// pub mod Math::Math::Point3D;
// use crate::Math::Point3D;
// use crate::Math::Math::Point3D;
// use crate::Math::Math::Vector3D;


pub mod Math {

    #[derive(Copy, Clone, Default)]
    pub struct Point3D {
        pub x: f64,
        pub y: f64,
        pub z: f64,
    }

    impl Point3D {
        pub fn new() -> Self {
            Default::default()
        }
        pub fn create_point(x: f64, y: f64, z: f64) -> Self {
            Self { x: x, y: y, z:z }
        }
    }

    #[derive(Copy, Clone, Default)]
    pub struct Vector3D {
        pub x: f64,
        pub y: f64,
        pub z: f64,
    }

    impl Vector3D {
        pub fn new() -> Self {
            Default::default()
        }
        pub fn create_vector(x: f64, y: f64, z: f64) -> Self {
            Self { x: x, y: y, z:z }
        }
        pub fn length(self) -> f64 {
            (self.x.powf(2.0) + self.y.powf(2.0) + self.z.powf(2.0)).sqrt()
        }
        pub fn dot(self, _rhs: Vector3D) -> f64 {
            self.x * _rhs.x + self.y * _rhs.y  + self.z * _rhs.z
        }

    }
}

// Operator with Vector3D as parameter

impl ops::Add<Math::Vector3D> for Math::Vector3D {
    type Output = Math::Vector3D;

    fn add(self, _rhs: Math::Vector3D) -> Math::Vector3D {
        Self {x: self.x + _rhs.x, y: self.y + _rhs.y, z: self.z + _rhs.z}
    }
}

impl ops::Sub<Math::Vector3D> for Math::Vector3D {
    type Output = Math::Vector3D;

    fn sub(self, _rhs: Math::Vector3D) -> Math::Vector3D {
        Self {x: self.x - _rhs.x, y: self.y - _rhs.y, z: self.z - _rhs.z}
    }
}

impl ops::Mul<Math::Vector3D> for Math::Vector3D {
    type Output = Math::Vector3D;

    fn mul(self, _rhs: Math::Vector3D) -> Math::Vector3D {
        Self {x: self.x * _rhs.x, y: self.y * _rhs.y, z: self.z * _rhs.z}
    }
}

impl ops::Div<Math::Vector3D> for Math::Vector3D {
    type Output = Math::Vector3D;

    fn div(self, _rhs: Math::Vector3D) -> Math::Vector3D {
        Self {x: self.x / _rhs.x, y: self.y / _rhs.y, z: self.z / _rhs.z}
    }
}

// Operator with double as parameter

impl ops::Mul<f64> for Math::Vector3D {
    type Output = Math::Vector3D;

    fn mul(self, _rhs: f64) -> Math::Vector3D {
        Self {x: self.x * _rhs, y: self.y * _rhs, z: self.z * _rhs}
    }
}

impl ops::Div<f64> for Math::Vector3D {
    type Output = Math::Vector3D;

    fn div(self, _rhs: f64) -> Math::Vector3D {
        Self {x: self.x / _rhs, y: self.y / _rhs, z: self.z / _rhs}
    }
}

// Operator ASSIGN with Vector3D as parameter

impl ops::AddAssign<Math::Vector3D> for Math::Vector3D {
    fn add_assign(&mut self, _rhs: Math::Vector3D) {
        *self = Self {
            x: self.x + _rhs.x,
            y: self.y + _rhs.y,
            z: self.z + _rhs.z,
        };
    }
}

impl ops::SubAssign<Math::Vector3D> for Math::Vector3D {
    fn sub_assign(&mut self, _rhs: Math::Vector3D) {
        *self = Self {
            x: self.x - _rhs.x,
            y: self.y - _rhs.y,
            z: self.z - _rhs.z,
        };
    }
}

impl ops::MulAssign<Math::Vector3D> for Math::Vector3D {
    fn mul_assign(&mut self, _rhs: Math::Vector3D) {
        *self = Self {
            x: self.x * _rhs.x,
            y: self.y * _rhs.y,
            z: self.z * _rhs.z,
        };
    }
}

impl ops::DivAssign<Math::Vector3D> for Math::Vector3D {
    fn div_assign(&mut self, _rhs: Math::Vector3D) {
        *self = Self {
            x: self.x / _rhs.x,
            y: self.y / _rhs.y,
            z: self.z / _rhs.z,
        };
    }
}

// Operator ASSIGN with double as parameter

impl ops::MulAssign<f64> for Math::Vector3D {
    fn mul_assign(&mut self, _rhs: f64) {
        *self = Self {
            x: self.x * _rhs,
            y: self.y * _rhs,
            z: self.z * _rhs,
        };
    }
}

impl ops::DivAssign<f64> for Math::Vector3D {
    fn div_assign(&mut self, _rhs: f64) {
        *self = Self {
            x: self.x / _rhs,
            y: self.y / _rhs,
            z: self.z / _rhs,
        };
    }
}

pub mod Raytracer {
    use crate::Math;

    #[derive(Copy, Clone, Default)]
    pub struct Ray {
        pub origin: Math::Point3D,
        pub direction: Math::Vector3D
    }

    impl Ray {
        pub fn new() -> Self {
            Default::default()
        }
        pub fn create_ray(origin: Math::Point3D, direction: Math::Vector3D) -> Self {
            Self { origin: origin, direction: direction }
        }
    }

    pub struct Sphere {
        pub center: Math::Point3D,
        pub radius: f64,
    }

    impl Sphere {
        pub fn create_sphere(center: Math::Point3D, radius: f64) -> Self {
            Self { center: center, radius: radius }
        }
        pub fn hits(self, _ray: Ray) -> bool {
            return true;
        }
    }

}

// // Operator with Vector3D as parameter to a Point3D

// impl ops::Add<Math::Point3D> for Math::Point3D {
//     type Output = Math::Point3D;

//     fn add(self, _rhs: Math::Vector3D) -> Math::Point3D {
//         Self {x: self.x + _rhs.x, y: self.y + _rhs.y, z: self.z + _rhs.z}
//     }
// }

// impl ops::Sub<Math::Point3D,> for Math::Point3D {
//     type Output = Math::Point3D;

//     fn sub(self, _rhs: Math::Vector3D) -> Math::Point3D {
//         Self {x: self.x - _rhs.x, y: self.y - _rhs.y, z: self.z - _rhs.z}
//     }
// }

// impl ops::Mul<Math::Point3D> for Math::Point3D {
//     type Output = Math::Point3D;

//     fn mul(self, _rhs: Math::Point3D) -> Math::Point3D {
//         Self {x: self.x * _rhs.x, y: self.y * _rhs.y, z: self.z * _rhs.z}
//     }
// }

// impl ops::Div<Math::Point3D> for Math::Point3D {
//     type Output = Math::Point3D;

//     fn div(self, _rhs: Math::Vector3D) -> Math::Point3D {
//         Self {x: self.x / _rhs.x, y: self.y / _rhs.y, z: self.z / _rhs.z}
//     }
// }

// // Operator ASSIGN with Point3D as parameter

// impl ops::AddAssign<Math::Point3D> for Math::Point3D {
//     fn add_assign(&mut self, _rhs: Math::Vector3D) {
//         *self = Self {
//             x: self.x + _rhs.x,
//             y: self.y + _rhs.y,
//             z: self.z + _rhs.z,
//         };
//     }
// }

// impl ops::SubAssign<Math::Point3D> for Math::Point3D {
//     fn sub_assign(&mut self, _rhs: Math::Vector3D) {
//         *self = Self {
//             x: self.x - _rhs.x,
//             y: self.y - _rhs.y,
//             z: self.z - _rhs.z,
//         };
//     }
// }

// impl ops::MulAssign<Math::Point3D> for Math::Point3D {
//     fn mul_assign(&mut self, _rhs: Math::Vector3D) {
//         *self = Self {
//             x: self.x * _rhs.x,
//             y: self.y * _rhs.y,
//             z: self.z * _rhs.z,
//         };
//     }
// }

// impl ops::DivAssign<Math::Point3D> for Math::Point3D {
//     fn div_assign(&mut self, _rhs: Math::Vector3D) {
//         *self = Self {
//             x: self.x / _rhs.x,
//             y: self.y / _rhs.y,
//             z: self.z / _rhs.z,
//         };
//     }
// }


fn main() {
    let point = Math::Point3D::new();
    let point2 = Math::Point3D::create_point(20.0, 43.0, 43.0);
    let mut _vector = Math::Vector3D::create_vector(20.0, 43.0, 43.0);
    let mut _vector2 = Math::Vector3D::create_vector(20.0, 43.0, 43.0);
    // println!(vector.length());
    println!("{}", _vector.x);
    println!("{}", _vector.y);
    println!("{}", _vector.z);
    _vector += _vector + _vector2;
    _vector -= (_vector + _vector2) - _vector;
    println!("{}", _vector.x);
    println!("{}", _vector.y);
    println!("{}", _vector.z);
    _vector *= 5.0;
    println!("{}", _vector.x);
    println!("{}", _vector.y);
    println!("{}", _vector.z);
    let _point3 = point2;
    println!("{}", point.x);
    println!("{}", point.y);
    println!("{}", point.z);
    println!("{}", point2.x);
    println!("Hello, world!");
}