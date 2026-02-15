use dioxus::prelude::*;
use gloo_net::http::Request;
use dioxus_blog::{BlogPost, ApiResponse};
use dioxus_blog::components::{BlogLayout, Header, PostCard};

const STYLE_CSS: Asset = asset!("/assets/css/style.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Stylesheet { href: STYLE_CSS }
        Router::<Route> {}
    }
}

#[derive(Clone, Routable, Debug, PartialEq)]
enum Route {
    #[route("/")]
    Home {},
    #[route("/post/:slug")]
    Post { slug: String },
}

#[component]
fn Home() -> Element {
    let posts = use_resource(|| async move { get_posts().await });

    rsx! {
        BlogLayout {
            div { class: "container",
                Header { link_to_home: false }
                
                main { class: "content",
                    match posts.read().as_ref() {
                        Some(Ok(post_list)) if !post_list.is_empty() => rsx! {
                            for post in post_list {
                                PostCard { post: post.clone() }
                            }
                        },
                        Some(Ok(_)) => rsx! {
                            p { class: "empty", "No posts yet." }
                        },
                        Some(Err(e)) => rsx! {
                            p { class: "error", "Error: {e}" }
                        },
                        None => rsx! {
                            p { "Loading..." }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Post(slug: String) -> Element {
    let post = use_resource(move || {
        let s = slug.clone();
        async move { get_post(&s).await }
    });

    rsx! {
        BlogLayout {
            div { class: "container",
                Header { link_to_home: true }
                
                main { class: "content",
                    match post.read().as_ref() {
                        Some(Ok(p)) => rsx! {
                            article { class: "post-full",
                                h1 { "{p.title}" }
                                p { class: "meta", "By {p.author} - {dioxus_blog::format_date(&p.created_at)}" }
                                div { class: "post-content", dangerous_inner_html: "{p.content}" }
                            }
                            a { href: "/", class: "back", "← All posts" }
                        },
                        Some(Err(e)) => rsx! {
                            p { class: "error", "Error: {e}" }
                            a { href: "/", "← Back" }
                        },
                        None => rsx! {
                            p { "Loading..." }
                        }
                    }
                }
            }
        }
    }
}

async fn get_posts() -> Result<Vec<BlogPost>, String> {
    let resp = Request::get("http://localhost:8080/api/posts")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    
    let api_resp: ApiResponse<Vec<BlogPost>> = resp.json().await.map_err(|e| e.to_string())?;
    api_resp.data.ok_or(api_resp.message)
}

async fn get_post(slug: &str) -> Result<BlogPost, String> {
    let resp = Request::get(&format!("http://localhost:8080/api/posts/{}", slug))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    
    let api_resp: ApiResponse<BlogPost> = resp.json().await.map_err(|e| e.to_string())?;
    api_resp.data.ok_or(api_resp.message)
}
