use axum::http::StatusCode;
use schemars::JsonSchema;
use serde::Serialize;

use crate::{business::entity::error::AppError, openapi::Problem};

// 1. The Main Wrapper
// We use <T> to mimic "interface{}" or "any"
#[derive(Serialize, JsonSchema)]
#[schemars(rename = "{T}Envelope")]
pub struct ApiResponse<T> {
    pub message: Message,
    pub metadata: Metadata,
    pub data: T,
    // Skip serialization if None (for endpoints without pagination)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pagination: Option<Pagination>,
}

// 2. Message Component
#[derive(Serialize, JsonSchema)]
pub struct Message {
    pub title: String,
    pub body: String,
}

// 3. Metadata Component
#[derive(Serialize, JsonSchema)]
pub struct Metadata {
    pub path: String,
    pub status_code: u16,
    pub status: String,
    pub message: String,
    pub timestamp: String,
    pub request_id: String,
    pub time_elapsed: String,
}

// 4. Pagination Component (Optional)
#[derive(Serialize, JsonSchema, Debug, Clone)]
pub struct Pagination {
    pub current_page: u64,
    pub current_elements: u64,
    pub total_pages: u64,
    pub total_elements: u64,
    pub sort_by: Vec<String>,
}

// --- The error of a usecase ---
#[derive(Debug, Clone)]
pub enum AppCode {
    Unauthorized,
    NotFound,
    Conflict,
    InternalServerError(String),
    // Add more as needed
}

// The Bridge: Convert Logic Error -> Presentation Code
impl From<AppError> for AppCode {
    fn from(err: AppError) -> Self {
        match err {
            AppError::NotFound => AppCode::NotFound,
            AppError::Conflict => AppCode::Conflict,
            AppError::InternalServerError(err) => AppCode::InternalServerError(err),
        }
    }
}

impl From<AppCode> for Problem {
    fn from(code: AppCode) -> Self {
        match code {
            AppCode::Unauthorized => {
                Self::new(StatusCode::UNAUTHORIZED, "Invalid email, password or token")
            }
            AppCode::NotFound => Self::new(StatusCode::NOT_FOUND, "Resource not found"),
            AppCode::Conflict => Self::new(StatusCode::CONFLICT, "Resource already exists"),
            // The cause can hold SQL, so it goes to the log and not to the client
            AppCode::InternalServerError(cause) => {
                tracing::error!("internal server error: {cause}");
                Self::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Something went wrong on our side",
                )
            }
        }
    }
}
