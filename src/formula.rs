//
// EPITECH PROJECT, 2023
// Formula.rs
// File description:
// Formula
//

pub fn quadratic_solve(a: f64, b: f64, c: f64) -> f64 {
    b.powf(2.0) - 4.0 * a * c
}