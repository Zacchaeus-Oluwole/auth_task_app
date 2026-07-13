use dioxus::prelude::*;
use dioxus_router::{Link, navigator};

use crate::libs::api::ApiClient;
use crate::libs::models::LoginRequest;
use crate::libs::session::{self, Session};
use crate::Route;

#[component]
pub fn Login() -> Element {
    let client = use_context::<ApiClient>();
    let mut session = use_context::<Signal<Option<Session>>>();
    let nav = navigator();

    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut loading = use_signal(|| false);

    let submit = use_callback(move |_: ()| {
        let client = client.clone();
        let email_val = email.read().trim().to_string();
        let password_val = password.read().clone();

        error.set(None);
        if email_val.is_empty() || password_val.is_empty() {
            error.set(Some("Please enter your email and password.".into()));
            return;
        }

        loading.set(true);
        spawn(async move {
            let req = LoginRequest {
                email: email_val.clone(),
                password: password_val,
            };
            match client.login(&req).await {
                Ok(resp) => {
                    let s = Session::from_auth(resp, email_val);
                    session::save_session(&s);
                    session.set(Some(s));
                    nav.replace(Route::TasksList {});
                }
                Err(e) => error.set(Some(e.message)),
            }
            loading.set(false);
        });
    });

    rsx! {
        div { class: "auth-wrap",
            div { class: "auth-card",
                h1 { class: "auth-title", "Welcome back" }
                p { class: "auth-sub", "Log in to manage your tasks." }

                if let Some(err) = error() {
                    div { class: "alert alert-error", "{err}" }
                }

                label { class: "field-label", "Email" }
                input {
                    class: "input",
                    r#type: "email",
                    autocomplete: "email",
                    placeholder: "you@example.com",
                    value: "{email}",
                    oninput: move |e| email.set(e.value()),
                }

                label { class: "field-label", "Password" }
                input {
                    class: "input",
                    r#type: "password",
                    autocomplete: "current-password",
                    placeholder: "••••••••",
                    value: "{password}",
                    oninput: move |e| password.set(e.value()),
                    onkeydown: move |e| if e.key().to_string() == "Enter" { submit.call(()); },
                }

                button {
                    class: "btn btn-primary btn-block",
                    disabled: loading(),
                    onclick: move |_| submit.call(()),
                    if loading() { "Logging in…" } else { "Log in" }
                }

                p { class: "auth-alt",
                    "New here? "
                    Link { to: Route::Register {}, "Create an account" }
                }
            }
        }
    }
}
