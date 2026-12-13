//! Test harness only, not part of the shipped binary: serves the binary's own
//! `FafServer` over rmcp's Streamable HTTP so the MCP conformance suite, which
//! reaches servers by URL, can run against it. The released server is stdio only.
//!
//!   cargo run --example conformance_http
//!   npx -y @modelcontextprotocol/conformance@0.2.0-alpha.12 server \
//!     --url http://127.0.0.1:8001/mcp --scenario sep-2640-skills-enumeration
//!
//! This file holds only module declarations and transport setup; every handler
//! is the binary's code in `src/`.

#![allow(dead_code)]

#[path = "../src/agents.rs"]
mod agents;
#[path = "../src/app_type.rs"]
mod app_type;
#[path = "../src/dna.rs"]
mod dna;
#[path = "../src/inject.rs"]
mod inject;
#[path = "../src/intent.rs"]
mod intent;
#[path = "../src/interview.rs"]
mod interview;
#[path = "../src/server.rs"]
mod server;
#[path = "../src/setup.rs"]
mod setup;
#[path = "../src/skills.rs"]
mod skills;
#[path = "../src/tools.rs"]
mod tools;

use std::sync::Arc;

use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let addr = std::env::var("CONFORMANCE_ADDR").unwrap_or_else(|_| "127.0.0.1:8001".into());
    let service = StreamableHttpService::new(
        || Ok(server::FafServer::new()),
        Arc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default(),
    );
    let app = axum::Router::new().nest_service("/mcp", service);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    eprintln!("conformance harness: http://{addr}/mcp");
    axum::serve(listener, app).await?;
    Ok(())
}
