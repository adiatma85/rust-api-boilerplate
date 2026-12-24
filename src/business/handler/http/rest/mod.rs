pub mod card;
pub mod user;
pub mod util;

use aide::{
    axum::{
        ApiRouter,
        routing::{get_with, post_with},
    },
    openapi::{Info, OpenApi},
    swagger::Swagger,
};
use axum::{
    Json, Router,
    http::{StatusCode, Uri},
    middleware as axum_middleware,
    routing::get,
};
use pakta::{Api, Problem, docs};

use crate::{
    business::handler::http::{
        middleware::{auth::auth_middleware, context::context_middleware},
        rest::{
            card::{
                create_card_handler, delete_card_handler, get_card_handler, get_card_list_handler,
                update_card_status_handler,
            },
            user::{create_user_handler, get_current_user_handler, login_handler},
            util::ping_handler,
        },
    },
    state::AppState,
};

const OPENAPI_PATH: &str = "/api-docs/openapi.json";
const BEARER_AUTH: &str = "bearer_auth";

pub fn init_route(state: AppState) -> Router {
    let (api_router, api) = api(state.clone());
    let swagger = Swagger::new(OPENAPI_PATH).with_title("Rust API Boilerplate");
    let swagger = get(swagger.axum_handler());

    api_router
        // This serves the UI at http://localhost:PORT/swagger-ui
        .route("/swagger-ui", swagger.clone())
        .route("/swagger-ui/", swagger)
        .route(OPENAPI_PATH, get(|| async move { Json(api) }))
        .fallback(|uri: Uri| async move {
            Problem::new(
                StatusCode::NOT_FOUND,
                format!("No route for {}", uri.path()),
            )
        })
        .method_not_allowed_fallback(|| async {
            Problem::new(
                StatusCode::METHOD_NOT_ALLOWED,
                "This route does not support that method",
            )
        })
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            context_middleware,
        ))
        .with_state(state)
}

fn api(state: AppState) -> (Router<AppState>, OpenApi) {
    let info = Info {
        title: "Rust API Boilerplate".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        ..Default::default()
    };
    Api::from_info(info)
        .security_scheme(BEARER_AUTH, pakta::bearer("JWT"))
        .build(|| {
            // Mount the v1 router under the "/api/v1" prefix
            ApiRouter::new().nest("/api/v1", v1_routes(state))
        })
}

// --- 2. V1 Route Definition ---
// This function builds the specific router for V1 logic
fn v1_routes(state: AppState) -> ApiRouter<AppState> {
    ApiRouter::new()
        // Public V1 Routes
        .api_route(
            "/ping",
            get_with(
                ping_handler,
                docs("ping", "Util", "Check that the API is up"),
            ),
        )
        .api_route(
            "/login",
            post_with(
                login_handler,
                docs("login", "Auth", "Log in and get a token"),
            ),
        )
        .api_route(
            "/register",
            post_with(
                create_user_handler,
                docs("register", "Auth", "Create an account"),
            ),
        )
        // Merge the protected routes (Separated for clarity)
        .merge(v1_protected_routes(state))
}

// --- 3. V1 Protected Routes Helper ---
// Isolating the protected logic makes the main v1 function much easier to read
fn v1_protected_routes(state: AppState) -> ApiRouter<AppState> {
    let routes = ApiRouter::new()
        // User Group
        .api_route(
            "/users/me",
            get_with(
                get_current_user_handler,
                docs("get-current-user", "Users", "Get your account"),
            ),
        )
        // Card Group
        .api_route(
            "/cards",
            post_with(
                create_card_handler,
                docs("create-card", "Cards", "Create a card"),
            )
            .get_with(
                get_card_list_handler,
                docs("list-cards", "Cards", "List your cards"),
            ),
        )
        .api_route(
            "/cards/{id}",
            get_with(get_card_handler, docs("get-card", "Cards", "Get a card"))
                .put_with(
                    update_card_status_handler,
                    docs("update-card-status", "Cards", "Change a card's status"),
                )
                .delete_with(
                    delete_card_handler,
                    docs("delete-card", "Cards", "Delete a card"),
                ),
        );

    pakta::document_auth(routes, BEARER_AUTH)
        // Apply the auth middleware only to this sub-router
        .route_layer(axum_middleware::from_fn_with_state(
            state, // State passed explicitly for middleware construction
            auth_middleware,
        ))
}

