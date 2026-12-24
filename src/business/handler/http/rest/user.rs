use axum::{Extension, extract::State};

use crate::{
    business::{
        entity::{
            auth,
            response::AppCode,
            user::{
                CreateUserUseParam, LoginRequest, LoginResponse, RegisterRequest, UserDomParam,
                UserUseResponse,
            },
        },
        handler::http::middleware::context::{Created, Reply, RequestContext},
    },
    openapi::{Body, Problem},
    state::AppState,
};

pub async fn create_user_handler(
    State(state): State<AppState>,
    Extension(ctx): Extension<RequestContext>,
    Body(payload): Body<RegisterRequest>,
) -> Result<Created<UserUseResponse>, Problem> {
    // Map HTTP Request -> Usecase Params
    let params = CreateUserUseParam {
        name: payload.name,
        email: payload.email,
        password: payload.password,
    };

    let user = state.usecase.user.create_user(params).await?;
    Ok(ctx.reply(UserUseResponse {
        id: Some(user.id),
        email: Some(user.email),
    }))
}

pub async fn login_handler(
    State(state): State<AppState>,
    Extension(ctx): Extension<RequestContext>,
    Body(payload): Body<LoginRequest>,
) -> Result<Reply<LoginResponse>, Problem> {
    let params = auth::LoginParams {
        email: payload.email,
        password: payload.password,
    };

    let token = state
        .usecase
        .auth
        .login(params)
        .await
        .map_err(|err| match err {
            // Don't reveal which emails are registered
            AppCode::NotFound => AppCode::Unauthorized,
            err => err,
        })?;
    Ok(ctx.reply(LoginResponse { token }))
}

// This is just for the testing purpose
pub async fn get_user_list_handler(
    State(state): State<AppState>,
    Extension(ctx): Extension<RequestContext>,
) -> Result<Reply<Vec<UserUseResponse>>, Problem> {
    let (users, pagination) = state.usecase.user.get_list(UserDomParam::default()).await?;
    Ok(ctx.reply(users).paginated(pagination))
}
