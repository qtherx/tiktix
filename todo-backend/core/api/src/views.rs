use actix_web::{HttpResponse, web};
use todo_core_domain::api::{ToDoItemDto, create, delete, get_all, get_by_name, update};
use todo_shared::errors::NanoServiceError;
use todo_shared::extractors::HeaderToken;

const FILE_PATH: &str = "target/tasks.json";

pub async fn get_all_handler() -> Result<HttpResponse, NanoServiceError> {
    let items = get_all(FILE_PATH).await?;
    Ok(HttpResponse::Ok().json(items))
}

pub async fn get_by_name_handler(path: web::Path<String>) -> Result<HttpResponse, NanoServiceError> {
    let name = path.into_inner();
    let item = get_by_name(FILE_PATH, &name).await?;
    Ok(HttpResponse::Ok().json(item))
}

pub async fn create_handler(
    token: HeaderToken,
    body: web::Json<ToDoItemDto>,
) -> Result<HttpResponse, NanoServiceError> {
    let _ = token.message;
    let items = create(FILE_PATH, body.into_inner()).await?;
    Ok(HttpResponse::Created().json(items))
}

pub async fn update_handler(
    body: web::Json<ToDoItemDto>,
) -> Result<HttpResponse, NanoServiceError> {
    let items = update(FILE_PATH, body.into_inner()).await?;
    Ok(HttpResponse::Ok().json(items))
}

pub async fn delete_handler(path: web::Path<String>) -> Result<HttpResponse, NanoServiceError> {
    let name = path.into_inner();
    let items = delete(FILE_PATH, &name).await?;
    Ok(HttpResponse::Ok().json(items))
}

pub fn views_factory(app: &mut web::ServiceConfig) {
    app.service(
        web::scope("/v1/item")
            .route("/get", web::get().to(get_all_handler))
            .route("/get/{name}", web::get().to(get_by_name_handler))
            .route("/create", web::post().to(create_handler))
            .route("/update", web::patch().to(update_handler))
            .route("/delete/{name}", web::delete().to(delete_handler)),
    );
}
