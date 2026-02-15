use axum::{
    extract::{Path, State},
    Json,
    http::StatusCode,
};
use std::sync::Arc;
use sqlx::SqlitePool;
use dioxus_blog::{BlogPost, BlogError, ApiResponse};
use crate::db;

fn error_to_status(error: &BlogError) -> StatusCode {
    match error {
        BlogError::NotFound(_) => StatusCode::NOT_FOUND,
        BlogError::Authentication(_) => StatusCode::UNAUTHORIZED,
        BlogError::Validation(_) => StatusCode::BAD_REQUEST,
        BlogError::Database(_) | BlogError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        BlogError::Network(_) => StatusCode::BAD_GATEWAY,
    }
}

pub async fn get_posts(
    State(pool): State<Arc<SqlitePool>>,
) -> (StatusCode, Json<ApiResponse<Vec<BlogPost>>>) {
    match db::get_published_posts(&pool).await {
        Ok(posts) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(posts),
                message: "OK".to_string(),
            }),
        ),
        Err(e) => (
            error_to_status(&e),
            Json(ApiResponse {
                success: false,
                data: None,
                message: e.to_string(),
            }),
        ),
    }
}

pub async fn get_post(
    State(pool): State<Arc<SqlitePool>>,
    Path(slug): Path<String>,
) -> (StatusCode, Json<ApiResponse<BlogPost>>) {
    match db::get_post_by_slug(&pool, &slug).await {
        Ok(Some(post)) => (
            StatusCode::OK,
            Json(ApiResponse {
                success: true,
                data: Some(post),
                message: "OK".to_string(),
            }),
        ),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse {
                success: false,
                data: None,
                message: "Post not found".to_string(),
            }),
        ),
        Err(e) => (
            error_to_status(&e),
            Json(ApiResponse {
                success: false,
                data: None,
                message: e.to_string(),
            }),
        ),
    }
}
