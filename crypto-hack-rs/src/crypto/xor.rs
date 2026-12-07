pub trait Xor {
    fn xor(self, rhs: Self) -> Vec<u8>;
}

impl Xor for &[u8] {
    fn xor(self, rhs: Self) -> Vec<u8> {
        xor(&self, rhs)
    }
}

pub fn xor(left: &[u8], right: &[u8]) -> Vec<u8> {
    left.iter().zip(right).map(|(x, y)| x ^ y).collect()
}
