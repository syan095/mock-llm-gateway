use anyhow::Result;

pub mod http;
pub mod tcp;

#[tokio::main]
async fn main() -> Result<()> {
    // Start TCP server.
    // protocol::tcp_server::start_tcp_server().await?;

    // Start HTTP server.
    http::start_http_server().await?;

    Ok(())
}
