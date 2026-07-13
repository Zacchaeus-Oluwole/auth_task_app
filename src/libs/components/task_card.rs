use dioxus::prelude::*;
use dioxus_router::Link;
use uuid::Uuid;

use crate::libs::models::Task;
use crate::Route;

/// Maps a raw status string to a human label and a badge CSS class.
pub fn status_display(status: &str) -> (String, &'static str) {
    match status {
        "todo" => ("To do".to_string(), "badge-todo"),
        "in_progress" => ("In progress".to_string(), "badge-progress"),
        "done" => ("Done".to_string(), "badge-done"),
        other => (other.to_string(), "badge-todo"),
    }
}

#[component]
pub fn TaskCard(task: Task, on_delete: EventHandler<Uuid>) -> Element {
    let (label, badge_class) = status_display(&task.status);
    let id = task.id;
    let description = task.description.clone().unwrap_or_default();

    rsx! {
        div { class: "task-card",
            div { class: "task-card-body",
                div { class: "task-card-head",
                    Link { class: "task-title", to: Route::TaskDetail { id }, "{task.title}" }
                    span { class: "badge {badge_class}", "{label}" }
                }
                if !description.trim().is_empty() {
                    p { class: "task-desc", "{description}" }
                }
            }
            div { class: "task-card-actions",
                Link { class: "btn btn-small btn-ghost", to: Route::TaskDetail { id }, "Edit" }
                button {
                    class: "btn btn-small btn-danger",
                    onclick: move |_| on_delete.call(id),
                    "Delete"
                }
            }
        }
    }
}
