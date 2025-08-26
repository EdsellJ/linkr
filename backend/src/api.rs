use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use qrcode::QrCode;
use image::Luma;
use std::io::Cursor;
use redis::AsyncCommands;
use serde::Deserialize;
use std::collections::HashMap;
//mod redis;


const AVAILABLE_CODES_KEY: &str = "available_codes";
const USED_CODES_KEY: &str = "used_codes";

#[derive(Deserialize)]
pub struct UrlPayload {
    url: String,
}

#[get("/api/qr")]
async fn generate_qr(query: web::Query<HashMap<String, String>>) -> impl Responder {
    if let Some(url) = query.get("url") {
        match QrCode::new(url) {
            Ok(code) => {
                let img = code.render::<Luma<u8>>().build();
                let mut buf = Cursor::new(Vec::new());

                img.write_to(&mut buf, image::ImageFormat::Png).unwrap();

                HttpResponse::Ok()
                    .content_type("image/png")
                    .body(buf.into_inner())
            }
            Err(_) => HttpResponse::BadRequest().body("Failed to generate QR code"),
        }
    } else {
        HttpResponse::BadRequest().body("Missing URL parameter")
    }
}

#[post("/api/submit_url")]
pub async fn submit_url(payload: web::Json<UrlPayload>) -> impl Responder {
    let redis_url = "redis://127.0.0.1/";
    let client = redis::Client::open(redis_url).unwrap();
    let mut conn = match client.get_multiplexed_async_connection().await {
        Ok(c) => c,
        Err(_) => return HttpResponse::InternalServerError().body("Redis connection error"),
    };

    // Pop a code from available_codes
    let code: Option<String> = match conn.spop(AVAILABLE_CODES_KEY).await {
        Ok(c) => c,
        Err(_) => return HttpResponse::InternalServerError().body("Error popping code"),
    };

    let code = match code {
        Some(c) => c,
        None => return HttpResponse::ServiceUnavailable().body("No available codes!"),
    };

    // Save code -> original URL mapping
    let _: () = match conn.set(&code, &payload.url).await {
        Ok(r) => r,
        Err(_) => return HttpResponse::InternalServerError().body("Error saving URL mapping"),
    };

    // Add the code to used_codes
    let _: () = match conn.sadd(USED_CODES_KEY, &code).await {
        Ok(r) => r,
        Err(_) => return HttpResponse::InternalServerError().body("Error adding to used_codes"),
    };

    // You can return the shortened URL (domain + code) or just the code
    let shortened_url = format!("http://127.0.0.1:8080/r/{}", code);

    HttpResponse::Ok().body(shortened_url)
}

#[get("/r/{code}")]
pub async fn redirect(code: web::Path<String>) -> impl Responder {
    let code = code.into_inner();
    let redis_url = "redis://127.0.0.1/";
    let client = redis::Client::open(redis_url).unwrap();

    let mut conn = match client.get_multiplexed_async_connection().await {
        Ok(c) => c,
        Err(_) => return HttpResponse::InternalServerError().body("Redis connection error"),
    };

    // Get the original URL mapped to the code
    let result: Option<String> = match conn.get(&code).await {
        Ok(r) => r,
        Err(_) => return HttpResponse::InternalServerError().body("Error querying Redis"),
    };

    if let Some(original_url) = result {
        println!("Redirecting to {}", original_url);
        HttpResponse::Found()
            .append_header(("Location", original_url))
            .finish()
    } else {
        HttpResponse::NotFound().body("Short URL not found")
    }
}
