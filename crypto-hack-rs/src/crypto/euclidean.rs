pub fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        let tmp = b;
        b = a % b;
        a = tmp;
    }
    a
}

#[derive(Debug)]
pub struct ExtendedEuclideanResult {
    bezout_coefficients: (i64, i64),
    gcd: i64,
    quotients: (i64, i64),
}

/// https://en.wikipedia.org/wiki/Extended_Euclidean_algorithm#Pseudocode
pub fn extended_euclidian(a: i64, b: i64) -> ExtendedEuclideanResult {
    let (mut old_r, mut r) = (a, b);
    let (mut old_s, mut s) = (1, 0);
    let (mut old_t, mut t) = (0, 1);

    while r != 0 {
        let quotient = old_r / r;
        (old_r, r) = (r, old_r - quotient * r);
        (old_s, s) = (s, old_s - quotient * s);
        (old_t, t) = (t, old_t - quotient * t);
    }

    ExtendedEuclideanResult {
        bezout_coefficients: (old_s, old_t),
        gcd: old_r,
        quotients: (t, s),
    }
}