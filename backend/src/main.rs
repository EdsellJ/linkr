use actix_files::Files;
use actix_web::{App, HttpServer};
mod api;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(api::submit_url)
            .service(api::generate_qr)
            .service(api::redirect)
            .service(Files::new("/", "../dist").index_file("index.html"))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
