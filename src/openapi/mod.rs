//! Typed operations with generated OpenAPI 3.1 docs, in the style of
//! [huma](https://github.com/danielgtaylor/huma).
//!
//! The types in a handler's signature are the contract. They produce the docs,
//! and requests are validated against the same schema before the handler runs.
//!
//! This module knows nothing about the business code, so it can become its own
//! crate later.

mod extract;
mod problem;
mod schema;

use std::collections::HashSet;

use aide::{
    axum::ApiRouter,
    openapi::{Info, OpenApi, SecurityScheme},
    operation::OperationOutput,
    transform::TransformOperation,
};
use axum::Router;
pub use extract::{Body, Path, Query};
pub use problem::Problem;
use schemars::{SchemaGenerator, generate::SchemaSettings};

const BEARER_AUTH: &str = "bearer_auth";

/// Builds the router and its OpenAPI document.
///
/// Routes must be added inside `routes`: aide collects schemas in thread-local
/// state while they are registered.
///
/// Panics if two operations share an id, since generated clients use the ids as
/// function names.
pub fn build<S>(info: Info, routes: impl FnOnce() -> ApiRouter<S>) -> (Router<S>, OpenApi)
where
    S: Clone + Send + Sync + 'static,
{
    aide::generate::in_context(|ctx| {
        // aide defaults to draft 07, but OpenAPI 3.1 uses 2020-12
        ctx.schema = SchemaGenerator::new(SchemaSettings::draft2020_12().with(|s| {
            s.definitions_path = "#/components/schemas/".into();
        }));
    });
    aide::generate::on_error(|err| tracing::error!("OpenAPI generation: {err}"));

    let mut api = OpenApi {
        info,
        ..Default::default()
    };
    let router = routes().finish_api_with(&mut api, |api| {
        api.security_scheme(
            BEARER_AUTH,
            SecurityScheme::Http {
                scheme: "bearer".to_string(),
                bearer_format: Some("JWT".to_string()),
                description: None,
                extensions: Default::default(),
            },
        )
    });

    let mut ids = HashSet::new();
    for (path, method, op) in api.operations() {
        if let Some(id) = &op.operation_id {
            assert!(
                ids.insert(id),
                "duplicate operation id {id:?} on {method} {path}"
            );
        }
    }

    (router, api)
}

/// Names an operation. `id` becomes the function name in generated clients.
pub fn docs(
    id: &'static str,
    tag: &'static str,
    summary: &'static str,
) -> impl FnOnce(TransformOperation) -> TransformOperation {
    move |op| op.id(id).tag(tag).summary(summary)
}

/// Documents that every route in `router` needs a bearer token.
///
/// This only affects the docs. Add the auth middleware to the same router.
pub fn document_bearer_auth<S>(router: ApiRouter<S>) -> ApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
{
    router.with_path_items(|mut item| {
        let path = item.inner_mut();
        let ops = [
            &mut path.get,
            &mut path.put,
            &mut path.post,
            &mut path.patch,
            &mut path.delete,
        ];
        for op in ops.into_iter().flatten() {
            let unauthorized = aide::generate::in_context(|ctx| {
                Problem::operation_response(ctx, op).expect("Problem documents its response")
            });
            extract::add_response(op, 401, unauthorized, "Missing or invalid token");
        }
        item.security_requirement(BEARER_AUTH)
    })
}
