use crate::Result;
use reqwest::Client;
use serde_json::Value;

#[tokio::test]
async fn ecb_cbc_wtf() -> Result<()> {
    let client = Api::new();
    let encrypted = client.encrypt_flag().await?;

    let mut iv = &encrypted[0..16];
    let flag = &encrypted[16..];

    println!("{iv:?}");
    println!("{flag:?}");

    let (chunks, rem) = flag.as_chunks::<16>();
    println!("Chunks: {chunks:?}");
    println!("Remainder: {rem:?}");

    let mut result = String::new();
    for chunk in chunks {
        let decrypted = client.decrypt(chunk).await?;
        let decrypted = decrypted.iter().zip(iv).map(|(a, b)| a ^ b).collect::<Vec<_>>();
        let output = String::from_utf8(decrypted)?;

        result.push_str(&output);

        iv = chunk;
    }

    println!("{result}");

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

    async fn decrypt(&self, bytes: &[u8; 16]) -> Result<Vec<u8>> {
        let encoded = hex::encode(bytes);
        let json: Value = self.client
            .get(format!(
                "https://aes.cryptohack.org/ecbcbcwtf/decrypt/{encoded}"
            ))
            .send()
            .await?
            .json()
            .await?;
        let hex = json.as_object().unwrap().get("plaintext").unwrap().as_str().unwrap();
        Ok(hex::decode(hex)?)
    }

    async fn encrypt_flag(&self) -> Result<Vec<u8>> {
        let json: Value = self
            .client
            .get("https://aes.cryptohack.org/ecbcbcwtf/encrypt_flag")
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
