use axum::{
    extract::State,
    Json,
    http::StatusCode,
};
use std::sync::Arc;
use sqlx::SqlitePool;
use serde::{Deserialize, Serialize};
use dioxus_blog::BlogError;
use crate::db;
use super::middleware::extract_session_token;

#[derive(Deserialize)]
pub struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    success: bool,
    session_id: Option<String>,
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

pub async fn login(
    State(pool): State<Arc<SqlitePool>>,
    Json(req): Json<LoginRequest>,
) -> (StatusCode, Json<LoginResponse>) { 
    if req.username.trim().is_empty() || req.password.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(LoginResponse {
                success: false,
                session_id: None,
                message: "Username and password are required".to_string(),
            })
        );
    }

    match db::verify_admin(&pool, &req.username, &req.password).await {
        Ok(true) => {
            match db::create_session(&pool).await {
                Ok(session_id) => (
                    StatusCode::OK,
                    Json(LoginResponse {
                        success: true,
                        session_id: Some(session_id),
                        message: "Login successful".to_string(),
                    })
                ),
                Err(e) => (
                    error_to_status(&e),
                    Json(LoginResponse {
                        success: false,
                        session_id: None,
                        message: format!("Failed to create session: {}", e),
                    })
                ),
            }
        }
        Ok(false) => (
            StatusCode::UNAUTHORIZED,
            Json(LoginResponse {
                success: false,
                session_id: None,
                message: "Invalid username or password".to_string(),
            })
        ),
        Err(e) => (
            error_to_status(&e),
            Json(LoginResponse {
                success: false,
                session_id: None,
                message: format!("Authentication error: {}", e),
            })
        ),
    }
}

pub async fn logout() -> StatusCode { 
    StatusCode::OK
}

pub async fn verify(
    State(pool): State<Arc<SqlitePool>>,
    headers: axum::http::HeaderMap,
) -> StatusCode {
    match extract_session_token(&headers) {
        Some(session_id) => {
            match db::verify_session(&pool, &session_id).await {
                Ok(true) => StatusCode::OK,
                Ok(false) => StatusCode::UNAUTHORIZED,
                Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
            }
        }
        None => StatusCode::UNAUTHORIZED,
    }
}
