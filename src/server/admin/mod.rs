mod auth;
mod posts;
mod uploads;
mod middleware;

use axum::{Router, routing::{get, post}, http::Method};
use std::sync::Arc;
use sqlx::SqlitePool;
use tower_http::services::ServeDir;
use tower_http::cors::CorsLayer;

pub async fn run_admin_server(pool: Arc<SqlitePool>) {
    let app = Router::new()
        .route("/api/login", post(auth::login))
        .route("/api/logout", post(auth::logout))
        .route("/api/verify", get(auth::verify))
        .route("/api/posts", get(posts::get_posts).post(posts::create_post))
        .route("/api/posts/:id", get(posts::get_post).post(posts::update_post))
        .route("/api/posts/:id/delete", post(posts::delete_post))
        .route("/api/upload/image", post(uploads::upload_image))
        .nest_service("/uploads", ServeDir::new("uploads"))
        .layer(CorsLayer::new()
            .allow_origin("http://localhost:6603".parse::<axum::http::HeaderValue>().unwrap())
            .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::OPTIONS])
            .allow_headers([
                axum::http::header::CONTENT_TYPE,
                axum::http::header::COOKIE,
                axum::http::header::AUTHORIZATION,
            ])
            .allow_credentials(true))
        .with_state(pool)
        .fallback_service(ServeDir::new("admin-dist"));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:6602")
        .await
        .unwrap();
    
    axum::serve(listener, app).await.unwrap();
}
