mod db;
mod admin;
mod routes;

use axum::{Router, routing::get};
use std::sync::Arc;
use tower_http::services::ServeDir;
use tower_http::cors::{CorsLayer, Any};

const PUBLIC_SERVER_PORT: &str = "0.0.0.0:8080";

#[tokio::main]
async fn main() {
    let pool = db::init_db().await.expect("Failed to initialize database");
    let pool = Arc::new(pool);

    print_startup_info();

    let public_pool = pool.clone();
    let admin_pool = pool.clone();

    tokio::spawn(async move {
        run_public_server(public_pool).await;
    });

    admin::run_admin_server(admin_pool).await;
}

async fn run_public_server(pool: Arc<sqlx::SqlitePool>) {
    let app = Router::new()
        .route("/", get(routes::ssr_home))
        .route("/post/:slug", get(routes::ssr_post))
        .route("/api/posts", get(routes::get_posts))
        .route("/api/posts/:slug", get(routes::get_post))
        .nest_service("/uploads", ServeDir::new("uploads"))
        .nest_service("/assets", ServeDir::new("assets"))
        .layer(CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any))
        .with_state(pool)
        .fallback_service(ServeDir::new("dist"));

    let listener = tokio::net::TcpListener::bind(PUBLIC_SERVER_PORT)
        .await
        .unwrap();
    
    axum::serve(listener, app).await.unwrap();
}

fn print_startup_info() {
    println!("Starting servers...");
    println!("Public blog: http://localhost:8080");
    println!("Admin dashboard: http://localhost:6602");
    println!("Default admin: username={}, password={}", 
             dioxus_blog::DEFAULT_ADMIN_USERNAME,
             dioxus_blog::DEFAULT_ADMIN_PASSWORD);
}
