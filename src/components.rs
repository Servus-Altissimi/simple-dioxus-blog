// hydration stuff

use dioxus::prelude::*;
use crate::{BlogPost, format_date, strip_html};

#[component]
pub fn BlogLayout(children: Element) -> Element {
    rsx! {
        {children}
    }
}

#[component]
pub fn Header(link_to_home: bool) -> Element {
    rsx! {
        header { class: "header",
            if link_to_home {
                a { href: "/", 
                    h1 { "Blog" }
                }
            } else {
                h1 { "Blog" }
            }
            p { class: "subtitle", "Built with Rust, Dioxus and Love" }
        }
    }
}


#[component]
pub fn PostCard(post: BlogPost) -> Element {
    let slug = post.slug.clone();
    let slug2 = post.slug.clone();
    
    rsx! {
        article { class: "post-card",
            a { href: "/post/{slug}",
                h2 { "{post.title}" }
            }
            p { class: "meta", "By {post.author} - {format_date(&post.created_at)}" }
            p { class: "excerpt", "{strip_html(&post.excerpt)}" }
            a { href: "/post/{slug2}", "Read more" }
        }
    }
}

#[component]
pub fn HomePage(posts: Vec<BlogPost>) -> Element {
    rsx! {
        BlogLayout {
            div { class: "container",
                Header { link_to_home: false }
                
                main { class: "content",
                    if posts.is_empty() {
                        p { class: "empty", "No posts yet." }
                    } else {
                        for post in posts {
                            PostCard { post: post }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn PostPage(post: BlogPost) -> Element {
    rsx! {
        BlogLayout {
            div { class: "container",
                Header { link_to_home: true }
                
                main { class: "content",
                    article { class: "post-full",
                        h1 { "{post.title}" }
                        p { class: "meta", "By {post.author} - {format_date(&post.created_at)}" }
                        div { 
                            class: "post-content", 
                            dangerous_inner_html: "{post.content}"
                        }
                    }
                    a { href: "/", class: "back", "← All posts" }
                }
            }
        }
    }
}

#[component]
pub fn NotFoundPage() -> Element { // redundant
    rsx! {
        BlogLayout {
            div { class: "container",
                Header { link_to_home: true }
                
                main { class: "content",
                    p { class: "error", "Post not found" }
                    a { href: "/", class: "back", "← Back" }
                }
            }
        }
    }
}

#[component]
pub fn ErrorPage() -> Element {
    rsx! {
        BlogLayout {
            div { class: "container",
                main { class: "content",
                    p { class: "error", "Error loading posts" }
                }
            }
        }
    }
}
