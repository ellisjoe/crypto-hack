use crate::Result;
use reqwest::Client;
use serde_json::{json, Value};

#[tokio::test]
async fn flipping_cookie() -> Result<()> {
    let client = Api::new();
    let mut cookie = client.get_cookie().await?;

    let (iv, cookie) = cookie.split_at_mut(16);

    iv[6] ^= b'F' ^ b'T';
    iv[7] ^= b'a' ^ b'r';
    iv[8] ^= b'l' ^ b'u';
    iv[9] ^= b's' ^ b'e';
    iv[10] ^= b'e' ^ b';';

    let result = client.check_admin(cookie, iv).await?;

    println!("{:?}", String::from_utf8(result));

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

    async fn check_admin(&self, cookie: &[u8], iv: &[u8]) -> Result<Vec<u8>> {
        let cookie = hex::encode(cookie);
        let iv = hex::encode(iv);
        let bytes = self
            .client
            .get(format!("https://aes.cryptohack.org/flipping_cookie/check_admin/{cookie}/{iv}"))
            .send()
            .await?
            .bytes()
            .await?;
        Ok(bytes.to_vec())
    }

    async fn get_cookie(&self) -> Result<Vec<u8>> {
        let json: Value = self
            .client
            .get("https://aes.cryptohack.org/flipping_cookie/get_cookie")
            .send()
            .await?
            .json()
            .await?;
        let hex = json.as_object().unwrap().get("cookie").unwrap().as_str().unwrap();
        Ok(hex::decode(hex)?)
    }
}
