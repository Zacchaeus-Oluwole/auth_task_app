use dioxus::prelude::*;
use uuid::Uuid;

use crate::libs::api::{ApiClient, ApiError};
use crate::libs::components::task_card::TaskCard;
use crate::libs::models::CreateTask;
use crate::libs::session::Session;

#[component]
pub fn TasksList() -> Element {
    let client = use_context::<ApiClient>();
    let session = use_context::<Signal<Option<Session>>>();

    // Create-form state.
    let mut new_title = use_signal(String::new);
    let mut new_desc = use_signal(String::new);
    let mut new_status = use_signal(|| "todo".to_string());
    let mut form_error = use_signal(|| None::<String>);
    let mut creating = use_signal(|| false);

    // Load the task list. Re-runs automatically if the session changes, and can
    // be refreshed manually with `tasks.restart()`.
    let mut tasks = use_resource({
        let client = client.clone();
        move || {
            let client = client.clone();
            let token = session.read().as_ref().map(|s| s.token.clone());
            async move {
                let token = token.ok_or_else(|| ApiError::new("Not authenticated"))?;
                client.list_tasks(&token).await
            }
        }
    });

    let handle_create = {
        let client = client.clone();
        use_callback(move |_: ()| {
            let client = client.clone();
            let title = new_title.read().trim().to_string();
            let desc = new_desc.read().trim().to_string();
            let status = new_status.read().clone();

            form_error.set(None);
            if title.is_empty() {
                form_error.set(Some("Please enter a title.".into()));
                return;
            }
            let Some(token) = session.read().as_ref().map(|s| s.token.clone()) else {
                form_error.set(Some("Your session has expired. Please log in again.".into()));
                return;
            };

            creating.set(true);
            spawn(async move {
                let req = CreateTask {
                    title,
                    description: (!desc.is_empty()).then_some(desc),
                    status: Some(status),
                };
                match client.create_task(&token, &req).await {
                    Ok(_) => {
                        new_title.set(String::new());
                        new_desc.set(String::new());
                        new_status.set("todo".to_string());
                        tasks.restart();
                    }
                    Err(e) => form_error.set(Some(e.message)),
                }
                creating.set(false);
            });
        })
    };

    let handle_delete = {
        let client = client.clone();
        use_callback(move |id: Uuid| {
            let client = client.clone();
            let token = session.read().as_ref().map(|s| s.token.clone());
            spawn(async move {
                if let Some(token) = token {
                    let _ = client.delete_task(&token, id).await;
                    tasks.restart();
                }
            });
        })
    };

    rsx! {
        div { class: "stack",
            section { class: "card create-card",
                h2 { class: "section-title", "Add a task" }

                if let Some(err) = form_error() {
                    div { class: "alert alert-error", "{err}" }
                }

                input {
                    class: "input",
                    placeholder: "What needs doing?",
                    value: "{new_title}",
                    oninput: move |e| new_title.set(e.value()),
                    onkeydown: move |e| if e.key().to_string() == "Enter" { handle_create.call(()); },
                }
                textarea {
                    class: "input textarea",
                    placeholder: "Add more detail (optional)",
                    value: "{new_desc}",
                    oninput: move |e| new_desc.set(e.value()),
                }
                div { class: "form-actions",
                    select {
                        class: "input select",
                        value: "{new_status}",
                        onchange: move |e| new_status.set(e.value()),
                        option { value: "todo", "To do" }
                        option { value: "in_progress", "In progress" }
                        option { value: "done", "Done" }
                    }
                    button {
                        class: "btn btn-primary",
                        disabled: creating(),
                        onclick: move |_| handle_create.call(()),
                        if creating() { "Adding…" } else { "Add task" }
                    }
                }
            }

            section { class: "list-section",
                div { class: "list-head",
                    h2 { class: "section-title", "Your tasks" }
                    button {
                        class: "btn btn-ghost btn-small",
                        onclick: move |_| tasks.restart(),
                        "Refresh"
                    }
                }

                {match &*tasks.read_unchecked() {
                    None => rsx! { div { class: "muted", "Loading tasks…" } },
                    Some(Err(e)) => rsx! {
                        div { class: "alert alert-error", "Couldn't load tasks: {e.message}" }
                    },
                    Some(Ok(list)) if list.is_empty() => rsx! {
                        div { class: "empty-state",
                            p { "No tasks yet." }
                            p { class: "muted", "Add your first task using the form above." }
                        }
                    },
                    Some(Ok(list)) => rsx! {
                        div { class: "task-grid",
                            for task in list.iter() {
                                TaskCard {
                                    key: "{task.id}",
                                    task: task.clone(),
                                    on_delete: move |id| handle_delete.call(id),
                                }
                            }
                        }
                    },
                }}
            }
        }
    }
}
