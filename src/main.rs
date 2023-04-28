pub mod Math {
    #[derive(Copy, Clone, Default)]
    pub struct Point3D {
        pub x: f64,
        pub y: f64,
        pub z: f64,
    }

    impl Point3D {
        pub fn new() -> Self {
            Self {x: 0.0, y: 0.0, z: 0.0}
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
            Self {x: 0.0, y: 0.0, z: 0.0}
        }
        pub fn create_vector(x: f64, y: f64, z: f64) -> Self {
            Self { x: x, y: y, z:z }
        }
        // pub fn length() -> f64 {
        //     positive.sqrt(x.powf(2.0) + y.powf(2.0) + z.powf(2.0))
        // }
    }
}

fn main() {
    let point = Math::Point3D::new();
    let point2 = Math::Point3D::create_point(20.0, 43.0, 43.0);
    let _point3 = point2;
    println!("{}", point.x);
    println!("{}", point2.x);
    println!("Hello, world!");
}