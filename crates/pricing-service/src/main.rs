use axum::{routing::post, Json, Router};
use opentelemetry::trace::TracerProvider as _;
use pricing_core::{quote, Line, Quote};
use serde::Deserialize;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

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

fn init_tracing() {
    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_tonic()
        .build()
        .expect("otlp exporter");
    let provider = opentelemetry_sdk::trace::TracerProvider::builder()
        .with_batch_exporter(exporter, opentelemetry_sdk::runtime::Tokio)
        .build();
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("larder-pricing")))
        .init();
}

#[tokio::main]
async fn main() {
    init_tracing();
    let app = Router::new().route("/v1/quote", post(quote_handler));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    tracing::info!("larder-pricing listening on :8080");
    axum::serve(listener, app).await.unwrap();
}
