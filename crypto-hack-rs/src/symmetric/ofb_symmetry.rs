use crate::Result;
use reqwest::Client;
use serde_json::Value;
use crate::crypto::xor::Xor;

#[tokio::test]
async fn ofb_symmetry() -> Result<()> {
    let client = Api::new();
    let mut encrypted = client.encrypt_flag().await?;
    let (iv, ciphertext) = encrypted.split_at_mut(16);
    let mut iv = iv.to_vec();

    let mut flag = Vec::new();

    for chunk in ciphertext.chunks(16) {
        let zeros = &[0u8; 16];
        let encrypted_zeros = client.encrypt(zeros, &iv).await?;

        let iv_key_result = encrypted_zeros.xor(zeros);
        let plaintext = chunk.xor(&iv_key_result);

        flag.extend_from_slice(&plaintext);
        iv = iv_key_result;
    }

    println!("{}", String::from_utf8(flag)?);

    Ok(())
}

#[tokio::test]
async fn ofb_symmetry2() -> Result<()> {
    let client = Api::new();
    let mut encrypted = client.encrypt_flag().await?;
    let (iv, ciphertext) = encrypted.split_at_mut(16);

    let plaintext = client.encrypt(ciphertext, iv).await?;

    println!("{}", String::from_utf8(plaintext)?);
    Ok(())
}

struct Api {
    client: Client,
}

impl Api {
    fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    async fn encrypt(&self, plaintext: &[u8], iv: &[u8]) -> Result<Vec<u8>> {
        let plaintext = hex::encode(plaintext);
        let iv = hex::encode(iv);
        let json: Value = self
            .client
            .get(format!(
                "https://aes.cryptohack.org/symmetry/encrypt/{plaintext}/{iv}"
            ))
            .send()
            .await?
            .json()
            .await?;
        let hex = json
            .as_object()
            .unwrap()
            .get("ciphertext")
            .unwrap()
            .as_str()
            .unwrap();
        Ok(hex::decode(hex)?)
    }

    async fn encrypt_flag(&self) -> Result<Vec<u8>> {
        let json: Value = self
            .client
            .get("https://aes.cryptohack.org/symmetry/encrypt_flag")
            .send()
            .await?
            .json()
            .await?;
        let hex = json
            .as_object()
            .unwrap()
            .get("ciphertext")
            .unwrap()
            .as_str()
            .unwrap();
        Ok(hex::decode(hex)?)
    }
}
