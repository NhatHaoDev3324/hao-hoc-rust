mod config;
mod handlers;
mod model;
mod repositories;
mod routes;
mod services;

use axum::{Router, routing::get};
use config::ENV;
use rust261211_hao_hoc_code::response::{ApiError, ApiResponse};

#[tokio::main]
async fn main() {
    std::sync::LazyLock::force(&ENV);

    let app = Router::new()
        .route("/", get(home))
        .nest("/api", routes::product::routes())
        .fallback(async || ApiError::not_found())
        .method_not_allowed_fallback(async || ApiError::method_not_allowed());

    let listener = tokio::net::TcpListener::bind((ENV.app_host.as_str(), ENV.app_port))
        .await
        .unwrap();
    println!("Server running on http://{}:{}", ENV.app_host, ENV.app_port);

    axum::serve(listener, app).await.unwrap();
}

async fn home() -> ApiResponse<&'static str> {
    ApiResponse::success("Hello Rust Backend!")
}
