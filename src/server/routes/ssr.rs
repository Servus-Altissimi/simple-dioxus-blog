use axum::{
    extract::{Path, State},
    response::{Html, IntoResponse},
    http::StatusCode,
};
use std::sync::Arc;
use sqlx::SqlitePool;
use dioxus::prelude::*;
use crate::db;


use dioxus_blog::components::{HomePage, PostPage, NotFoundPage, ErrorPage};
use dioxus_blog::html_escape;

// Wrap Dioxus SSR output in HTML
fn wrap_html(body: String, title: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{}</title>
    <link rel="stylesheet" href="/assets/css/style.css">
</head>
<body>
    {}
    <script type="module" src="/assets/dioxus/dioxus-blog.js"></script>
</body>
</html>"#,
        html_escape(title), body
    )
}

pub async fn ssr_home(
    State(pool): State<Arc<SqlitePool>>,
) -> impl IntoResponse {
    match db::get_published_posts(&pool).await {
        Ok(posts) => { 
            let body = dioxus_ssr::render_element(rsx! {
                HomePage { posts: posts }
            });
            Html(wrap_html(body, "Simple Blog"))
        }
        Err(_) => {
            let body = dioxus_ssr::render_element(rsx! {
                ErrorPage {}
            });
            Html(wrap_html(body, "Error - Simple Blog"))
        }
    }
}

pub async fn ssr_post(
    State(pool): State<Arc<SqlitePool>>,
    Path(slug): Path<String>,
) -> impl IntoResponse {
    match db::get_post_by_slug(&pool, &slug).await {
        Ok(Some(post)) => {
            let title = format!("{} - Simple Blog", post.title);
            let body = dioxus_ssr::render_element(rsx! {
                PostPage { post: post }
            });
            Html(wrap_html(body, &title)).into_response()
        }
        Ok(None) => {
            let body = dioxus_ssr::render_element(rsx! {
                NotFoundPage {}
            });
            (StatusCode::NOT_FOUND, Html(wrap_html(body, "Not Found - Simple Blog"))).into_response()
        }
        Err(_) => {
            let body = dioxus_ssr::render_element(rsx! {
                ErrorPage {}
            });
            (StatusCode::INTERNAL_SERVER_ERROR, Html(wrap_html(body, "Error - Simple Blog"))).into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_title() {
        let page = wrap_html(String::new(), "</title><script>alert(1)</script>");
        assert!(!page.contains("<script>alert"));
        assert!(page.contains("&lt;script&gt;"));
    }
}
