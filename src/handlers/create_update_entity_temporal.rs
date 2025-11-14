//! Auto-generated handler for `/temporal/entities/` endpoint.

// Internal imports (std, crate)
use crate::common::*;
use crate::config::Config;

// External imports (alphabetized)
use agenterra_rmcp::handler::server::tool::IntoCallToolResult;
use agenterra_rmcp::model::*;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, error, info, warn};
use utoipa::ToSchema;

/// Auto-generated unified parameters struct for `/create_update_entity_temporal` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct CreateUpdateEntityTemporalParams {
    /// The request body data (no validation - context broker will handle it)
    pub data: Option<serde_json::Value>,
}

// Implement Endpoint for generic handler
impl Endpoint for CreateUpdateEntityTemporalParams {
    fn path() -> &'static str {
        "/temporal/entities/"
    }

    fn get_params(&self) -> HashMap<String, String> {
        HashMap::new()
    }
}

impl CreateUpdateEntityTemporalParams {}

// Removed CreateUpdateEntityTemporalRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct CreateUpdateEntityTemporalResponse(pub serde_json::Value);

impl IntoContents for CreateUpdateEntityTemporalResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![
            Content::json(self)
                .expect("Failed to serialize CreateUpdateEntityTemporalResponse to Content"),
        ]
    }
}

/// `/temporal/entities/` endpoint handler
///
/// Create or update temporal representation of an Entity within an NGSI-LD system
#[doc = r#"Verb: GET
Path: /temporal/entities/
Parameters: CreateUpdateEntityTemporalParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Temporal Evolution"#]
pub async fn create_update_entity_temporal_handler(
    config: &Config,
    params: &CreateUpdateEntityTemporalParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "create_update_entity_temporal",
        method = "POST",
        path = "/temporal/entities/",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "create_update_entity_temporal",
        method = "POST",
        path = "/temporal/entities/",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "create_update_entity_temporal"
    );
    let request_body = params.data.clone();
    let resp = get_endpoint_response::<_, CreateUpdateEntityTemporalResponse>(
        config,
        params,
        "POST",
        request_body,
    )
    .await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "create_update_entity_temporal",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "create_update_entity_temporal", error = ?e);
        }
    }

    // Log outgoing API request as structured JSON
    resp.and_then(|r| r.into_call_tool_result())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json;
    #[test]
    fn test_parameters_struct_serialization() {
        let params = CreateUpdateEntityTemporalParams { data: None };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
