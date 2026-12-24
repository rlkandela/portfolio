use application::ping::Ping;
use infra_native::{driven::clock::SystemClock, driving::http::router};

#[tokio::main]
async fn main() {
    let app = router(Ping::new(SystemClock));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}
