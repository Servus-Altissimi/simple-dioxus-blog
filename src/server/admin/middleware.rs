use axum::http::header::COOKIE;

pub fn extract_session_token(headers: &axum::http::HeaderMap) -> Option<String> {
    if let Some(auth) = headers.get(axum::http::header::AUTHORIZATION) {
        if let Ok(auth_str) = auth.to_str() {
            if let Some(token) = auth_str.strip_prefix("Bearer ") {
                return Some(token.to_string());
            }
        }
    }
    
    headers.get(COOKIE)?
        .to_str().ok()?
        .split(';')
        .find(|s| s.trim().starts_with("session="))?
        .trim()
        .strip_prefix("session=")?
        .to_string()
        .into()
}
