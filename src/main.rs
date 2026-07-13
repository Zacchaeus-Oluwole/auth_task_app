//! TaskFlow — a cross-platform (web / desktop / mobile) Dioxus client
//! for the Axum auth + tasks API.
mod libs;

use dioxus::prelude::*;
use dioxus_router::{Link, Outlet, Routable, Router, navigator};
use uuid::Uuid;

use libs::api::ApiClient;
use libs::components::navbar::NavBar;
use libs::session::Session;
use libs::views::{login::Login, register::Register, task_detail::TaskDetail, tasks::TasksList};

/// Base URL of the Axum backend. Change this to wherever your API runs.
///
/// * Desktop/mobile use a native HTTP client, so any reachable host works.
/// * On the web this is a cross-origin call; the sample backend already enables
///   permissive CORS, so `http://localhost:3000` works out of the box in dev.
const API_BASE_URL: &str = "http://localhost:3000";

fn main() {
    dioxus::launch(App);
}

#[derive(Routable, Clone, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(RootLayout)]
        #[route("/login")]
        Login {},
        #[route("/register")]
        Register {},

        // Everything under AuthLayout requires a logged-in session.
        #[layout(AuthLayout)]
            #[route("/")]
            TasksList {},
            #[route("/tasks/:id")]
            TaskDetail { id: Uuid },
        #[end_layout]

        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
    // RootLayout has no closing `#[end_layout]`: an unclosed layout simply
    // wraps every remaining variant, which is what we want here.
}

#[component]
fn App() -> Element {
    // App-wide state provided via context:
    //   * the HTTP client
    //   * the reactive auth session (restored from storage on startup)
    use_context_provider(|| ApiClient::new(API_BASE_URL));
    use_context_provider(|| Signal::new(libs::session::load_session()));

    rsx! {
        document::Title { "TaskFlow" }
        document::Stylesheet { href: asset!("/assets/main.css") }
        Router::<Route> {}
    }
}

/// Outer shell rendered on every page.
#[component]
fn RootLayout() -> Element {
    rsx! {
        div { class: "app-root", Outlet::<Route> {} }
    }
}

/// Guards its child routes: if there's no session, redirect to /login.
#[component]
fn AuthLayout() -> Element {
    let session = use_context::<Signal<Option<Session>>>();
    let nav = navigator();

    use_effect(move || {
        if session.read().is_none() {
            nav.replace(Route::Login {});
        }
    });

    if session.read().is_none() {
        return rsx! {
            div { class: "container center",
                p { class: "muted", "Redirecting to login…" }
            }
        };
    }

    rsx! {
        NavBar {}
        main { class: "container", Outlet::<Route> {} }
    }
}

#[component]
fn NotFound(segments: Vec<String>) -> Element {
    let path = segments.join("/");
    rsx! {
        div { class: "container center",
            h1 { "404" }
            p { class: "muted", "The page \"/{path}\" doesn't exist." }
            Link { class: "btn btn-primary", to: Route::TasksList {}, "Go home" }
        }
    }
}