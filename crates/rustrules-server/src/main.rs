// /home/gary/repos/rustrules/crates/rustrules-server/src/main.rs
mod models;
mod routes;

use axum::{
    Router,
    routing::{get, post},
};
use tokio::signal;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let host = std::env::var("RUSTRULES_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = std::env::var("RUSTRULES_PORT")
        .or_else(|_| std::env::var("PORT"))
        .unwrap_or_else(|_| "8080".to_string());

    let app = Router::new()
        .route("/status", get(routes::status))
        .route("/operators/math", get(routes::math_operators))
        .route("/operators/string", get(routes::string_operators))
        .route("/operators/comparison", get(routes::comparison_operators))
        .route("/rule", post(routes::evaluate_rule))
        .route("/expression", post(routes::evaluate_expression));

    let addr = format!("{}:{}", host, port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!("Starting rustrules-server on {}", addr);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();

    tracing::info!("Server shut down");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c().await.expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
