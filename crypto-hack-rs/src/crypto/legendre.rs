use crate::crypto::legendre::LegendreResult::{NonResidue, Residue, Zero};
use num_bigint::BigInt;

#[derive(Debug, PartialEq, Eq)]
pub enum LegendreResult {
    Residue,
    NonResidue,
    Zero,
}

pub fn legendre(a: &BigInt, p: &BigInt) -> LegendreResult {
    let exp = (p - BigInt::ONE) / BigInt::from(2);
    let legendre = a.modpow(&exp, p);

    match legendre {
        l if l == p - BigInt::ONE => NonResidue,
        l if l == BigInt::ONE => Residue,
        l if l == BigInt::ZERO => Zero,
        _ => unreachable!(),
    }
}

// This only works if is a quadratic residue and p = 3 mod 4
// https://en.wikipedia.org/wiki/Legendre_symbol#Properties_of_the_Legendre_symbol
pub fn root(a: &BigInt, p: &BigInt) -> BigInt {
    let exp = (p + BigInt::ONE) / BigInt::from(4);
    a.modpow(&exp, p)
}
