use malachite::base::num::arithmetic::traits::{ExtendedGcd, Gcd, Mod, ModPow, UnsignedAbs};
use malachite::base::num::basic::traits::One;
use malachite::{Integer, Natural};
use malachite::base::num::conversion::traits::PowerOf2Digits;
use sha2::{Digest, Sha256};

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
    let d = d.mod_op(Integer::from(totient)).unsigned_abs();

    let c: &Natural = &"77578995801157823671636298847186723593814843845525223303932".parse().unwrap();
    let decrypted = c.mod_pow(d, N);

    println!("{decrypted}");
}

#[test]
fn rsa_signatures() {
    let N: &Natural = &"15216583654836731327639981224133918855895948374072384050848479908982286890731769486609085918857664046075375253168955058743185664390273058074450390236774324903305663479046566232967297765731625328029814055635316002591227570271271445226094919864475407884459980489638001092788574811554149774028950310695112688723853763743238753349782508121985338746755237819373178699343135091783992299561827389745132880022259873387524273298850340648779897909381979714026837172003953221052431217940632552930880000919436507245150726543040714721553361063311954285289857582079880295199632757829525723874753306371990452491305564061051059885803".parse().unwrap();
    let d: &Natural = &"11175901210643014262548222473449533091378848269490518850474399681690547281665059317155831692300453197335735728459259392366823302405685389586883670043744683993709123180805154631088513521456979317628012721881537154107239389466063136007337120599915456659758559300673444689263854921332185562706707573660658164991098457874495054854491474065039621922972671588299315846306069845169959451250821044417886630346229021305410340100401530146135418806544340908355106582089082980533651095594192031411679866134256418292249592135441145384466261279428795408721990564658703903787956958168449841491667690491585550160457893350536334242689".parse().unwrap();

    let message = "crypto{Immut4ble_m3ssag1ng}";
    let digest = Sha256::digest(message.as_bytes());
    let hash = Natural::from_power_of_2_digits_desc(8, digest.into_iter()).unwrap();

    let signature = hash.mod_pow(d, N);

    println!("{signature}");
}

#[test]
fn monoprime() {
    let N: &Natural = &"171731371218065444125482536302245915415603318380280392385291836472299752747934607246477508507827284075763910264995326010251268493630501989810855418416643352631102434317900028697993224868629935657273062472544675693365930943308086634291936846505861203914449338007760990051788980485462592823446469606824421932591".parse().unwrap();
    let e: &Natural = &"65537".parse().unwrap();
    let ct: &Natural = &"161367550346730604451454756189028938964941280347662098798775466019463375610700074840105776873791605070092554650190486030367121011578171525759600774739890458414593857709994072516290998135846956596662071379067305011746842247628316996977338024343628757374524136260758515864509435302781735938531030576289086798942".parse().unwrap();

    let totient = &(N - Natural::ONE);
    let (_, d, _) = e.extended_gcd(totient);
    let d = d.mod_op(Integer::from(totient)).unsigned_abs();

    let decrypted = ct.mod_pow(d, N);
    let bytes = decrypted.to_power_of_2_digits_desc(8);
    println!("{}", String::from_utf8(bytes).unwrap());
}