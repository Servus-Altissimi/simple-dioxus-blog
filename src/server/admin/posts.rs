use axum::{
    extract::{Path, State},
    Json,
    http::StatusCode,
};
use std::sync::Arc;
use sqlx::SqlitePool;
use serde::{Deserialize, Serialize};
use dioxus_blog::{BlogPost, BlogError, ApiResponse};
use crate::db;
use super::middleware::extract_session_token;

#[derive(Serialize)]
pub struct ErrorResponse {
    success: bool,
    message: String,
}

fn error_to_status(error: &BlogError) -> StatusCode {
    match error {
        BlogError::NotFound(_) => StatusCode::NOT_FOUND,
        BlogError::Authentication(_) => StatusCode::UNAUTHORIZED,
        BlogError::Validation(_) => StatusCode::BAD_REQUEST,
        BlogError::Database(_) | BlogError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        BlogError::Network(_) => StatusCode::BAD_GATEWAY,
    }
}

// This auth check is repeated in every handler. 
// Considered using Axum middleware but ran into issues.
// For now, this helper function is good enough.
async fn verify_auth(pool: &SqlitePool, headers: &axum::http::HeaderMap) -> Result<(), BlogError> {
    let session_id = extract_session_token(headers)
        .ok_or_else(|| BlogError::Authentication("Missing authentication token".to_string()))?;
    
    let is_valid = db::verify_session(pool, &session_id)
        .await
        .map_err(|e| BlogError::Database(e.to_string()))?;
    
    if !is_valid {
        return Err(BlogError::Authentication("Invalid or expired session".to_string()));
    }
    
    Ok(())
}

pub async fn get_posts(
    State(pool): State<Arc<SqlitePool>>,
    headers: axum::http::HeaderMap,
) -> (StatusCode, Json<ApiResponse<Vec<BlogPost>>>) {
    if let Err(e) = verify_auth(&pool, &headers).await {
        return (
            error_to_status(&e),
            Json(ApiResponse {
                success: false,
                data: None,
                message: e.to_string(),
            }),
        );
    }

    match db::get_all_posts(&pool).await {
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
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
) -> (StatusCode, Json<ApiResponse<BlogPost>>) {
    if let Err(e) = verify_auth(&pool, &headers).await {
        return (
            error_to_status(&e),
            Json(ApiResponse {
                success: false,
                data: None,
                message: e.to_string(),
            }),
        );
    }

    match db::get_post_by_id(&pool, &id).await {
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
                message: format!("Post with id {} not found", id),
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

#[derive(Deserialize)]
pub struct CreatePostRequest {
    title: String,
    author: String,
    content: String,
    published: bool,
}

pub async fn create_post(
    State(pool): State<Arc<SqlitePool>>,
    headers: axum::http::HeaderMap,
    Json(req): Json<CreatePostRequest>,
) -> (StatusCode, Json<ErrorResponse>) {
    if let Err(e) = verify_auth(&pool, &headers).await {
        return (
            error_to_status(&e),
            Json(ErrorResponse {
                success: false,
                message: e.to_string(),
            }),
        );
    }

    match db::create_post(&pool, &req.title, &req.content, &req.author, req.published).await {
        Ok(_) => (
            StatusCode::OK,
            Json(ErrorResponse {
                success: true,
                message: "Post created successfully".to_string(),
            }),
        ),
        Err(e) => (
            error_to_status(&e),
            Json(ErrorResponse {
                success: false,
                message: e.to_string(),
            }),
        ),
    }
}

#[derive(Deserialize)]
pub struct UpdatePostRequest {
    title: String,
    content: String,
    published: bool,
}

pub async fn update_post(
    State(pool): State<Arc<SqlitePool>>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<UpdatePostRequest>,
) -> (StatusCode, Json<ErrorResponse>) {
    if let Err(e) = verify_auth(&pool, &headers).await {
        return (
            error_to_status(&e),
            Json(ErrorResponse {
                success: false,
                message: e.to_string(),
            }),
        );
    }

    match db::update_post(&pool, &id, &req.title, &req.content, req.published).await {
        Ok(_) => (
            StatusCode::OK,
            Json(ErrorResponse {
                success: true,
                message: "Post updated successfully".to_string(),
            }),
        ),
        Err(e) => (
            error_to_status(&e),
            Json(ErrorResponse {
                success: false,
                message: e.to_string(),
            }),
        ),
    }
}

pub async fn delete_post(
    State(pool): State<Arc<SqlitePool>>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
) -> StatusCode {
    if let Err(e) = verify_auth(&pool, &headers).await {
        return error_to_status(&e);
    }

    match db::delete_post(&pool, &id).await {
        Ok(_) => StatusCode::OK,
        Err(e) => error_to_status(&e),
    }
}
