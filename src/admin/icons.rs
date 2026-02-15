#![allow(unused)]
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub struct IconProps {
    pub width: Option<&'static str>,
    pub height: Option<&'static str>,
    pub class: Option<&'static str>,
}

impl Default for IconProps {
    fn default() -> Self {
        Self {
            width: Some("20"),
            height: Some("20"),
            class: None,
        }
    }
}

pub fn bold_icon(props: IconProps) -> Element {
    let w = props.width.unwrap_or("20");
    let h = props.height.unwrap_or("20");
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{w}",
            height: "{h}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: props.class,
            path { d: "M6 4h8a4 4 0 0 1 4 4 4 4 0 0 1-4 4H6z" }
            path { d: "M6 12h9a4 4 0 0 1 4 4 4 4 0 0 1-4 4H6z" }
        }
    }
}

pub fn italic_icon(props: IconProps) -> Element {
    let w = props.width.unwrap_or("20");
    let h = props.height.unwrap_or("20");
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{w}",
            height: "{h}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: props.class,
            line { x1: "19", y1: "4", x2: "10", y2: "4" }
            line { x1: "14", y1: "20", x2: "5", y2: "20" }
            line { x1: "15", y1: "4", x2: "9", y2: "20" }
        }
    }
}

pub fn heading_icon(props: IconProps) -> Element {
    let w = props.width.unwrap_or("20");
    let h = props.height.unwrap_or("20");
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{w}",
            height: "{h}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: props.class,
            path { d: "M6 12h12" }
            path { d: "M6 20V4" }
            path { d: "M18 20V4" }
        }
    }
}

pub fn list_ordered_icon(props: IconProps) -> Element {
    let w = props.width.unwrap_or("20");
    let h = props.height.unwrap_or("20");
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{w}",
            height: "{h}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: props.class,
            line { x1: "10", y1: "6", x2: "21", y2: "6" }
            line { x1: "10", y1: "12", x2: "21", y2: "12" }
            line { x1: "10", y1: "18", x2: "21", y2: "18" }
            path { d: "M4 6h1v4" }
            path { d: "M4 10h2" }
            path { d: "M6 18H4c0-1 2-2 2-3s-1-1.5-2-1" }
        }
    }
}

pub fn list_icon(props: IconProps) -> Element {
    let w = props.width.unwrap_or("20");
    let h = props.height.unwrap_or("20");
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{w}",
            height: "{h}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: props.class,
            line { x1: "8", y1: "6", x2: "21", y2: "6" }
            line { x1: "8", y1: "12", x2: "21", y2: "12" }
            line { x1: "8", y1: "18", x2: "21", y2: "18" }
            line { x1: "3", y1: "6", x2: "3.01", y2: "6" }
            line { x1: "3", y1: "12", x2: "3.01", y2: "12" }
            line { x1: "3", y1: "18", x2: "3.01", y2: "18" }
        }
    }
}

pub fn link_icon(props: IconProps) -> Element {
    let w = props.width.unwrap_or("20");
    let h = props.height.unwrap_or("20");
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{w}",
            height: "{h}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: props.class,
            path { d: "M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71" }
            path { d: "M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71" }
        }
    }
}

pub fn code_icon(props: IconProps) -> Element {
    let w = props.width.unwrap_or("20");
    let h = props.height.unwrap_or("20");
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{w}",
            height: "{h}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: props.class,
            polyline { points: "16 18 22 12 16 6" }
            polyline { points: "8 6 2 12 8 18" }
        }
    }
}

pub fn quote_icon(props: IconProps) -> Element {
    let w = props.width.unwrap_or("20");
    let h = props.height.unwrap_or("20");
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{w}",
            height: "{h}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: props.class,
            path { d: "M3 21c3 0 7-1 7-8V5c0-1.25-.756-2.017-2-2H4c-1.25 0-2 .75-2 1.972V11c0 1.25.75 2 2 2 1 0 1 0 1 1v1c0 1-1 2-2 2s-1 .008-1 1.031V20c0 1 0 1 1 1z" }
            path { d: "M15 21c3 0 7-1 7-8V5c0-1.25-.757-2.017-2-2h-4c-1.25 0-2 .75-2 1.972V11c0 1.25.75 2 2 2h.75c0 2.25.25 4-2.75 4v3c0 1 0 1 1 1z" }
        }
    }
}

pub fn image_icon(props: IconProps) -> Element {
    let w = props.width.unwrap_or("20");
    let h = props.height.unwrap_or("20");
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{w}",
            height: "{h}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: props.class,
            rect { x: "3", y: "3", width: "18", height: "18", rx: "2", ry: "2" }
            circle { cx: "9", cy: "9", r: "2" }
            path { d: "m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21" }
        }
    }
}

pub fn align_left_icon(props: IconProps) -> Element {
    let w = props.width.unwrap_or("20");
    let h = props.height.unwrap_or("20");
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{w}",
            height: "{h}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: props.class,
            line { x1: "21", y1: "6", x2: "3", y2: "6" }
            line { x1: "15", y1: "12", x2: "3", y2: "12" }
            line { x1: "17", y1: "18", x2: "3", y2: "18" }
        }
    }
}

pub fn align_center_icon(props: IconProps) -> Element {
    let w = props.width.unwrap_or("20");
    let h = props.height.unwrap_or("20");
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{w}",
            height: "{h}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: props.class,
            line { x1: "21", y1: "6", x2: "3", y2: "6" }
            line { x1: "17", y1: "12", x2: "7", y2: "12" }
            line { x1: "19", y1: "18", x2: "5", y2: "18" }
        }
    }
}