#[cfg(test)]
mod tests {
    use std::{
        io,
        sync::{Arc, Mutex},
    };

    use axum::{
        body::{Body, to_bytes},
        http::{Request, header},
    };
    use chrono::Utc;
    use jsonwebtoken::{EncodingKey, Header, encode};
    use serde_json::{Value, json};
    use tower::ServiceExt;
    use tracing::level_filters::LevelFilter;
    use tracing_subscriber::fmt::format::FmtSpan;

    use super::*;
    use crate::{
        business::{
            domain::{Domain, card::MockCardDomainTrait, user::MockUserDomainTrait},
            entity::{
                auth::Claims,
                card::{self, CardSort},
                error::AppError,
                response::Pagination,
                user,
            },
            usecase,
        },
        state::AppStateInitParam,
    };

    const SECRET: &str = "test-secret";

    #[derive(Clone, Default)]
    struct LogBuffer(Arc<Mutex<Vec<u8>>>);

    impl io::Write for LogBuffer {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().write(buf)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn app(card: MockCardDomainTrait) -> Router {
        app_with_users(card, MockUserDomainTrait::new())
    }

    fn app_with_users(card: MockCardDomainTrait, user: MockUserDomainTrait) -> Router {
        let domain = Domain {
            card: Arc::new(card),
            user: Arc::new(user),
        };
        init_route(AppState::new(AppStateInitParam {
            secret_key: SECRET.to_string(),
            service_version: "test".to_string(),
            usecase: usecase::init(usecase::InitParam {
                domain,
                jwt_secret: SECRET.to_string(),
            }),
        }))
    }

    fn card() -> card::Model {
        card::Model {
            id: 1,
            title: "Write tests".to_string(),
            description: None,
            card_status: "todo".to_string(),
            user_id: 7,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    fn token() -> String {
        let now = Utc::now().timestamp() as usize;
        let claims = Claims {
            sub: "a@example.com".to_string(),
            user_id: 7,
            exp: now + 60,
            iat: now,
        };
        let key = EncodingKey::from_secret(SECRET.as_bytes()).unwrap();
        encode(&Header::default(), &claims, &key).unwrap()
    }

    async fn send(app: Router, req: Request<Body>) -> (StatusCode, String, Value) {
        let res = app.oneshot(req).await.unwrap();
        assert!(res.headers().contains_key("x-request-id"));
        let status = res.status();
        let content_type = res.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .to_string();
        let body = to_bytes(res.into_body(), usize::MAX).await.unwrap();
        (status, content_type, serde_json::from_slice(&body).unwrap())
    }

    fn request(method: &str, path: &str, body: Option<Value>) -> Request<Body> {
        let req = Request::builder()
            .method(method)
            .uri(path)
            .header(header::AUTHORIZATION, format!("Bearer {}", token()));
        match body {
            Some(body) => req
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())),
            None => req.body(Body::empty()),
        }
        .unwrap()
    }

    async fn openapi() -> Value {
        let app = app(MockCardDomainTrait::new());
        send(app, request("GET", OPENAPI_PATH, None)).await.2
    }

    #[tokio::test]
    async fn docs_list_every_operation_and_which_need_a_token() {
        let doc = openapi().await;
        assert_eq!(doc["openapi"], "3.1.0");

        let mut found = vec![];
        for (path, item) in doc["paths"].as_object().unwrap() {
            for (method, op) in item.as_object().unwrap() {
                let secured = op["security"] == json!([{ "bearer_auth": [] }]);
                assert_eq!(
                    secured,
                    op["responses"].get("401").is_some(),
                    "{method} {path}"
                );
                let id = op["operationId"].as_str().unwrap();
                found.push(format!("{method} {path} {id} {secured}"));
            }
        }
        found.sort();
        assert_eq!(
            found,
            [
                "delete /api/v1/cards/{id} delete-card true",
                "get /api/v1/cards list-cards true",
                "get /api/v1/cards/{id} get-card true",
                "get /api/v1/ping ping false",
                "get /api/v1/users/me get-current-user true",
                "post /api/v1/cards create-card true",
                "post /api/v1/login login false",
                "post /api/v1/register register false",
                "put /api/v1/cards/{id} update-card-status true",
            ]
        );
    }

