use dioxus::prelude::*;
use dioxus_router::{Link, navigator};

use crate::libs::api::ApiClient;
use crate::libs::models::RegisterRequest;
use crate::libs::session::{self, Session};
use crate::Route;

#[component]
pub fn Register() -> Element {
    let client = use_context::<ApiClient>();
    let mut session = use_context::<Signal<Option<Session>>>();
    let nav = navigator();

    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut confirm = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut loading = use_signal(|| false);

    let submit = use_callback(move |_: ()| {
        let client = client.clone();
        let email_val = email.read().trim().to_string();
        let password_val = password.read().clone();
        let confirm_val = confirm.read().clone();

        error.set(None);
        if email_val.is_empty() {
            error.set(Some("Email is required.".into()));
            return;
        }
        if password_val.len() < 8 {
            error.set(Some("Password must be at least 8 characters.".into()));
            return;
        }
        if password_val != confirm_val {
            error.set(Some("Passwords do not match.".into()));
            return;
        }

        loading.set(true);
        spawn(async move {
            let req = RegisterRequest {
                email: email_val.clone(),
                password: password_val,
            };
            match client.register(&req).await {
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
                h1 { class: "auth-title", "Create your account" }
                p { class: "auth-sub", "Sign up to start tracking tasks." }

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
                    autocomplete: "new-password",
                    placeholder: "At least 8 characters",
                    value: "{password}",
                    oninput: move |e| password.set(e.value()),
                }

                label { class: "field-label", "Confirm password" }
                input {
                    class: "input",
                    r#type: "password",
                    autocomplete: "new-password",
                    placeholder: "Re-enter your password",
                    value: "{confirm}",
                    oninput: move |e| confirm.set(e.value()),
                    onkeydown: move |e| if e.key().to_string() == "Enter" { submit.call(()); },
                }

                button {
                    class: "btn btn-primary btn-block",
                    disabled: loading(),
                    onclick: move |_| submit.call(()),
                    if loading() { "Creating account…" } else { "Create account" }
                }

                p { class: "auth-alt",
                    "Already have an account? "
                    Link { to: Route::Login {}, "Log in" }
                }
            }
        }
    }
}
