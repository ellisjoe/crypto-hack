use malachite::base::num::arithmetic::traits::{ExtendedGcd, Gcd, Mod, ModPow, UnsignedAbs};
use malachite::base::num::basic::traits::One;
use malachite::base::num::logic::traits::BitIterable;
use malachite::{Integer, Natural};
use malachite::base::num::conversion::traits::PowerOf2Digits;
use crate::crypto::euclidean::extended_euclidian;

#[test]
fn modular_exponentiation() {
    let result = Natural::from(101u32).mod_pow(Natural::from(17u32), Natural::from(22663u32));

    println!("{result}");
}

#[test]
fn public_keys() {
    let e: Natural = 65537u32.into();
    let p: Natural = 17u32.into();
    let q: Natural = 23u32.into();
    let N = p * q;

    let data: Natural = 12u32.into();

    println!("{}", data.mod_pow(e, N));
}

#[test]
fn eulers_totient() {
    let p: Natural = "857504083339712752489993810777".parse().unwrap();
    let q: Natural = "1029224947942998075080348647219".parse().unwrap();
    let N = &p * &q;

    let totient = (p - Natural::ONE) * (q - Natural::ONE);

    println!("{N}");
    println!("{totient}");
}

#[test]
fn private_keys() {
    let p: &Natural = &"857504083339712752489993810777".parse().unwrap();
    let q: &Natural = &"1029224947942998075080348647219".parse().unwrap();
    let e: &Natural = &"65537".parse().unwrap();
    let N = p * q;

    let totient = &((p - Natural::ONE) * (q - Natural::ONE));

    // p, q = secret primes
    // e = public exponent
    // N = p * q
    // totient(N) = (p-1)(q-1)
    // gcd(e, totient(N)) = 1

    // 0 <= m < N
    // Encryption: m^e mod N = c
    // Decryption: c^d mod N = m

    // Substitution: (m^e)^d mod N = m
    //                m^ed mod N = m

    // Assumes gcd(m, N) = 1
    // Euler's theorem: m^(k * totient(N)) mod N = 1
    //                  m^(k * totient(N) + 1) mod N = m

    // Combine the two: m^ed mod N = m^(k * totient(N) + 1) mod N
    //                  ed = k * totient(N) + 1

    // Bezout's identity: ax + by = gcd(a, b)

    // We know gcd(e, totient(N)) = 1
    // Therefore: ed + (-k) * totient(N) = 1
    // And we can use the extended Euclidean algorithm to find the Bezout coefficients
    // Where x = d and y = -k

    // We can compute the totient of N as (p-1)(q-1) which is otherwise hard without knowing p and q

    println!("{N}");
    println!("{:?}", e.extended_gcd(totient));
}

#[test]
fn decryption() {
    let p: &Natural = &"857504083339712752489993810777".parse().unwrap();
    let q: &Natural = &"1029224947942998075080348647219".parse().unwrap();
    let e: &Natural = &"65537".parse().unwrap();
    let N = &(p * q);

    let totient = &((p - Natural::ONE) * (q - Natural::ONE));
    let (_, d, _) = &e.extended_gcd(totient);
    let d = d.mod_op(Integer::from(N)).unsigned_abs();

    let c: &Natural = &"77578995801157823671636298847186723593814843845525223303932".parse().unwrap();
    let decrypted = c.mod_pow(d, N);

    println!("{decrypted}");
}