//! Auto-generated handler for `/retrieve_entity_type_info` endpoint.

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

/// Auto-generated unified parameters struct for `/retrieve_entity_type_info` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct RetrieveEntityTypeInfoParams {}

// Implement Endpoint for generic handler
impl Endpoint for RetrieveEntityTypeInfoParams {
    fn path() -> &'static str {
        "/types/{type}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        HashMap::new()
    }
}

impl RetrieveEntityTypeInfoParams {}

// Removed RetrieveEntityTypeInfoRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct RetrieveEntityTypeInfoResponse(pub serde_json::Value);

impl IntoContents for RetrieveEntityTypeInfoResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![
            Content::json(self)
                .expect("Failed to serialize RetrieveEntityTypeInfoResponse to Content"),
        ]
    }
}

/// `/types/{type}` endpoint handler
/// Details about available entity type
/// 5.7.7 Retrieve Available Entity Type information. This operation allows retrieving detailed entity type information about a specified NGSI-LD entity type for which entity instances exist within the NGSI-LD system. The detailed representation includes the type name (as short name if available in the provided @context), the count of available entity instances and details about attributes that existing instances of this entity type have, including their name (as short name if available in the provided @context) and a list of types the attribute can have (e.g. Property, Relationship or GeoProperty).
#[doc = r#"Verb: GET
Path: /types/{type}
Parameters: RetrieveEntityTypeInfoParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Context Information Consumption"#]
pub async fn retrieve_entity_type_info_handler(
    config: &Config,
    params: &RetrieveEntityTypeInfoParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "retrieve_entity_type_info",
        method = "GET",
        path = "/types/{type}",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "retrieve_entity_type_info",
        method = "GET",
        path = "/types/{type}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "retrieve_entity_type_info"
    );
    let request_body = None;
    let resp = get_endpoint_response::<_, RetrieveEntityTypeInfoResponse>(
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
                endpoint = "retrieve_entity_type_info",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "retrieve_entity_type_info", error = ?e);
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
        let params = RetrieveEntityTypeInfoParams {};
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
