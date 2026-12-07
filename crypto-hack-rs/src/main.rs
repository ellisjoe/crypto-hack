extern crate core;

use std::error::Error;

pub mod crypto;
pub mod ecb_cbc_wtf;
pub mod ecb_oracle;
pub mod flipping_cookie;
mod modular_arithmetic;
pub mod ofb_symmetry;
pub mod password_as_keys;
pub mod symmetric;
pub mod bean_counter;

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

fn main() {
    println!("Hello, world!");
}
