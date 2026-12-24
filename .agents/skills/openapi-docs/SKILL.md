---
name: openapi-docs
description: How API endpoints get their OpenAPI docs and request validation. Use when adding or modifying API endpoints, request/response models.
---

# OpenAPI docs and validation

The types in a handler's signature are the contract. The [`pakta`](https://github.com/adiatma85/pakta) crate turns them into OpenAPI 3.1 docs and validates requests against the same schema, so there are no doc annotations to keep in sync.

## Add an endpoint

### 1. Define the types
In `src/business/entity/`, derive `schemars::JsonSchema`. Put the rules on the fields. Doc comments become descriptions.
```rust
#[derive(Deserialize, JsonSchema)]
pub struct CreateCardRequest {
    /// Shown on the board
    #[schemars(length(min = 1, max = 255))]
    pub title: String,
}
```

### 2. Write the handler
```rust
pub async fn create_card_handler(
    State(state): State<AppState>,
    Extension(ctx): Extension<RequestContext>,
    Body(payload): Body<CreateCardRequest>,
) -> Result<Created<CardResponse>, Problem> {
    let card = state.usecase.card.create(params).await?;
    Ok(ctx.reply(card.into()))
}
```
- Inputs: `Body<T>`, `Query<T>` and `Path<T>` from `pakta`, not the ones from axum. Axum's would skip validation.
- `Path<T>` takes a struct with one field for each parameter in the route.
- Success: `Reply<T>` is 200 and `Created<T>` is 201.
- Errors: `?` turns an `AppCode` into a `Problem` (RFC 9457).

### 3. Register the route
In `src/business/handler/http/rest/mod.rs`, use `api_route`. A plain `route` works but stays out of the docs.
```rust
.api_route("/cards", post_with(create_card_handler, docs("create-card", "Cards", "Create a card")))
```
- The first argument of `docs` is the operation id. Generated clients use it as the function name, so it must be unique.
- Routes that need a token go in `v1_protected_routes`. That adds both the auth check and its docs.

### 4. Update the test
Add the route to `docs_list_every_operation_and_which_need_a_token`.

## Rules
- Never return an entity `Model`. Add a response type, so a new column isn't exposed by accident.
- `schemars` and `aide` must stay on the versions that `pakta` uses.
- Fix validation or docs generation in `pakta`, then update its `rev` in `Cargo.toml`. To try a local copy, add a `[patch]` for it, but don't commit that.
