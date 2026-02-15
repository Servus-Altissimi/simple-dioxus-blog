use dioxus::prelude::*;
use crate::icons::*;
use super::editor_utils::{insert_at_cursor, handle_smart_enter};

#[component]
pub fn ImageDialog(
    show: Signal<bool>,
    on_insert: EventHandler<String>,
) -> Element {
    let mut image_url = use_signal(|| String::new());

    let insert = move |_| {
        let url = image_url();
        if !url.is_empty() {
            on_insert.call(url);
            show.set(false);
            image_url.set(String::new());
        }
    };

    if !show() {
        return rsx! {};
    }

    rsx! {
        div { class: "modal-overlay",
            onclick: move |_| show.set(false),
            div { class: "modal-content",
                onclick: move |e: Event<MouseData>| {
                    e.stop_propagation();
                },
                h3 { "Insert Image" }
                
                div { class: "image-url-section",
                    label { "Image URL:" }
                    input {
                        r#type: "text",
                        placeholder: "https://example.com/image.jpg",
                        value: "{image_url}",
                        oninput: move |e| image_url.set(e.value()),
                        autofocus: true
                    }
                    p { class: "hint", "Enter the full URL of the image" }
                    
                    if !image_url().is_empty() {
                        div { class: "image-preview",
                            img { src: "{image_url()}", alt: "Preview" }
                        }
                    }
                }

                div { class: "modal-actions",
                    button {
                        class: "btn",
                        onclick: insert,
                        disabled: image_url().is_empty(),
                        "Insert"
                    }
                    button {
                        class: "btn btn-secondary",
                        onclick: move |_| {
                            show.set(false);
                            image_url.set(String::new());
                        },
                        "Cancel"
                    }
                }
            }
        }
    }
}

pub fn handle_editor_keydown(
    evt: &Event<KeyboardData>,
    content_signal: Signal<String>,
) {
    let key_data = evt.data();
     
    if key_data.modifiers().ctrl() || key_data.modifiers().meta() {
        match key_data.key() {
            Key::Character(ref s) if s == "b" => {
                evt.prevent_default();
                insert_at_cursor(content_signal, "<strong>", "</strong>");
            }
            Key::Character(ref s) if s == "i" => {
                evt.prevent_default();
                insert_at_cursor(content_signal, "<em>", "</em>");
            }
            Key::Character(ref s) if s == "k" => {
                evt.prevent_default();
                insert_at_cursor(content_signal, "<a href=\"\">", "</a>");
            }
            Key::Character(ref s) if s == "e" => {
                evt.prevent_default();
                insert_at_cursor(content_signal, "<code>", "</code>");
            }
            _ => {}
        }
    } else if matches!(key_data.key(), Key::Enter) && !key_data.modifiers().shift() {
        evt.prevent_default();
        handle_smart_enter(content_signal);
    }
}

#[component]
pub fn EditorToolbar(content_signal: Signal<String>) -> Element {
    let mut show_image_dialog = use_signal(|| false);

    let mut insert_block = move |text: &str| {
        let current = content_signal();
        let new_content = if current.is_empty() {
            text.to_string()
        } else if current.ends_with("\n") {
            format!("{}{}", current, text)
        } else {
            format!("{}\n\n{}", current, text)
        };
        content_signal.set(new_content);
    };

    rsx! {
        ImageDialog {
            show: show_image_dialog,
            on_insert: move |url: String| {
                insert_block(&format!("<img src=\"{}\" alt=\"\" style=\"max-width: 100%; height: auto;\">", url));
            }
        }

        div { class: "editor-toolbar",
            div { class: "toolbar-group",
                button {
                    r#type: "button",
                    class: "toolbar-btn",
                    title: "Bold (Ctrl+B)",
                    onclick: move |_| insert_at_cursor(content_signal, "<strong>", "</strong>"),
                    {bold_icon(IconProps::default())}
                }
                button {
                    r#type: "button",
                    class: "toolbar-btn",
                    title: "Italic (Ctrl+I)",
                    onclick: move |_| insert_at_cursor(content_signal, "<em>", "</em>"),
                    {italic_icon(IconProps::default())}
                }
            }

            div { class: "toolbar-group",
                button {
                    r#type: "button",
                    class: "toolbar-btn",
                    title: "Heading 2",
                    onclick: move |_| insert_at_cursor(content_signal, "<h2>", "</h2>"),
                    {heading_icon(IconProps::default())}
                    span { "H2" }
                }
                button {
                    r#type: "button",
                    class: "toolbar-btn",
                    title: "Heading 3",
                    onclick: move |_| insert_at_cursor(content_signal, "<h3>", "</h3>"),
                    {heading_icon(IconProps::default())}
                    span { "H3" }
                }
            }

            div { class: "toolbar-group",
                button {
                    r#type: "button",
                    class: "toolbar-btn",
                    title: "Paragraph",
                    onclick: move |_| insert_at_cursor(content_signal, "<p>", "</p>"),
                    {align_left_icon(IconProps::default())}
                    span { "P" }
                }
            }

            div { class: "toolbar-group",
                button {
                    r#type: "button",
                    class: "toolbar-btn",
                    title: "Unordered List",
                    onclick: move |_| insert_block("<ul>\n  <li>Item 1</li>\n  <li>Item 2</li>\n</ul>"),
                    {list_icon(IconProps::default())}
                }
                button {
                    r#type: "button",
                    class: "toolbar-btn",
                    title: "Ordered List",
                    onclick: move |_| insert_block("<ol>\n  <li>Item 1</li>\n  <li>Item 2</li>\n</ol>"),
                    {list_ordered_icon(IconProps::default())}
                }
            }

            div { class: "toolbar-group",
                button {
                    r#type: "button",
                    class: "toolbar-btn",
                    title: "Link (Ctrl+K)",
                    onclick: move |_| insert_at_cursor(content_signal, "<a href=\"\">", "</a>"),
                    {link_icon(IconProps::default())}
                }
                button {
                    r#type: "button",
                    class: "toolbar-btn toolbar-btn-primary",
                    title: "Insert Image",
                    onclick: move |_| show_image_dialog.set(true),
                    {image_icon(IconProps::default())}
                    span { "Image" }
                }
            }

            div { class: "toolbar-group",
                button {
                    r#type: "button",
                    class: "toolbar-btn",
                    title: "Code (Ctrl+E)",
                    onclick: move |_| insert_at_cursor(content_signal, "<code>", "</code>"),
                    {code_icon(IconProps::default())}
                }
                button {
                    r#type: "button",
                    class: "toolbar-btn",
                    title: "Blockquote",
                    onclick: move |_| insert_block("<blockquote>\n  Quote text\n</blockquote>"),
                    {quote_icon(IconProps::default())}
                }
            }
        }
        
    
      
     
    }
}
