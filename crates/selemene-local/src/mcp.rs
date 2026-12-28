//! `selemene mcp`: the engines as two MCP tools over stdio.
//!
//! Standard output carries protocol messages only; anything for a person goes
//! to standard error.

use crate::{ephemeris::EphemerisStatus, inputs::COMMON_NOTE, LocalEngines};
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock, JsonObject},
    schemars, tool, tool_handler, tool_router,
    transport::stdio,
    ErrorData as McpError, ServerHandler, ServiceExt,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;

/// The MCP server: the local engines, the level it runs as, and where its
/// ephemeris data comes from.
#[derive(Clone)]
pub struct SelemeneServer {
    engines: Arc<LocalEngines>,
    level: u8,
    ephemeris: EphemerisStatus,
}

/// Arguments of the `calculate` tool.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CalculateParams {
    /// Engine id from `list_engines`, for example "panchanga".
    pub engine: String,
    /// Request body: optional `birth_data` (date, time, latitude, longitude,
    /// timezone, name), `current_time`, `location` and `options`. The fields
    /// each engine reads are in `list_engines`.
    pub input: JsonObject,
}

#[tool_router]
impl SelemeneServer {
    pub fn new(engines: Arc<LocalEngines>, level: u8, ephemeris: EphemerisStatus) -> Self {
        Self {
            engines,
            level,
            ephemeris,
        }
    }

    #[tool(
        description = "List the Selemene engines that run on this machine, with the input fields each one reads. Call this before calculate.",
        annotations(
            title = "List Selemene engines",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    async fn list_engines(&self) -> Result<CallToolResult, McpError> {
        Ok(CallToolResult::structured(json!({
            "engines": self.engines.list(),
            "input_shape": COMMON_NOTE,
            "level": self.level,
            "ephemeris": self.ephemeris,
        })))
    }

    #[tool(
        description = "Calculate one Selemene engine on this machine from a date, time and place. Nothing is sent anywhere and nothing is stored. Returns the same JSON as the hosted calculate route: the engine's result, a witness prompt, metadata and provenance.",
        annotations(
            title = "Calculate a Selemene engine",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    async fn calculate(
        &self,
        Parameters(CalculateParams { engine, input }): Parameters<CalculateParams>,
    ) -> Result<CallToolResult, McpError> {
        match self
            .engines
            .calculate(&engine, Value::Object(input), self.level)
            .await
        {
            Ok(response) => {
                let value = serde_json::to_value(&response)
                    .map_err(|error| McpError::internal_error(error.to_string(), None))?;
                Ok(CallToolResult::structured(value))
            }
            // A refused or failed calculation is a tool result the caller can
            // read and correct, not a protocol failure.
            Err(error) => Ok(CallToolResult::error(vec![ContentBlock::text(
                json!({ "error": error }).to_string(),
            )])),
        }
    }
}

#[tool_handler(
    name = "selemene",
    instructions = "Selemene engines, computed on this machine: no key, no server, nothing stored. Call list_engines to see each engine's input fields, then calculate."
)]
impl ServerHandler for SelemeneServer {}

/// Serve the tools on stdin and stdout until the client disconnects.
pub async fn serve(server: SelemeneServer) -> Result<(), String> {
    let service = server
        .serve(stdio())
        .await
        .map_err(|error| format!("could not start the MCP server: {error}"))?;
    service
        .waiting()
        .await
        .map_err(|error| format!("the MCP server stopped unexpectedly: {error}"))?;
    Ok(())
}
