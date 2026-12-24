use actix_web::{App, HttpResponse, HttpServer, Responder, web};
use todo_core_api::views::views_factory;

async fn health() -> impl Responder {
    HttpResponse::Ok().body("OK")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .route("/health", web::get().to(health))
            .configure(views_factory)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
