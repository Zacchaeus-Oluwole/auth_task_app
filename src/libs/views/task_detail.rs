use dioxus::prelude::*;
use uuid::Uuid;
use dioxus_router::{Link, navigator};

use crate::libs::api::{ApiClient, ApiError};
use crate::libs::components::task_card::status_display;
use crate::libs::models::UpdateTask;
use crate::libs::session::Session;
use crate::Route;

#[component]
pub fn TaskDetail(id: Uuid) -> Element {
    let client = use_context::<ApiClient>();
    let session = use_context::<Signal<Option<Session>>>();
    let nav = navigator();

    let mut task_res = use_resource({
        let client = client.clone();
        move || {
            let client = client.clone();
            let token = session.read().as_ref().map(|s| s.token.clone());
            async move {
                let token = token.ok_or_else(|| ApiError::new("Not authenticated"))?;
                client.get_task(&token, id).await
            }
        }
    });

    // Editable fields.
    let mut title = use_signal(String::new);
    let mut desc = use_signal(String::new);
    let mut status = use_signal(|| "todo".to_string());
    let mut save_error = use_signal(|| None::<String>);
    let mut saving = use_signal(|| false);
    let mut saved = use_signal(|| false);

    // Populate the form once the task has loaded (and after a successful save).
    use_effect(move || {
        if let Some(Ok(task)) = &*task_res.read() {
            title.set(task.title.clone());
            desc.set(task.description.clone().unwrap_or_default());
            status.set(task.status.clone());
        }
    });

    let handle_save = {
        let client = client.clone();
        use_callback(move |_: ()| {
            let client = client.clone();
            let new_title = title.read().trim().to_string();
            if new_title.is_empty() {
                save_error.set(Some("Title cannot be empty.".into()));
                return;
            }
            let new_desc = desc.read().clone();
            let new_status = status.read().clone();
            let Some(token) = session.read().as_ref().map(|s| s.token.clone()) else {
                save_error.set(Some("Your session has expired. Please log in again.".into()));
                return;
            };

            save_error.set(None);
            saved.set(false);
            saving.set(true);
            spawn(async move {
                let req = UpdateTask {
                    title: Some(new_title),
                    description: Some(new_desc),
                    status: Some(new_status),
                };
                match client.update_task(&token, id, &req).await {
                    Ok(_) => {
                        saved.set(true);
                        task_res.restart();
                    }
                    Err(e) => save_error.set(Some(e.message)),
                }
                saving.set(false);
            });
        })
    };

    let handle_delete = {
        let client = client.clone();
        use_callback(move |_: ()| {
            let client = client.clone();
            let Some(token) = session.read().as_ref().map(|s| s.token.clone()) else {
                return;
            };
            spawn(async move {
                match client.delete_task(&token, id).await {
                    Ok(_) => {
                        nav.replace(Route::TasksList {});
                    }
                    Err(e) => save_error.set(Some(e.message)),
                }
            });
        })
    };

    rsx! {
        div { class: "stack",
            Link { class: "back-link", to: Route::TasksList {}, "← Back to tasks" }

            {match &*task_res.read_unchecked() {
                None => rsx! { div { class: "muted", "Loading task…" } },
                Some(Err(e)) => rsx! { div { class: "alert alert-error", "{e.message}" } },
                Some(Ok(task)) => {
                    let (label, badge_class) = status_display(&task.status);
                    let created = task.created_at.format("%Y-%m-%d %H:%M").to_string();
                    let updated = task.updated_at.format("%Y-%m-%d %H:%M").to_string();
                    rsx! {
                        section { class: "card",
                            div { class: "detail-head",
                                h2 { class: "section-title", "Edit task" }
                                span { class: "badge {badge_class}", "{label}" }
                            }

                            if let Some(err) = save_error() {
                                div { class: "alert alert-error", "{err}" }
                            }
                            if saved() {
                                div { class: "alert alert-success", "Saved." }
                            }

                            label { class: "field-label", "Title" }
                            input {
                                class: "input",
                                value: "{title}",
                                oninput: move |e| title.set(e.value()),
                            }

                            label { class: "field-label", "Description" }
                            textarea {
                                class: "input textarea",
                                value: "{desc}",
                                oninput: move |e| desc.set(e.value()),
                            }

                            label { class: "field-label", "Status" }
                            select {
                                class: "input select",
                                value: "{status}",
                                onchange: move |e| status.set(e.value()),
                                option { value: "todo", "To do" }
                                option { value: "in_progress", "In progress" }
                                option { value: "done", "Done" }
                            }

                            div { class: "detail-meta muted",
                                "Created {created} · Updated {updated}"
                            }

                            div { class: "detail-actions",
                                button {
                                    class: "btn btn-primary",
                                    disabled: saving(),
                                    onclick: move |_| handle_save.call(()),
                                    if saving() { "Saving…" } else { "Save changes" }
                                }
                                button {
                                    class: "btn btn-danger",
                                    onclick: move |_| handle_delete.call(()),
                                    "Delete task"
                                }
                            }
                        }
                    }
                }
            }}
        }
    }
}
