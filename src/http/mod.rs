use std::sync::Arc;

use anyhow::Result;
use axum::{
    extract::State,
    http::HeaderMap,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use tokio::{
    net::TcpListener,
    sync::{mpsc, watch},
};

use self::server::HttpServer;
use self::types::{ChatRequest, NewUserRequest};

mod llm;
mod server;
mod types;
pub mod user;

const SERVER_ADDRESS: &str = "127.0.0.1:3000";

type AppState = Arc<HttpServer>;

async fn handle_llm_chat(
    State(server): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ChatRequest>,
) -> impl IntoResponse {
    server.handle_llm_chat(headers, body).await
}

async fn register_user(
    State(server): State<AppState>,
    Json(body): Json<NewUserRequest>,
) -> impl IntoResponse {
    server.register_user(body).await
}

async fn user_info(State(server): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    server.info(headers).await
}

#[allow(dead_code)]
pub async fn start_http_server() -> Result<()> {
    println!("Starting HTTP server on {}", SERVER_ADDRESS);

    let (llm_tx, llm_rx) = mpsc::channel(10);
    let (shutdown_tx, shutdown_rx) = watch::channel(());
    let state: AppState = Arc::new(HttpServer::new(llm_tx));

    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/user/register", post(register_user))
        .route("/user/info", get(user_info))
        .route("/llm/v1/chat", post(handle_llm_chat))
        .with_state(state);

    let listener = TcpListener::bind(SERVER_ADDRESS).await?;

    // Launch mock LLM server
    let llm_handle = llm::MockLlmServer::new(llm_rx, shutdown_rx).launch();

    // Launch Http Server
    axum::serve(listener, app).await?;

    let _ = shutdown_tx.send(());
    let _ = tokio::join!(llm_handle);

    Ok(())
}
