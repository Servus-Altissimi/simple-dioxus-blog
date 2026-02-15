use dioxus_blog::{DEFAULT_ADMIN_USERNAME, DEFAULT_ADMIN_PASSWORD, SESSION_DURATION_SECONDS, BlogError};
use sqlx::{SqlitePool, Row};

pub async fn create_default_admin(pool: &SqlitePool) -> Result<(), BlogError> {
    let count: i64 = sqlx::query("SELECT COUNT(*) as count FROM admins")
        .fetch_one(pool)
        .await?
        .get("count");

    if count == 0 {
        let hash = bcrypt::hash(DEFAULT_ADMIN_PASSWORD, 10)
            .map_err(|e| BlogError::Internal(format!("Password hashing failed: {}", e)))?;
        
        sqlx::query("INSERT INTO admins (username, password_hash) VALUES (?, ?)")
            .bind(DEFAULT_ADMIN_USERNAME)
            .bind(&hash)
            .execute(pool)
            .await?;
    }

    Ok(())
}

pub async fn verify_admin(pool: &SqlitePool, username: &str, password: &str) -> Result<bool, BlogError> {
    if username.trim().is_empty() || password.trim().is_empty() {
        return Ok(false);
    }

    let row = sqlx::query("SELECT password_hash FROM admins WHERE username = ?")
        .bind(username)
        .fetch_optional(pool)
        .await?;

    match row {
        Some(r) => {
            let hash: String = r.get("password_hash");
            bcrypt::verify(password, &hash)
                .map_err(|e| BlogError::Internal(format!("Password verification failed: {}", e)))
        }
        None => Ok(false),
    }
}

pub async fn create_session(pool: &SqlitePool) -> Result<String, BlogError> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().timestamp();

    sqlx::query("INSERT INTO sessions (id, created_at) VALUES (?, ?)")
        .bind(&id)
        .bind(now)
        .execute(pool)
        .await?;

    Ok(id)
}

pub async fn verify_session(pool: &SqlitePool, session_id: &str) -> Result<bool, BlogError> {
    if session_id.trim().is_empty() {
        return Ok(false);
    }

    let row = sqlx::query("SELECT created_at FROM sessions WHERE id = ?")
        .bind(session_id)
        .fetch_optional(pool)
        .await?;

    match row {
        Some(r) => {
            let created: i64 = r.get("created_at");
            let now = chrono::Utc::now().timestamp();
            Ok((now - created) < SESSION_DURATION_SECONDS)
        }
        None => Ok(false),
    }
}
