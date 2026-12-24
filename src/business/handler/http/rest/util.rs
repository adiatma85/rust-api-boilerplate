use axum::Extension;

use crate::business::handler::http::middleware::context::{Reply, RequestContext};

pub async fn ping_handler(Extension(ctx): Extension<RequestContext>) -> Reply<String> {
    ctx.reply("PONG!".to_string())
}
