use dioxus::prelude::*;
use gloo_net::http::Request;
use dioxus_blog::{BlogPost, format_date};
use crate::{Route, SESSION_TOKEN, API_BASE};

#[component]
pub fn Dashboard() -> Element {
    let mut posts = use_signal(|| Vec::<BlogPost>::new());
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    let nav = navigator();

    let check_auth = use_resource(|| async move {
        check_session().await
    });

    use_effect(move || {
        spawn(async move {
            match fetch_all_posts().await {
                Ok(post_list) => {
                    posts.set(post_list);
                    loading.set(false);
                }
                Err(e) => {
                    error.set(Some(e));
                    loading.set(false);
                }
            }
        });
    });

    match check_auth.read().as_ref() {
        Some(Ok(false)) | Some(Err(_)) => {
            nav.push(Route::Login {});
            return rsx! { p { class: "loading", "Redirecting..." } };
        }
        None => return rsx! { p { class: "loading", "Loading..." } },
        _ => {}
    }

    let logout = move |_| {
        spawn(async move {
            *SESSION_TOKEN.write() = None;
            let _ = Request::post(&format!("{}/logout", API_BASE)).send().await;
            nav.push(Route::Login {});
        });
    };

    let delete_post = move |id: String| {
        spawn(async move {
            if let Some(session) = SESSION_TOKEN.read().as_ref() {
                match Request::post(&format!("{}/posts/{}/delete", API_BASE, id))
                    .header("Authorization", &format!("Bearer {}", session))
                    .send()
                    .await
                {
                    Ok(_) => {
                        match fetch_all_posts().await {
                            Ok(post_list) => {
                                posts.set(post_list);
                            }
                            Err(e) => {
                                error.set(Some(e));
                            }
                        }
                    }
                    Err(e) => {
                        error.set(Some(format!("Failed to delete: {}", e)));
                    }
                }
            }
        });
    };

    rsx! {
        div { class: "container admin-container",
            div { class: "admin-header",
                h1 { "Admin Dashboard" }
                div { class: "admin-actions",
                    Link { to: Route::NewPost {}, class: "btn", "New Post" }
                    button { class: "btn btn-secondary", onclick: logout, "Logout" }
                }
            }

            main { class: "content",
                if let Some(err) = error() {
                    p { class: "error", "{err}" }
                }

                if loading() {
                    p { class: "loading", "Loading posts..." }
                } else if posts().is_empty() {
                    p { class: "empty", "No posts found." }
                } else {
                    table { class: "admin-table",
                        thead {
                            tr {
                                th { "Title" }
                                th { "Author" }
                                th { "Status" }
                                th { "Created" }
                                th { "Actions" }
                            }
                        }
                        tbody {
                            for post in posts() {
                                tr {
                                    td { "{post.title}" }
                                    td { "{post.author}" }
                                    td {
                                        span {
                                            class: if post.published { "badge published" } else { "badge draft" },
                                            if post.published { "Published" } else { "Draft" }
                                        }
                                    }
                                    td { "{format_date(&post.created_at)}" }
                                    td { class: "actions",
                                        Link {
                                            to: Route::EditPost { id: post.id.clone() },
                                            class: "btn btn-sm",
                                            "Edit"
                                        }
                                        button {
                                            class: "btn btn-sm btn-danger",
                                            onclick: {
                                                let id = post.id.clone();
                                                move |_| {
                                                    if web_sys::window()
                                                        .unwrap()
                                                        .confirm_with_message("Delete this post?")
                                                        .unwrap_or(false)
                                                    {
                                                        delete_post(id.clone());
                                                    }
                                                }
                                            },
                                            "Delete"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

async fn check_session() -> Result<bool, String> {
    if let Some(session) = SESSION_TOKEN.read().as_ref() {
        match Request::get(&format!("{}/verify", API_BASE))
            .header("Authorization", &format!("Bearer {}", session))
            .send()
            .await
        {
            Ok(resp) => Ok(resp.status() == 200),
            Err(e) => Err(e.to_string())
        }
    } else {
        Ok(false)
    }
}

async fn fetch_all_posts() -> Result<Vec<BlogPost>, String> {
    let session = SESSION_TOKEN.read().clone().ok_or("No session")?;
    
    let resp = Request::get(&format!("{}/posts", API_BASE))
        .header("Authorization", &format!("Bearer {}", session))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    
    let api_resp: dioxus_blog::ApiResponse<Vec<BlogPost>> = resp.json()
        .await
        .map_err(|e| e.to_string())?;
    
    api_resp.data.ok_or(api_resp.message)
}
