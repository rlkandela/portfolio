use application::ping::Ping;
use infra_cloudflare::driven::clock::WorkerClock;
use worker::{Context, Env, Request, Response, Result, event};

#[event(fetch)]
async fn fetch(_req: Request, _env: Env, _ctx: Context) -> Result<Response> {
    let ping = Ping::new(WorkerClock);
    Response::ok(ping.run().await.0.to_string())
}
