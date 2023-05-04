//
// EPITECH PROJECT, 2023
// Formula.rs
// File description:
// Formula
//

pub fn quadratic_solve(a: f64, b: f64, c: f64) -> Option<f64> {
    let discriminant = b.powf(2.0) - 4.0 * a * c;

    if discriminant < 0.0 { return None; }
    if discriminant == 0.0 {
        let x = -b / 2.0 * a;
        return Some(a * x.powf(2.0) + b * x + c);
    }
    let x0 = (-b + discriminant.sqrt()) / (2.0 * a);
    let x1 = (-b - discriminant.sqrt()) / (2.0 * a);
    let soluce1 = a * x0.powf(2.0) + b * x0 + c;
    let soluce2 = a * x1.powf(2.0) + b * x1 + c;
    if soluce1 < 0.0 || soluce2 < 0.0 {
        if soluce1 < 0.0 { Some(soluce2) } else { Some(soluce1) }
    } else {
        if soluce1 < soluce2 { Some(soluce1) } else { Some(soluce2) }
    }
}