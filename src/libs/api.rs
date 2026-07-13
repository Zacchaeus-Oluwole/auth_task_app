//! HTTP client for the Axum backend.
//!
//! One `ApiClient` is created in `App` and shared through context. It works on
//! every platform: on the web reqwest uses the browser `fetch` API, on native
//! it uses a real HTTP stack (so there is no CORS to worry about there).

use reqwest::{Client, Response, StatusCode};
use serde::Deserialize;
use uuid::Uuid;

use crate::libs::models::{AuthResponse, CreateTask, LoginRequest, RegisterRequest, Task, UpdateTask};

/// A normalized error the UI can display directly.
#[derive(Debug, Clone, PartialEq)]
pub struct ApiError {
    pub message: String,
    pub code: Option<String>,
    pub status: Option<u16>,
}

impl ApiError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: None,
            status: None,
        }
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

/// Matches the backend's error envelope: `{ "error": { "code", "message" } }`.
#[derive(Deserialize)]
struct ErrorEnvelope {
    error: ErrorBody,
}

#[derive(Deserialize)]
struct ErrorBody {
    code: String,
    message: String,
}

#[derive(Clone)]
pub struct ApiClient {
    http: Client,
    base_url: String,
}

// Needed so `ApiClient` can live in a context that Dioxus may compare.
impl PartialEq for ApiClient {
    fn eq(&self, other: &Self) -> bool {
        self.base_url == other.base_url
    }
}

impl ApiClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            http: Client::new(),
            base_url: base_url.into(),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url.trim_end_matches('/'), path)
    }

    // ----- Auth -----

    pub async fn register(&self, req: &RegisterRequest) -> Result<AuthResponse, ApiError> {
        let resp = self
            .http
            .post(self.url("/register"))
            .json(req)
            .send()
            .await
            .map_err(network_error)?;
        parse_json(resp).await
    }

    pub async fn login(&self, req: &LoginRequest) -> Result<AuthResponse, ApiError> {
        let resp = self
            .http
            .post(self.url("/login"))
            .json(req)
            .send()
            .await
            .map_err(network_error)?;
        parse_json(resp).await
    }

    // ----- Tasks -----

    pub async fn list_tasks(&self, token: &str) -> Result<Vec<Task>, ApiError> {
        let resp = self
            .http
            .get(self.url("/tasks"))
            .bearer_auth(token)
            .send()
            .await
            .map_err(network_error)?;
        parse_json(resp).await
    }

    pub async fn get_task(&self, token: &str, id: Uuid) -> Result<Task, ApiError> {
        let resp = self
            .http
            .get(self.url(&format!("/tasks/{id}")))
            .bearer_auth(token)
            .send()
            .await
            .map_err(network_error)?;
        parse_json(resp).await
    }

    pub async fn create_task(&self, token: &str, req: &CreateTask) -> Result<Task, ApiError> {
        let resp = self
            .http
            .post(self.url("/tasks"))
            .bearer_auth(token)
            .json(req)
            .send()
            .await
            .map_err(network_error)?;
        parse_json(resp).await
    }

    pub async fn update_task(
        &self,
        token: &str,
        id: Uuid,
        req: &UpdateTask,
    ) -> Result<Task, ApiError> {
        let resp = self
            .http
            .put(self.url(&format!("/tasks/{id}")))
            .bearer_auth(token)
            .json(req)
            .send()
            .await
            .map_err(network_error)?;
        parse_json(resp).await
    }

    pub async fn delete_task(&self, token: &str, id: Uuid) -> Result<(), ApiError> {
        let resp = self
            .http
            .delete(self.url(&format!("/tasks/{id}")))
            .bearer_auth(token)
            .send()
            .await
            .map_err(network_error)?;
        parse_empty(resp).await
    }
}

fn network_error(err: reqwest::Error) -> ApiError {
    ApiError {
        message: format!("Network error: {err}. Is the API reachable at the configured URL?"),
        code: Some("NETWORK".to_string()),
        status: None,
    }
}

async fn parse_json<T>(resp: Response) -> Result<T, ApiError>
where
    T: for<'de> Deserialize<'de>,
{
    let status = resp.status();
    if status.is_success() {
        resp.json::<T>().await.map_err(|err| ApiError {
            message: format!("Failed to parse server response: {err}"),
            code: Some("PARSE".to_string()),
            status: Some(status.as_u16()),
        })
    } else {
        Err(error_from_response(status, resp).await)
    }
}

async fn parse_empty(resp: Response) -> Result<(), ApiError> {
    let status = resp.status();
    if status.is_success() {
        Ok(())
    } else {
        Err(error_from_response(status, resp).await)
    }
}

async fn error_from_response(status: StatusCode, resp: Response) -> ApiError {
    let body = resp.text().await.unwrap_or_default();

    if let Ok(env) = serde_json::from_str::<ErrorEnvelope>(&body) {
        return ApiError {
            message: env.error.message,
            code: Some(env.error.code),
            status: Some(status.as_u16()),
        };
    }

    let fallback = match status {
        StatusCode::UNAUTHORIZED => "Invalid credentials or your session has expired.".to_string(),
        StatusCode::FORBIDDEN => "You don't have permission to do that.".to_string(),
        StatusCode::NOT_FOUND => "Not found.".to_string(),
        StatusCode::UNPROCESSABLE_ENTITY => "The submitted data was invalid.".to_string(),
        other => format!("Request failed ({other})."),
    };

    ApiError {
        message: fallback,
        code: None,
        status: Some(status.as_u16()),
    }
}
