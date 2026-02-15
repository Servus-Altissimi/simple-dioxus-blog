#![allow(non_snake_case)]
use dioxus::prelude::*;

mod icons;
mod components;

use components::*;

const STYLE_CSS: Asset = asset!("assets/css/style.css");
const ADMIN_CSS: Asset = asset!("assets/css/admin.css");
const API_BASE: &str = "http://localhost:6602/api";

static SESSION_TOKEN: GlobalSignal<Option<String>> = Signal::global(|| None);

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Stylesheet { href: STYLE_CSS }
        document::Stylesheet { href: ADMIN_CSS }
        Router::<Route> {}
    }
}

#[derive(Clone, Routable, Debug, PartialEq)]
enum Route {
    #[route("/")]
    Login {},
    #[route("/dashboard")]
    Dashboard {},
    #[route("/new")]
    NewPost {},
    #[route("/edit/:id")]
    EditPost { id: String },
}
