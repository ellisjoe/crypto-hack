use std::borrow::Borrow;

pub trait Xor {
    fn xor(self, rhs: impl IntoIterator<Item: Borrow<u8>>) -> Vec<u8>;
}

impl<T: IntoIterator> Xor for T
where
    T::Item: Borrow<u8>,
{
    fn xor(self, rhs: impl IntoIterator<Item: Borrow<u8>>) -> Vec<u8> {
        self.into_iter()
            .zip(rhs)
            .map(|(a, b)| a.borrow() ^ b.borrow())
            .collect()
    }
}
