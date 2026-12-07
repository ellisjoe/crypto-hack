use std::fs;
use crate::Result;
use reqwest::Client;
use serde_json::Value;
use crate::crypto::xor::Xor;

#[tokio::test]
async fn bean_counter() -> Result<()> {
    let client = Api::new();
    let encrypted = client.encrypt().await?;

    let png_header = b"\x89\x50\x4E\x47\x0D\x0A\x1A\x0A\x00\x00\x00\x0D\x49\x48\x44\x52";
    let key = encrypted[0..16].xor(png_header);

    let decrypted = encrypted.xor(key.iter().cycle());

    fs::write("flag.png", decrypted)?;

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

    async fn encrypt(&self) -> Result<Vec<u8>> {
        let json: Value = self
            .client
            .get("https://aes.cryptohack.org/bean_counter/encrypt")
            .send()
            .await?
            .json()
            .await?;
        let hex = json
            .as_object()
            .unwrap()
            .get("encrypted")
            .unwrap()
            .as_str()
            .unwrap();
        Ok(hex::decode(hex)?)
    }
}
