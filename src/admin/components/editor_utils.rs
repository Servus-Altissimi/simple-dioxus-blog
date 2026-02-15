use dioxus::prelude::*;
use web_sys::wasm_bindgen::JsCast;

fn get_content_textarea() -> Option<web_sys::HtmlTextAreaElement> {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.query_selector("textarea[name='content']").ok())
        .flatten()
        .and_then(|e| e.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
}

pub fn insert_at_cursor(
    mut content_signal: Signal<String>,
    before: &str,
    after: &str,
) {
    if let Some(textarea) = get_content_textarea() {
        let start = textarea.selection_start().unwrap_or(None).unwrap_or(0) as usize;
        let end = textarea.selection_end().unwrap_or(None).unwrap_or(0) as usize;
        let current = content_signal();
        
        let selected = if end > start {
            &current[start..end]
        } else {
            ""
        };
        
        let new_content = format!(
            "{}{}{}{}{}",
            &current[..start],
            before,
            selected,
            after,
            &current[end..]
        );
        
        content_signal.set(new_content);
        
        let new_pos = (start + before.len() + selected.len()) as u32;
        let _ = textarea.set_selection_range(new_pos, new_pos);
        let _ = textarea.focus();
    }
}

pub fn handle_smart_enter(mut content_signal: Signal<String>) {
    if let Some(textarea) = get_content_textarea() {
        let start = textarea.selection_start().unwrap_or(None).unwrap_or(0) as usize;
        let current = content_signal();
        
        let before_cursor = &current[..start];
        let after_cursor = &current[start..];
        
       
        let in_tag = before_cursor.rfind('<').map(|open_pos| {
            before_cursor[open_pos..].find('>').is_none()
        }).unwrap_or(false);
        
        if in_tag {
          
            let new_content = format!("{}\n{}", before_cursor, after_cursor);
            content_signal.set(new_content);
            let new_pos = (start + 1) as u32;
            let _ = textarea.set_selection_range(new_pos, new_pos);
        } else { 
            let needs_opening = !before_cursor.trim_end().ends_with('>') && !before_cursor.is_empty();
            let needs_closing = !after_cursor.trim_start().starts_with('<') && !after_cursor.is_empty();
            
            let (prefix, suffix, offset) = if needs_opening && needs_closing {
                ("</p>\n\n<p>", "", 9)
            } else if needs_opening {
                ("</p>\n\n<p>", "", 9)
            } else if needs_closing {
                ("<p>", "</p>", 3)
            } else {
                ("</p>\n\n<p>", "", 9)
            };
            
            let new_content = format!("{}{}{}{}", before_cursor, prefix, suffix, after_cursor);
            content_signal.set(new_content);
            let new_pos = (start + offset) as u32;
            let _ = textarea.set_selection_range(new_pos, new_pos);
        }
    }
}
