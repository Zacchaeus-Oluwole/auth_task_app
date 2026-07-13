use dioxus::prelude::*;
use dioxus_router::{Link, navigator};

use crate::libs::session::{self, Session};
use crate::Route;

#[component]
pub fn NavBar() -> Element {
    let mut session = use_context::<Signal<Option<Session>>>();
    let nav = navigator();

    let email = session
        .read()
        .as_ref()
        .map(|s| s.email.clone())
        .unwrap_or_default();

    rsx! {
        header { class: "navbar",
            div { class: "navbar-inner",
                Link { class: "brand", to: Route::TasksList {},
                    span { class: "brand-mark", "✓" }
                    span { "TaskFlow" }
                }
                div { class: "navbar-right",
                    if !email.is_empty() {
                        span { class: "user-chip", "{email}" }
                    }
                    button {
                        class: "btn btn-ghost btn-small",
                        onclick: move |_| {
                            session.set(None);
                            session::clear_session();
                            nav.replace(Route::Login {});
                        },
                        "Log out"
                    }
                }
            }
        }
    }
}
