use axum::{
    extract::{State, Multipart},
    Json,
    http::StatusCode,
};
use std::sync::Arc;
use std::path::Path;
use sqlx::SqlitePool;
use tokio::fs;
use tokio::io::AsyncWriteExt;
use crate::db;
use super::middleware::extract_session_token;

const UPLOAD_DIR: &str = "uploads/images";

pub async fn upload_image(
    State(pool): State<Arc<SqlitePool>>,
    headers: axum::http::HeaderMap,
    mut multipart: Multipart,
) -> (StatusCode, Json<serde_json::Value>) {
    if let Some(session_id) = extract_session_token(&headers) {
        if !db::verify_session(&pool, &session_id).await.unwrap_or(false) {
            return unauthorized_response();
        }
    } else {
        return unauthorized_response();
    }

    if let Err(_) = fs::create_dir_all(UPLOAD_DIR).await {
        return error_response("Failed to create upload directory");
    }

    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("image") {
            if let Some(filename) = field.file_name() {
                if let Some(filepath) = generate_unique_filepath(filename) {
                    if let Ok(data) = field.bytes().await {
                        if let Ok(mut file) = fs::File::create(&filepath).await {
                            if file.write_all(data.as_ref()).await.is_ok() {
                                return success_response(&filepath);
                            }
                        }
                    }
                }
            }
        }
    }

    error_response("No image found in request")
}

fn generate_unique_filepath(filename: &str) -> Option<String> {
    let extension = Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("jpg");
    
    let unique_filename = format!("{}.{}", uuid::Uuid::new_v4(), extension);
    Some(format!("{}/{}", UPLOAD_DIR, unique_filename))
}

fn unauthorized_response() -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({
            "success": false,
            "message": "Unauthorized"
        })),
    )
}

fn error_response(message: &str) -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::BAD_REQUEST,
        Json(serde_json::json!({
            "success": false,
            "message": message
        })),
    )
}

fn success_response(filepath: &str) -> (StatusCode, Json<serde_json::Value>) {
    let url = filepath.replace("uploads/", "/uploads/");
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "success": true,
            "url": url
        })),
    )
}
