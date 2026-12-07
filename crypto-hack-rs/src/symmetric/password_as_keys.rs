use crate::Result;
use aes::cipher::{BlockCipherDecrypt, KeyInit};
use aes::{Aes128, Block};
use reqwest::Client;
use serde_json::Value;

#[tokio::test]
async fn password_as_keys() -> Result<()> {
    let client = Api::new();
    let ciphertext = client.encrypt_flag().await;
    let ciphertext = hex::decode(ciphertext)?;

    let words = client.all_words().await;

    for word in words {
        let digest = md5::compute(word.as_bytes()).0;
        let key = Aes128::new_from_slice(&digest)?;

        let mut copy = ciphertext.clone();
        let (blocks, _) = Block::slice_as_chunks_mut(&mut copy);
        key.decrypt_blocks(blocks);

        let Ok(plaintext) = String::from_utf8(copy) else {
            continue;
        };

        if plaintext.starts_with("crypto") {
            println!("key: {word}");
            println!("plaintext: {plaintext}");
            return Ok(());
        }
    }

    Ok(())
}

struct Api {
    client: Client,
}

impl Api {
    pub fn new() -> Self {
        Api {
            client: Client::new(),
        }
    }

    async fn encrypt_flag(&self) -> String {
        let json: Value = self
            .client
            .get("https://aes.cryptohack.org/passwords_as_keys/encrypt_flag")
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        json.as_object()
            .unwrap()
            .get("ciphertext")
            .unwrap()
            .as_str()
            .unwrap()
            .to_string()
    }

    async fn all_words(&self) -> Vec<String> {
        let text = self.client.get("https://gist.githubusercontent.com/wchargin/8927565/raw/d9783627c731268fb2935a731a618aa8e95cf465/words")
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        text.lines().map(|s| s.to_string()).collect()
    }
}
