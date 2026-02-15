use dioxus_blog::{BlogPost, BlogError, slugify, MAX_SLUG_ATTEMPTS, EXCERPT_LENGTH};
use sqlx::{SqlitePool, Row};

fn row_to_post(row: &sqlx::sqlite::SqliteRow) -> BlogPost {
    BlogPost {
        id: row.get("id"),
        title: row.get("title"),
        slug: row.get("slug"),
        content: row.get("content"),
        excerpt: row.get("excerpt"),
        author: row.get("author"),
        published: row.get::<i64, _>("published") != 0,
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

pub async fn get_published_posts(pool: &SqlitePool) -> Result<Vec<BlogPost>, BlogError> {
    let rows = sqlx::query(
        "SELECT * FROM posts WHERE published = 1 ORDER BY created_at DESC"
    )
    .fetch_all(pool)
    .await?;

    Ok(rows.iter().map(row_to_post).collect())
}

pub async fn get_all_posts(pool: &SqlitePool) -> Result<Vec<BlogPost>, BlogError> {
    let rows = sqlx::query("SELECT * FROM posts ORDER BY created_at DESC")
        .fetch_all(pool)
        .await?;

    Ok(rows.iter().map(row_to_post).collect())
}

pub async fn get_post_by_slug(pool: &SqlitePool, slug: &str) -> Result<Option<BlogPost>, BlogError> {
    let row = sqlx::query(
        "SELECT * FROM posts WHERE slug = ? AND published = 1"
    )
    .bind(slug)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| row_to_post(&r)))
}

pub async fn get_post_by_id(pool: &SqlitePool, id: &str) -> Result<Option<BlogPost>, BlogError> {
    let row = sqlx::query("SELECT * FROM posts WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await?;

    Ok(row.map(|r| row_to_post(&r)))
}

async fn find_unique_slug(pool: &SqlitePool, base_slug: &str) -> Result<String, BlogError> {
    let mut slug = base_slug.to_string();
    let mut counter = 1;
    
    loop {
        let exists: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM posts WHERE slug = ?")
            .bind(&slug)
            .fetch_one(pool)
            .await?;
        
        if exists == 0 {
            return Ok(slug);
        }
        
        counter += 1;
        slug = format!("{}-{}", base_slug, counter);
        
        if counter > MAX_SLUG_ATTEMPTS {
            return Err(BlogError::Internal(
                "Could not generate unique slug after maximum attempts".to_string()
            ));
        }
    }
}

fn generate_excerpt(content: &str) -> String {
    let truncated: String = content.chars().take(EXCERPT_LENGTH).collect();
    format!("{}...", truncated)
}

pub async fn create_post(
    pool: &SqlitePool,
    title: &str,
    content: &str,
    author: &str,
    published: bool,
) -> Result<(), BlogError> {
    if title.trim().is_empty() {
        return Err(BlogError::Validation("Title cannot be empty".to_string()));
    }
    if content.trim().is_empty() {
        return Err(BlogError::Validation("Content cannot be empty".to_string()));
    }
    if author.trim().is_empty() {
        return Err(BlogError::Validation("Author cannot be empty".to_string()));
    }

    let id = uuid::Uuid::new_v4().to_string();
    let base_slug = slugify(title);
    let slug = find_unique_slug(pool, &base_slug).await?;
    let now = chrono::Utc::now().to_rfc3339();
    let excerpt = generate_excerpt(content);

    sqlx::query(
        "INSERT INTO posts (id, title, slug, content, excerpt, author, published, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(&id)
    .bind(title)
    .bind(&slug)
    .bind(content)
    .bind(&excerpt)
    .bind(author)
    .bind(published as i64)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn update_post(
    pool: &SqlitePool,
    id: &str,
    title: &str,
    content: &str,
    published: bool,
) -> Result<(), BlogError> {
    if title.trim().is_empty() {
        return Err(BlogError::Validation("Title cannot be empty".to_string()));
    }
    if content.trim().is_empty() {
        return Err(BlogError::Validation("Content cannot be empty".to_string()));
    }

    let slug = slugify(title);
    let now = chrono::Utc::now().to_rfc3339();
    let excerpt = generate_excerpt(content);

    let result = sqlx::query(
        "UPDATE posts SET title = ?, slug = ?, content = ?, excerpt = ?, published = ?, updated_at = ?
         WHERE id = ?"
    )
    .bind(title)
    .bind(&slug)
    .bind(content)
    .bind(&excerpt)
    .bind(published as i64)
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(BlogError::NotFound(format!("Post with id {} not found", id)));
    }

    Ok(())
}

pub async fn delete_post(pool: &SqlitePool, id: &str) -> Result<(), BlogError> {
    let result = sqlx::query("DELETE FROM posts WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    
    if result.rows_affected() == 0 {
        return Err(BlogError::NotFound(format!("Post with id {} not found", id)));
    }

    Ok(())
}
