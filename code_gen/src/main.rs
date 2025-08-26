use rand::{distr::Alphanumeric, Rng};
use redis::AsyncCommands;

const CODE_LENGTH: usize = 7;
const BATCH_SIZE: usize = 1000;
const AVAILABLE_CODES_KEY: &str = "available_codes";
const USED_CODES_KEY: &str = "used_codes";

/// Generates a random base62 string
fn generate_code() -> String {
    rand::rng()
        .sample_iter(&Alphanumeric)
        .take(CODE_LENGTH)
        .map(char::from)
        .collect()
}

/// Refills the `available_codes` pool with unique codes
pub async fn refill_available_codes(redis_url: &str) -> redis::RedisResult<()> {
    let client = redis::Client::open(redis_url)?;
    let mut conn = client.get_multiplexed_async_connection().await?;

    let mut new_codes = Vec::new();

    while new_codes.len() < BATCH_SIZE {
        let code = generate_code();

        // Check both available_codes and used_codes
        let exists_in_available: bool = conn.sismember(AVAILABLE_CODES_KEY, &code).await?;
        let exists_in_used: bool = conn.sismember(USED_CODES_KEY, &code).await?;

        if !exists_in_available && !exists_in_used {
            new_codes.push(code);
        }
    }

    // Add all new codes in a single SADD command
    let _: () = conn.sadd(AVAILABLE_CODES_KEY, new_codes).await?;
    println!("Refilled {} new codes to {}", BATCH_SIZE, AVAILABLE_CODES_KEY);

    Ok(())
}

#[tokio::main]
async fn main() {
    let redis_url = "redis://127.0.0.1/";
    if let Err(e) = refill_available_codes(redis_url).await {
        eprintln!("Error: {:?}", e);
    }
}