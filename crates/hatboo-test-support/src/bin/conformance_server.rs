//! Minimal MCP stdio server for the conformance smoke test.
//!
//! Implements the tools the `tools_call` conformance scenario exercises.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities};
use rmcp::transport::stdio;
use rmcp::{
    tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler, ServiceExt,
};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
struct AddNumbersInput {
    /// First addend.
    a: f64,
    /// Second addend.
    b: f64,
}

#[derive(Clone, Default)]
struct ConformanceServer {
    tool_router: rmcp::handler::server::router::tool::ToolRouter<Self>,
}

#[tool_router]
impl ConformanceServer {
    fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Add two numbers", annotations(read_only_hint = true))]
    fn add_numbers(
        &self,
        Parameters(AddNumbersInput { a, b }): Parameters<AddNumbersInput>,
    ) -> Result<CallToolResult, McpError> {
        Ok(CallToolResult::success(vec![ContentBlock::text(
            (a + b).to_string(),
        )]))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for ConformanceServer {
    fn get_info(&self) -> rmcp::model::ServerConfig {
        rmcp::model::InitializeResult::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("hatboo-conformance", "1.0.0"))
            .with_instructions("Minimal server for the MCP conformance smoke test.")
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ConformanceServer::new()
        .serve(stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}
