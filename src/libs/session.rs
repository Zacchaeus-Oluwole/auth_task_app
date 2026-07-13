//! The authenticated session and its cross-platform persistence.
//!
//! * Web (wasm): stored in `localStorage`.
//! * Desktop / mobile: stored as a JSON file in the OS config directory.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::libs::models::AuthResponse;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub token: String,
    pub user_id: Uuid,
    pub role: String,
    /// The email the user logged in with (the API doesn't return it, so we keep it here).
    pub email: String,
}

impl Session {
    pub fn from_auth(auth: AuthResponse, email: String) -> Self {
        Self {
            token: auth.token,
            user_id: auth.user_id,
            role: auth.role,
            email,
        }
    }
}

const STORAGE_KEY: &str = "auth_task_app.session";

pub fn load_session() -> Option<Session> {
    storage_impl::load()
}

pub fn save_session(session: &Session) {
    storage_impl::save(session);
}

pub fn clear_session() {
    storage_impl::clear();
}

// ---------------------------------------------------------------------------
// Web implementation (localStorage)
// ---------------------------------------------------------------------------
#[cfg(target_arch = "wasm32")]
mod storage_impl {
    use super::{Session, STORAGE_KEY};

    fn local_storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    pub fn load() -> Option<Session> {
        let raw = local_storage()?.get_item(STORAGE_KEY).ok().flatten()?;
        serde_json::from_str(&raw).ok()
    }

    pub fn save(session: &Session) {
        if let (Some(store), Ok(raw)) = (local_storage(), serde_json::to_string(session)) {
            let _ = store.set_item(STORAGE_KEY, &raw);
        }
    }

    pub fn clear() {
        if let Some(store) = local_storage() {
            let _ = store.remove_item(STORAGE_KEY);
        }
    }
}

// ---------------------------------------------------------------------------
// Native implementation (config-dir JSON file)
// ---------------------------------------------------------------------------
#[cfg(not(target_arch = "wasm32"))]
mod storage_impl {
    use super::Session;
    use std::path::PathBuf;

    fn file_path() -> Option<PathBuf> {
        let mut dir = dirs::config_dir()?;
        dir.push("auth_task_app");
        std::fs::create_dir_all(&dir).ok()?;
        dir.push("session.json");
        Some(dir)
    }

    pub fn load() -> Option<Session> {
        let raw = std::fs::read_to_string(file_path()?).ok()?;
        serde_json::from_str(&raw).ok()
    }

    pub fn save(session: &Session) {
        if let (Some(path), Ok(raw)) = (file_path(), serde_json::to_string(session)) {
            let _ = std::fs::write(path, raw);
        }
    }

    pub fn clear() {
        if let Some(path) = file_path() {
            let _ = std::fs::remove_file(path);
        }
    }
}
