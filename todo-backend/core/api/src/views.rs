use actix_web::{HttpResponse, web};
use todo_core_domain::api::get_all;
use todo_shared::errors::NanoServiceError;

const FILE_PATH: &str = "target/tasks.json";

pub async fn get_all_handler() -> Result<HttpResponse, NanoServiceError> {
    let items = get_all(FILE_PATH).await?;
    Ok(HttpResponse::Ok().json(items))
}

pub fn views_factory(app: &mut web::ServiceConfig) {
    app.service(web::scope("/v1/item").route("/get", web::get().to(get_all_handler)));
}
