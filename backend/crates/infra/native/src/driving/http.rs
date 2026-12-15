use std::sync::Arc;

use application::{ping::Ping, ports::SendClock};
use axum::{Router, extract::State, routing::get};

type AppState<C> = Arc<Ping<C>>;

pub fn router<C>(ping: Ping<C>) -> Router
where
    C: SendClock + Sync + 'static,
{
    Router::new()
        .route("/ping", get(ping_handler))
        .with_state(Arc::new(ping))
}

async fn ping_handler<C>(State(ping): State<AppState<C>>) -> String
where
    C: SendClock + Sync + 'static,
{
    ping.run().await.0.to_string()
}
