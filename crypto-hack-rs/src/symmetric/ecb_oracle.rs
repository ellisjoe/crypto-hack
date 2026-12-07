use crate::Result;
use reqwest::Client;
use serde_json::Value;
use tokio::task::JoinSet;

#[tokio::test]
async fn ecb_oracle() -> Result<()> {

    let mut flag = "crypto{".as_bytes().to_vec();

    loop {
        let next = find_next_byte(&flag).await?;
        flag.push(next);
        let result = str::from_utf8(&flag)?;

        if next == b'}' {
            println!("Flag: {}", result);
            return Ok(());
        } else {
            println!("New flag: {}", result);
        }
    }
}

const BLOCK_SIZE: usize = 16;

async fn find_next_byte(flag: &Vec<u8>) -> Result<u8> {
    let client = Api::new();

    // Add one because we always need to send a byte ourselves in front of the flag.
    // If we don't add one, then when the flag is 15 bytes, we'd still be in block 0, but need
    // to pass in a prefix of size 0 in order to break the last byte and we'd get an error from the
    // endpoint
    let block_num = (flag.len() + 1) / BLOCK_SIZE;

    let start = block_num * BLOCK_SIZE;
    let end = start + BLOCK_SIZE;
    let prefix_len = end - flag.len() - 1;

    let mut prefix = vec![b'0'; prefix_len];
    // Encrypts our prefix "00...00" prepended to the known flag bytes and leaves a single unknown
    // byte at the end that we can start testing for
    let encrypted = client.encrypt(&prefix).await?[start..end].to_vec();

    // Now append our known flag so when we encrypt the only diff between our attempts and what
    // 'encrypted' holds is the last byte
    prefix.extend(flag);

    let mut tasks = JoinSet::new();

    for byte in b' '..=b'~' {
        let attempt_client = client.clone();
        let mut attempt = prefix.clone();
        attempt.push(byte);

        tasks.spawn(async move {
            Result::Ok((attempt_client.encrypt(&attempt).await?[start..end].to_vec(), byte))
        });
    }

    while let Some(task_result) = tasks.join_next().await {
        let (result, byte) = task_result??;
        if result == encrypted {
            return Ok(byte);
        }
    }
    Err("No byte found".into())
}

#[derive(Clone)]
struct Api {
    client: Client,
}

impl Api {
    fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    pub async fn encrypt(&self, bytes: &[u8]) -> Result<Vec<u8>> {
        let request = hex::encode(bytes);
        let result: Value = self
            .client
            .get(format!("https://aes.cryptohack.org/ecb_oracle/encrypt/{request}"))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        let hex = result.as_object().unwrap().get("ciphertext").unwrap().as_str().unwrap();
        Ok(hex::decode(hex)?)
    }
}
