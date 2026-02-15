use dioxus::prelude::*;
use gloo_net::http::Request;
use crate::{Route, SESSION_TOKEN, API_BASE};

#[component]
pub fn Login() -> Element {
    let mut username = use_signal(|| String::new());
    let mut password = use_signal(|| String::new());
    let mut error = use_signal(|| None::<String>);
    let nav = navigator();

    let onsubmit = move |evt: FormEvent| {
        evt.prevent_default();
        
        spawn(async move {
            let form = serde_json::json!({
                "username": username(),
                "password": password()
            });

            match Request::post(&format!("{}/login", API_BASE))
                .json(&form)
                .unwrap()
                .send()
                .await
            {
                Ok(resp) => {
                    if resp.status() == 200 {
                        if let Ok(data) = resp.json::<serde_json::Value>().await {
                            if let Some(session) = data["session_id"].as_str() {
                                *SESSION_TOKEN.write() = Some(session.to_string());
                                nav.push(Route::Dashboard {});
                            }
                        }
                    } else {
                        error.set(Some("Invalid credentials".to_string()));
                    }
                }
                Err(e) => {
                    error.set(Some(format!("Error: {}", e)));
                }
            }
        });
    };

    rsx! {
        div { class: "admin-container",
            div { class: "login-box",
                h1 { "Admin" }
                form { onsubmit: onsubmit,
                    input {
                        r#type: "text",
                        placeholder: "Username",
                        value: "{username}",
                        oninput: move |e| username.set(e.value())
                    }
                    input {
                        r#type: "password",
                        placeholder: "Password",
                        value: "{password}",
                        oninput: move |e| password.set(e.value())
                    }
                    if let Some(err) = error() {
                        p { class: "error-message", "{err}" }
                    }
                    button { r#type: "submit", "Login" }
                }
            }
        }
    }
}
