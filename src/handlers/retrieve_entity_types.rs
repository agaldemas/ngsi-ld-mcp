//! Auto-generated handler for `/retrieve_entity_types` endpoint.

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

/// Auto-generated unified parameters struct for `/retrieve_entity_types` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct RetrieveEntityTypesParams {}

// Implement Endpoint for generic handler
impl Endpoint for RetrieveEntityTypesParams {
    fn path() -> &'static str {
        "/types"
    }

    fn get_params(&self) -> HashMap<String, String> {
        HashMap::new()
    }
}

impl RetrieveEntityTypesParams {}

// Removed RetrieveEntityTypesRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct RetrieveEntityTypesResponse(pub serde_json::Value);

impl IntoContents for RetrieveEntityTypesResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![
            Content::json(self)
                .expect("Failed to serialize RetrieveEntityTypesResponse to Content"),
        ]
    }
}

/// `/types` endpoint handler
/// Retrieve available entity types
/// 5.7.5 Retrieve Available Entity Types. This operation allows retrieving a list of NGSI-LD entity types for which entity instances exist within the NGSI-LD system. 5.7.6 Retrieve Details of Available Entity Types. This operation allows retrieving a list with a detailed representation of NGSI-LD entity types for which entity instances exist within the NGSI-LD system.
#[doc = r#"Verb: GET
Path: /types
Parameters: RetrieveEntityTypesParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Context Information Consumption"#]
pub async fn retrieve_entity_types_handler(
    config: &Config,
    params: &RetrieveEntityTypesParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "retrieve_entity_types",
        method = "GET",
        path = "/types",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "retrieve_entity_types",
        method = "GET",
        path = "/types",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "retrieve_entity_types"
    );
    let request_body = None;
    let resp = get_endpoint_response::<_, RetrieveEntityTypesResponse>(
        config,
        params,
        "GET",
        request_body,
    )
    .await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "retrieve_entity_types",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "retrieve_entity_types", error = ?e);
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
        let params = RetrieveEntityTypesParams {};
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
