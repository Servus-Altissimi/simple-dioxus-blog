use serde::{Deserialize, Serialize};
use std::fmt;

pub mod components;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BlogPost {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub content: String,
    pub excerpt: String,
    pub author: String,
    pub published: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

#[derive(Debug)]
pub enum BlogError {
    Database(String),
    NotFound(String),
    Authentication(String),
    Validation(String),
    Network(String),
    Internal(String),
}

impl fmt::Display for BlogError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            BlogError::Database(msg) => write!(f, "Database error: {}", msg),
            BlogError::NotFound(msg) => write!(f, "Not found: {}", msg),
            BlogError::Authentication(msg) => write!(f, "Authentication error: {}", msg),
            BlogError::Validation(msg) => write!(f, "Validation error: {}", msg),
            BlogError::Network(msg) => write!(f, "Network error: {}", msg),
            BlogError::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl std::error::Error for BlogError {}

#[cfg(not(target_arch = "wasm32"))]
impl From<sqlx::Error> for BlogError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => BlogError::NotFound("Record not found".to_string()),
            _ => BlogError::Database(err.to_string()),
        }
    }
}

pub fn slugify(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() {
                c
            } else if c.is_whitespace() || c == '-' {
                '-'
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
}

pub fn format_date(date_str: &str) -> String {
    date_str.split('T').next().unwrap_or(date_str).to_string()
}

pub fn strip_html(html: &str) -> String {
    let mut result = String::new();
    let mut in_tag = false;
    
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => result.push(c),
            _ => {}
        }
    }
    
    result.trim().to_string()
}

pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub const DEFAULT_ADMIN_USERNAME: &str = "admin";
pub const DEFAULT_ADMIN_PASSWORD: &str = "admin123";
pub const SESSION_DURATION_SECONDS: i64 = 86400;
pub const MAX_SLUG_ATTEMPTS: u32 = 100;
pub const EXCERPT_LENGTH: usize = 200;
