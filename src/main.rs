mod api;
mod routes;
mod views;

#[cfg(test)]
mod api_tests;

use dioxus::prelude::*;
use dioxus_router::Router;

fn main() {
    launch(App);
}

fn App() -> Element {
    rsx! {
        Router::<routes::Route> {}
    }
}
