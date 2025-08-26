use redis::AsyncCommands;

pub async fn set_redis_value(my_value: String) -> String {
    // Create a Redis connection
    let client = redis::Client::open("redis://127.0.0.1/").unwrap();
    let mut con = client.get_multiplexed_async_connection().await.unwrap();

    // Set a key-value pair in Redis
    let _: () = con.set("website", my_value).await.unwrap();

    // Retrieve the value back
    let result: String = con.get("website").await.unwrap();
    
    result
}