    #[tokio::test]
    async fn docs_come_from_the_handler_types() {
        let doc = openapi().await;
        let schemas = &doc["components"]["schemas"];
        assert_eq!(
            schemas["CreateCardRequest"]["properties"]["title"]["maxLength"],
            255
        );
        assert_eq!(
            schemas["CardStatus"]["enum"],
            json!(["todo", "in-progress", "done"])
        );

        let create = &doc["paths"]["/api/v1/cards"]["post"];
        let created = &create["responses"]["201"]["content"]["application/json"]["schema"];
        assert_eq!(created["$ref"], "#/components/schemas/CardResponseEnvelope");
        assert!(create["responses"]["422"]["content"]["application/problem+json"].is_object());

        let list = &doc["paths"]["/api/v1/cards"]["get"]["parameters"];
        let names: Vec<_> = list
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            ["disable_limit", "id", "ids", "limit", "page", "sort_by"]
        );
    }

    #[tokio::test]
    async fn create_card_returns_the_card() {
        let mut cards = MockCardDomainTrait::new();
        cards
            .expect_create()
            .withf(|p| p.user_id == 7 && p.title == "Write tests")
            .returning(|_| Ok(card()));

        let body = json!({ "title": "Write tests" });
        let (status, _, res) = send(app(cards), request("POST", "/api/v1/cards", Some(body))).await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(res["metadata"]["status_code"], 201);
        assert_eq!(res["data"]["title"], "Write tests");
        assert_eq!(res["data"]["status"], "todo");
    }

