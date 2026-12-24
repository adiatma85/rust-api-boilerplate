use axum::{
    extract::{Request, State},
    http::{StatusCode, header},
    middleware::Next,
    response::IntoResponse,
};
use jsonwebtoken::{DecodingKey, Validation, decode};
use pakta::Problem;

use crate::{business::entity::auth::Claims, state::AppState};

// Custom Header extraction helper
pub async fn auth_middleware(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<impl IntoResponse, Problem> {
    // 1. Get the "Authorization" header
    let auth_header = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|header| header.to_str().ok())
        .ok_or_else(|| unauthorized("Missing Authorization header"))?;

    // 2. Strip "Bearer " prefix
    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| unauthorized("Authorization must be a Bearer token"))?;

    // 3. Decode JWT
    // NOTE: You need to access the secret.
    // If you moved AuthUsecase logic, ensure you can access the 'jwt_secret' here.
    // For now, assuming we grab it from state.auth_usecase (you might need to make secret pub or add a getter)
    let secret = &state.jwt_secret;

    let token_data = DecodingKey::from_secret(secret.as_bytes())
        .and_then(|key| decode::<Claims>(token, &key, &Validation::default()))
        .map_err(|_| unauthorized("Invalid or expired token"))?;

    // 4. Inject the User Data (Claims) into the Request
    // This allows handlers downstream to say: Extension(claims): Extension<Claims>
    tracing::Span::current().record("user_id", token_data.claims.user_id);
    req.extensions_mut().insert(token_data.claims);

    // 5. Continue to the next handler
    Ok(next.run(req).await)
}

fn unauthorized(detail: &str) -> Problem {
    Problem::new(StatusCode::UNAUTHORIZED, detail)
}
