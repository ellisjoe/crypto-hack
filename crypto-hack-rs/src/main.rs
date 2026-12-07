extern crate core;

use std::error::Error;

pub mod crypto;
pub mod modular_arithmetic;
pub mod symmetric;

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

fn main() {
    println!("Hello, world!");
}
