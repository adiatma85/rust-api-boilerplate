use std::time::Instant;

use aide::{generate::GenContext, openapi::Operation, operation::OperationOutput};
use axum::{
    Json,
    extract::{Request, State},
    http::{HeaderName, HeaderValue, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use chrono::Utc;
use schemars::JsonSchema;
use serde::Serialize;
use tracing::{Instrument, field, info_span};
use uuid::Uuid;

use crate::{
    business::entity::response::{ApiResponse, Message, Metadata, Pagination},
    state::AppState,
};

// Define a struct to hold our "Request Context"
#[derive(Clone)]
pub struct RequestContext {
    pub request_id: String,
    pub start_time: Instant,
    pub path: String,
    pub method: String,
}

/// A success response with status `STATUS`, wrapped in the standard envelope
pub struct Reply<T, const STATUS: u16 = 200>(ApiResponse<T>);

pub type Created<T> = Reply<T, 201>;

impl RequestContext {
    /// Wraps `data` in the standard envelope. The status comes from the
    /// handler's return type.
    pub fn reply<T, const STATUS: u16>(&self, data: T) -> Reply<T, STATUS> {
        let status = StatusCode::from_u16(STATUS).expect("valid status code");
        let reason = status.canonical_reason().unwrap_or("Unknown");

        Reply(ApiResponse {
            message: Message {
                title: reason.to_string(),
                body: "Request successful".to_string(),
            },
            metadata: Metadata {
                path: self.path.clone(),
                status_code: STATUS,
                status: reason.to_string(),
                message: format!("{} {} [{STATUS}] {reason}", self.method, self.path),
                timestamp: Utc::now().to_rfc3339(),
                request_id: self.request_id.clone(),
                time_elapsed: format!("{:?}", self.start_time.elapsed()),
            },
            data,
            pagination: None,
        })
    }
}

impl<T, const STATUS: u16> Reply<T, STATUS> {
    pub fn paginated(mut self, pagination: Pagination) -> Self {
        self.0.pagination = Some(pagination);
        self
    }
}

impl<T: Serialize, const STATUS: u16> IntoResponse for Reply<T, STATUS> {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(STATUS).expect("valid status code");
        (status, Json(self.0)).into_response()
    }
}

impl<T: JsonSchema, const STATUS: u16> OperationOutput for Reply<T, STATUS> {
    type Inner = ApiResponse<T>;

    fn operation_response(
        ctx: &mut GenContext,
        op: &mut Operation,
    ) -> Option<aide::openapi::Response> {
        let mut res = Json::<ApiResponse<T>>::operation_response(ctx, op)?;
        res.description = "Success".to_string();
        Some(res)
    }

    fn inferred_responses(
        ctx: &mut GenContext,
        op: &mut Operation,
    ) -> Vec<(Option<u16>, aide::openapi::Response)> {
        Self::operation_response(ctx, op)
            .map(|res| (Some(STATUS), res))
            .into_iter()
            .collect()
    }
}

pub async fn context_middleware(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Response {
    let request_id = Uuid::new_v4().to_string();
    let start_time = Instant::now();
    let method = req.method().to_string();
    let path = req.uri().path().to_string();
    let user_agent = req
        .headers()
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let span = info_span!(
        "request",
        request_id = %request_id,
        method = %method,
        path = %path,
        status = field::Empty,
        user_agent = %user_agent,
        user_id = field::Empty,
        service_version = %state.service_version,
    );

    req.extensions_mut().insert(RequestContext {
        request_id: request_id.clone(),
        start_time,
        path,
        method,
    });

    let mut res = next.run(req).instrument(span.clone()).await;
    span.record("status", res.status().as_u16());
    // Errors have no metadata block, so every response carries the id here
    if let Ok(id) = HeaderValue::from_str(&request_id) {
        res.headers_mut()
            .insert(HeaderName::from_static("x-request-id"), id);
    }
    res
}
