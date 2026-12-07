extern crate core;

use std::error::Error;

mod crypto;
mod modular_arithmetic;
pub mod symmetric;
pub mod password_as_keys;
pub mod ecb_oracle;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() {
    println!("Hello, world!");
}
