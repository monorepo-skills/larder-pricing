use axum::{routing::post, Json, Router};
use pricing_core::{quote, Line, Quote};
use serde::Deserialize;

#[derive(Deserialize)]
struct QuoteRequest {
    lines: Vec<Line>,
    #[serde(default)]
    promo_codes: Vec<String>,
}

#[tracing::instrument(skip_all, fields(lines = req.lines.len()))]
async fn quote_handler(Json(req): Json<QuoteRequest>) -> Json<Quote> {
    Json(quote(&req.lines, &req.promo_codes))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let app = Router::new().route("/v1/quote", post(quote_handler));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    tracing::info!("larder-pricing listening on :8080");
    axum::serve(listener, app).await.unwrap();
}
