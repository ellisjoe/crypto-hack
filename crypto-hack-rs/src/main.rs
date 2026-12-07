extern crate core;

use std::error::Error;

mod crypto;
mod modular_arithmetic;
pub mod symmetric;
pub mod password_as_keys;
pub mod ecb_oracle;
pub mod ecb_cbc_wtf;
pub mod flipping_cookie;

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

fn main() {
    println!("Hello, world!");
}
