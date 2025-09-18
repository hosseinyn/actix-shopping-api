mod user_models;
mod shopping_models;
mod handlers;
mod db;
mod schema;

use actix_web::{web , App , HttpServer};
use crate::handlers::user_handlers::{create_user , update_user , delete_user , all_users};
use crate::handlers::shopping_handlers::{create_shopping , update_shopping , delete_shopping , all_shoppings};

#[actix_web::main]
pub async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .route("/create-user", web::post().to(create_user))
            .route("/update-user", web::patch().to(update_user))
            .route("/delete-user", web::delete().to(delete_user))
            .route("/all-users", web::get().to(all_users))

            .route("/create-shopping", web::post().to(create_shopping))
            .route("/update-shopping", web::patch().to(update_shopping))
            .route("/delete-shopping", web::post().to(delete_shopping))
            .route("/all-shoppings", web::get().to(all_shoppings))

    }).bind(("127.0.0.1", 8000))?
        .run().await
}