    #[tokio::test]
    async fn list_reads_typed_query_parameters() {
        let mut cards = MockCardDomainTrait::new();
        cards
            .expect_get_list()
            .withf(|p| {
                p.ids == Some(vec![1, 2])
                    && p.user_id == Some(7)
                    && p.sort_by == [CardSort::CreatedAtDesc, CardSort::TitleAsc]
                    && p.pagination.limit == Some(5)
                    && !p.pagination.disable_limit
            })
            .returning(|_| {
                let pagination = Pagination {
                    current_page: 0,
                    current_elements: 1,
                    total_pages: 1,
                    total_elements: 1,
                    sort_by: vec![],
                };
                Ok((vec![card()], pagination))
            });

        let path = "/api/v1/cards?ids=1&ids=2&limit=5&user_id=1&sort_by=-created_at&sort_by=title";
        let (status, _, res) = send(app(cards), request("GET", path, None)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(res["data"][0]["id"], 1);
        assert_eq!(res["pagination"]["total_elements"], 1);
    }

    #[tokio::test]
    async fn invalid_requests_never_reach_the_domain() {
        let cases = [
            ("POST", "/api/v1/cards", Some(json!({})), "body"),
            (
                "POST",
                "/api/v1/cards",
                Some(json!({ "title": "" })),
                "body.title",
            ),
            (
                "POST",
                "/api/v1/cards",
                Some(json!({ "title": "a", "description": "x".repeat(256) })),
                "body.description",
            ),
            (
                "PUT",
                "/api/v1/cards/1",
                Some(json!({ "status": "hacked" })),
                "body.status",
            ),
            ("GET", "/api/v1/cards/abc", None, "path.id"),
            ("GET", "/api/v1/cards/99999999999", None, "path.id"),
            ("GET", "/api/v1/cards?limit=0", None, "query.limit"),
            ("GET", "/api/v1/cards?page=1&page=2", None, "query.page"),
            ("GET", "/api/v1/cards?ids=1&ids=x", None, "query.ids.1"),
            (
                "GET",
                "/api/v1/cards?sort_by=id&sort_by=user_id",
                None,
                "query.sort_by.1",
            ),
        ];
        for (method, path, body, location) in cases {
            let req = request(method, path, body);
            let (status, content_type, res) = send(app(MockCardDomainTrait::new()), req).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{method} {path}");
            assert_eq!(content_type, "application/problem+json");
            assert_eq!(res["errors"][0]["location"], location, "{res}");
        }
    }

    #[tokio::test]
    async fn every_invalid_field_is_reported_without_its_value() {
        let body = json!({ "name": "", "email": "nope", "password": "hunter2" });
        let req = request("POST", "/api/v1/register", Some(body));
        let (_, _, res) = send(app(MockCardDomainTrait::new()), req).await;
        assert_eq!(res["errors"].as_array().unwrap().len(), 3, "{res}");
        assert!(!res.to_string().contains("hunter2"), "{res}");
    }

    #[tokio::test]
    async fn every_other_error_is_a_problem_too() {
        let mut broken = MockCardDomainTrait::new();
        broken
            .expect_get()
            .returning(|_| Err(AppError::InternalServerError("SELECT secret".to_string())));
        let mut missing = MockCardDomainTrait::new();
        missing.expect_get().returning(|_| Err(AppError::NotFound));

        let mut no_token = request("GET", "/api/v1/cards", None);
        no_token.headers_mut().remove(header::AUTHORIZATION);
        let mut bad_json = request("POST", "/api/v1/login", Some(json!({})));
        *bad_json.body_mut() = Body::from("{");
        let mut no_content_type = request("POST", "/api/v1/login", Some(json!({})));
        no_content_type.headers_mut().remove(header::CONTENT_TYPE);
        let idle = MockCardDomainTrait::new;

        let cases = [
            (broken, request("GET", "/api/v1/cards/1", None), 500),
            (missing, request("GET", "/api/v1/cards/1", None), 404),
            (idle(), no_token, 401),
            (idle(), bad_json, 400),
            (idle(), no_content_type, 415),
            (idle(), request("GET", "/nope", None), 404),
            (idle(), request("PATCH", "/api/v1/ping", None), 405),
        ];
        for (cards, req, want) in cases {
            let (status, content_type, res) = send(app(cards), req).await;
            assert_eq!(status, want, "{res}");
            assert_eq!(content_type, "application/problem+json");
            assert_eq!(res["status"], want);
            assert!(!res.to_string().contains("SELECT"), "{res}");
        }
    }

    #[tokio::test]
    async fn current_user_comes_from_the_token() {
        let mut users = MockUserDomainTrait::new();
        users
            .expect_get_one()
            .withf(|p| p.id == Some(7))
            .returning(|_| {
                Ok(user::Model {
                    id: 7,
                    email: "a@example.com".to_string(),
                    name: "A".to_string(),
                    hashed_password: "secret-hash".to_string(),
                    status: 1,
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                })
            });

        let app = app_with_users(MockCardDomainTrait::new(), users);
        let (status, _, res) = send(app, request("GET", "/api/v1/users/me", None)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            res["data"],
            json!({ "id": 7, "email": "a@example.com", "name": "A" })
        );
    }

    #[tokio::test]
    async fn registering_a_taken_email_is_a_conflict() {
        let mut users = MockUserDomainTrait::new();
        users.expect_create().returning(|_| Err(AppError::Conflict));

        let body = json!({ "name": "A", "email": "a@example.com", "password": "password-1" });
        let app = app_with_users(MockCardDomainTrait::new(), users);
        let (status, _, res) = send(app, request("POST", "/api/v1/register", Some(body))).await;
        assert_eq!(status, StatusCode::CONFLICT, "{res}");
    }

    #[tokio::test]
    async fn request_span_logs_method_path_and_status() {
        // With only one subscriber, tracing lets a parallel test, which has none,
        // disable the span for the whole process. A second one prevents that.
        let _second = tracing::Dispatch::new(
            tracing_subscriber::fmt()
                .with_max_level(LevelFilter::OFF)
                .finish(),
        );

        let log = LogBuffer::default();
        let writer = log.clone();
        let subscriber = tracing_subscriber::fmt()
            .json()
            .with_span_events(FmtSpan::CLOSE)
            .with_writer(move || writer.clone())
            .finish();
        let _guard = tracing::subscriber::set_default(subscriber);

        let req = Request::get("/api/v1/missing?token=secret")
            .body(Body::empty())
            .unwrap();
        send(app(MockCardDomainTrait::new()), req).await;

        let log = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
        let close: Value = log
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .find(|line: &Value| {
                line["fields"]["message"] == "close" && line["span"]["name"] == "request"
            })
            .expect("the request span is logged when it closes");
        assert_eq!(close["span"]["method"], "GET");
        // The query string can hold secrets, so it stays out of the log
        assert_eq!(close["span"]["path"], "/api/v1/missing");
        assert_eq!(close["span"]["status"], 404);
    }
}
