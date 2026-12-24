use axum::{Extension, extract::State};

use crate::{
    business::{
        entity::{
            auth::Claims,
            card::{
                CardDomParam, CardPath, CardResponse, CreateCardRequest, CreateCardUseParam,
                ListCardsQuery, UpdateCardStatusRequest, UpdateCardUseParam,
            },
        },
        handler::http::middleware::context::{Created, Reply, RequestContext},
    },
    openapi::{Body, Path, Problem, Query},
    state::AppState,
};

pub async fn create_card_handler(
    State(state): State<AppState>,
    Extension(user): Extension<Claims>,
    Extension(ctx): Extension<RequestContext>,
    Body(payload): Body<CreateCardRequest>,
) -> Result<Created<CardResponse>, Problem> {
    let params = CreateCardUseParam {
        title: payload.title,
        description: payload.description,
        user_id: user.user_id, // We use the ID from the valid Token
    };

    let card = state.usecase.card.create(params).await?;
    Ok(ctx.reply(card.into()))
}

pub async fn get_card_handler(
    State(state): State<AppState>,
    Extension(user): Extension<Claims>,
    Extension(ctx): Extension<RequestContext>,
    Path(path): Path<CardPath>,
) -> Result<Reply<CardResponse>, Problem> {
    let card = state.usecase.card.get(owned_card(path, user)).await?;
    Ok(ctx.reply(card.into()))
}

pub async fn get_card_list_handler(
    State(state): State<AppState>,
    Extension(user): Extension<Claims>,
    Extension(ctx): Extension<RequestContext>,
    Query(query): Query<ListCardsQuery>,
) -> Result<Reply<Vec<CardResponse>>, Problem> {
    let params = CardDomParam {
        id: query.id,
        ids: query.ids,
        user_id: Some(user.user_id),
        sort_by: query.sort_by.unwrap_or_default(),
        pagination: query.pagination,
    };

    let (cards, pagination) = state.usecase.card.get_list(params).await?;
    let cards = cards.into_iter().map(CardResponse::from).collect();
    Ok(ctx.reply(cards).paginated(pagination))
}

pub async fn update_card_status_handler(
    State(state): State<AppState>,
    Extension(user): Extension<Claims>,
    Extension(ctx): Extension<RequestContext>,
    Path(path): Path<CardPath>,
    Body(payload): Body<UpdateCardStatusRequest>,
) -> Result<Reply<CardResponse>, Problem> {
    let update_param = UpdateCardUseParam {
        status: payload.status.as_str().to_string(),
    };

    let card = state
        .usecase
        .card
        .update_one(update_param, owned_card(path, user))
        .await?;
    Ok(ctx.reply(card.into()))
}

/// Responds with the deleted card
pub async fn delete_card_handler(
    State(state): State<AppState>,
    Extension(user): Extension<Claims>,
    Extension(ctx): Extension<RequestContext>,
    Path(path): Path<CardPath>,
) -> Result<Reply<CardResponse>, Problem> {
    let card = state
        .usecase
        .card
        .delete_one(owned_card(path, user))
        .await?;
    Ok(ctx.reply(card.into()))
}

// Someone else's card is not found, instead of forbidden
fn owned_card(path: CardPath, user: Claims) -> CardDomParam {
    CardDomParam {
        id: Some(path.id),
        user_id: Some(user.user_id),
        ..Default::default()
    }
}
