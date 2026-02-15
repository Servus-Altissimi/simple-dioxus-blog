use dioxus::prelude::*;
use gloo_net::http::Request;
use dioxus_blog::BlogPost;
use crate::{Route, SESSION_TOKEN, API_BASE};
use super::{EditorToolbar, editor::handle_editor_keydown};

#[component]
pub fn NewPost() -> Element {
    let mut title = use_signal(|| String::new());
    let mut author = use_signal(|| String::new());
    let mut content = use_signal(|| String::new());
    let mut published = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut is_submitting = use_signal(|| false);
    let nav = navigator();

    let check_auth = use_resource(|| async move { check_auth_status().await });

    match check_auth.read().as_ref() {
        Some(Ok(false)) | Some(Err(_)) => {
            if SESSION_TOKEN.read().is_none() {
                nav.push(Route::Login {});
                return rsx! { p { class: "loading", "Redirecting..." } };
            }
        }
        None => return rsx! { p { class: "loading", "Loading..." } },
        _ => {}
    }

    let onsubmit = move |evt: FormEvent| {
        evt.prevent_default();
        
        if is_submitting() {
            return;
        }
        
        is_submitting.set(true);
        error.set(None);
        
        spawn(async move {
            if let Some(session) = SESSION_TOKEN.read().as_ref() {
                let form = serde_json::json!({
                    "title": title(),
                    "author": author(),
                    "content": content(),
                    "published": published()
                });

                match Request::post(&format!("{}/posts", API_BASE))
                    .header("Authorization", &format!("Bearer {}", session))
                    .json(&form)
                    .unwrap()
                    .send()
                    .await
                {
                    Ok(resp) => {
                        if resp.status() == 200 {
                            nav.push(Route::Dashboard {});
                        } else {
                            if let Ok(err_data) = resp.json::<serde_json::Value>().await {
                                let msg = err_data["message"]
                                    .as_str()
                                    .unwrap_or("Unknown error");
                                error.set(Some(msg.to_string()));
                            } else {
                                error.set(Some(format!("Error: HTTP {}", resp.status())));
                            }
                            is_submitting.set(false);
                        }
                    }
                    Err(e) => {
                        error.set(Some(format!("Network error: {}", e)));
                        is_submitting.set(false);
                    }
                }
            } else {
                error.set(Some("Not logged in".to_string()));
                is_submitting.set(false);
            }
        });
    };

    rsx! {
        div { class: "container admin-container",
            h1 { class: "admin-title", "New Post" }
            
            if let Some(err) = error() {
                p { class: "error-message", "{err}" }
            }
            
            form { class: "admin-form", onsubmit: onsubmit,
                input {
                    r#type: "text",
                    placeholder: "Post Title",
                    value: "{title}",
                    oninput: move |e| title.set(e.value()),
                    required: true
                }
                input {
                    r#type: "text",
                    placeholder: "Author Name",
                    value: "{author}",
                    oninput: move |e| author.set(e.value()),
                    required: true
                }

                div { class: "editor-layout",
                    div { class: "editor-pane",
                        h3 { "Editor" }
                        EditorToolbar { content_signal: content }
                        textarea {
                            name: "content",
                            placeholder: "Write HTML content here...",
                            value: "{content}",
                            oninput: move |e| content.set(e.value()),
                            onkeydown: move |evt| {
                                handle_editor_keydown(&evt, content);
                            },
                            required: true
                        }
                    }
                    
                    div { class: "editor-pane",
                        h3 { "Preview" }
                        div { 
                            class: "preview-pane post-content", 
                            dangerous_inner_html: "{content()}"
                        }
                    }
                }

                label { class: "checkbox",
                    input {
                        r#type: "checkbox",
                        checked: published(),
                        oninput: move |e| published.set(e.checked())
                    }
                    span { "Publish immediately" }
                }
                
                div { class: "form-actions",
                    button { 
                        r#type: "submit", 
                        class: "btn",
                        disabled: is_submitting(),
                        if is_submitting() { "Creating..." } else { "Create Post" }
                    }
                    Link { to: Route::Dashboard {}, class: "btn btn-secondary", "Cancel" }
                }
            }
        }
    }
}

