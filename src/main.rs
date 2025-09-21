use std::{net::SocketAddr, time::Duration};

use axum::{
    http::{self, Method},
    routing::get,
    serve, Router,
};
use clap::Parser;
use tokio::net::TcpListener;
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    timeout::TimeoutLayer,
    trace::{DefaultMakeSpan, DefaultOnRequest, DefaultOnResponse, TraceLayer},
};
use tracing::{info, Level};
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use invm::{
    config::Args,
    features::users::routes::user_router,
    types::{ApiError, ApiResponse},
    utils::shutdown_signal,
};

async fn home() -> Result<ApiResponse, ApiError> {
    Ok(ApiResponse::Ok)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info, tower_http=trace".into()))
        .with(fmt::layer().with_target(false))
        .init();

    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_origin(Any)
        .allow_headers([http::header::CONTENT_TYPE, http::header::AUTHORIZATION]);

    let trace = TraceLayer::new_for_http()
        .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
        .on_request(DefaultOnRequest::new().level(Level::TRACE))
        .on_response(DefaultOnResponse::new().level(Level::TRACE));

    let app = Router::new()
        .route("/", get(home))
        .merge(user_router())
        .layer(TimeoutLayer::new(Duration::from_secs(15)))
        .layer(CompressionLayer::new())
        .layer(cors)
        .layer(trace);

    let args = Args::parse();
    let port = args.port;

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("Listening on {}", addr);

    serve(TcpListener::bind(addr).await?, app.into_make_service())
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}
