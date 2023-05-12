//
// EPITECH PROJECT, 2023
// Formula.rs
// File description:
// Formula
//

pub fn quadratic_solve(a: f64, b: f64, c: f64) -> Option<f64> {
    let discriminant = b.powf(2.0) - (4.0 * a * c);

    if discriminant < 0.0 { return None; }
    if discriminant == 0.0 {
        let x = -b / (2.0 * a);
        return Some(x);
    }
    let x0 = (-b - discriminant.sqrt()) / (2.0 * a);
    let x1 = (-b + discriminant.sqrt()) / (2.0 * a);
    if x0 < 0.0 && x1 < 0.0 {
        return None;
    }
    if x0 < 0.0 || x1 < 0.0 {
        if x0 < 0.0 { Some(x1) } else { Some(x0) }
    } else {
        if x0 < x1 { Some(x0) } else { Some(x1) }
    }
}