#[component]
pub fn EditPost(id: String) -> Element {
    let nav = navigator();

    let id_for_resource = id.clone();
    let id_for_submit = id.clone();

    let check_auth = use_resource(|| async move { check_auth_status().await });

    let post = use_resource(move || {
        let post_id = id_for_resource.clone();
        async move { fetch_post(&post_id).await }
    });

    let mut title = use_signal(|| String::new());
    let mut content = use_signal(|| String::new());
    let mut published = use_signal(|| false);
    let mut initialized = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut is_submitting = use_signal(|| false);

    match check_auth.read().as_ref() {
        Some(Ok(false)) | Some(Err(_)) => {
            nav.push(Route::Login {});
            return rsx! { p { class: "loading", "Redirecting..." } };
        }
        None => return rsx! { p { class: "loading", "Loading..." } },
        _ => {}
    }

    if let Some(Ok(p)) = post.read().as_ref() {
        if !initialized() {
            title.set(p.title.clone());
            content.set(p.content.clone());
            published.set(p.published);
            initialized.set(true);
        }
    }

    let onsubmit = move |evt: FormEvent| {
        evt.prevent_default();
        
        if is_submitting() {
            return;
        }
        
        is_submitting.set(true);
        error.set(None);
        
        let post_id = id_for_submit.clone();

        spawn(async move {
            if let Some(session) = SESSION_TOKEN.read().as_ref() {
                let form = serde_json::json!({
                    "title": title(),
                    "content": content(),
                    "published": published()
                });

                match Request::post(&format!("{}/posts/{}", API_BASE, post_id))
                    .header("Authorization", &format!("Bearer {}", session))
                    .json(&form)
                    .unwrap()
                    .send()
                    .await
                {
                    Ok(resp) => {
                        if resp.status() == 200 {
                            nav.push(Route::Dashboard {});
                        } else {
                            error.set(Some("Failed to update post".to_string()));
                            is_submitting.set(false);
                        }
                    }
                    Err(e) => {
                        error.set(Some(format!("Network error: {}", e)));
                        is_submitting.set(false);
                    }
                }
            }
        });
    };

    rsx! {
        div { class: "container admin-container",
            match post.read().as_ref() {
                Some(Ok(_)) => rsx! {
                    h1 { class: "admin-title", "Edit Post" }
                    
                    if let Some(err) = error() {
                        p { class: "error-message", "{err}" }
                    }

                    form { class: "admin-form", onsubmit: onsubmit,
                        input {
                            r#type: "text",
                            placeholder: "Post Title",
                            value: "{title}",
                            oninput: move |e| title.set(e.value()),
                            required: true
                        }

                        div { class: "editor-layout",
                            div { class: "editor-pane",
                                h3 { "Editor" }
                                EditorToolbar { content_signal: content }
                                textarea {
                                    name: "content",
                                    placeholder: "Write your post content here (HTML supported)...",
                                    value: "{content}",
                                    oninput: move |e| content.set(e.value()),
                                    onkeydown: move |evt| {
                                        handle_editor_keydown(&evt, content);
                                    },
                                    required: true
                                }
                            }
                            
                            div { class: "editor-pane",
                                h3 { "Preview" }
                                div { 
                                    class: "preview-pane post-content", 
                                    dangerous_inner_html: "{content()}"
                                }
                            }
                        }

                        label { class: "checkbox",
                            input {
                                r#type: "checkbox",
                                checked: published(),
                                oninput: move |e| published.set(e.checked())
                            }
                            span { "Published" }
                        }

                        div { class: "form-actions",
                            button { 
                                r#type: "submit", 
                                class: "btn",
                                disabled: is_submitting(),
                                if is_submitting() { "Updating..." } else { "Update Post" }
                            }
                            Link { to: Route::Dashboard {}, class: "btn btn-secondary", "Cancel" }
                        }
                    }
                },

                Some(Err(e)) => rsx! {
                    p { class: "error", "Error: {e}" }
                    Link { to: Route::Dashboard {}, class: "back", "← Back to Dashboard" }
                },

                None => rsx! {
                    p { class: "loading", "Loading post..." }
                }
            }
        }
    }
}

async fn check_auth_status() -> Result<bool, String> {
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

async fn fetch_post(id: &str) -> Result<BlogPost, String> {
    let session = SESSION_TOKEN.read().clone().ok_or("No session")?;
    
    let resp = Request::get(&format!("{}/posts/{}", API_BASE, id))
        .header("Authorization", &format!("Bearer {}", session))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    
    let api_resp: dioxus_blog::ApiResponse<BlogPost> = resp.json()
        .await
        .map_err(|e| e.to_string())?;
    
    api_resp.data.ok_or(api_resp.message)
}
