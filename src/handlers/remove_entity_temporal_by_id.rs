//! Auto-generated handler for `/temporal/entities/{entityId}` endpoint.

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

/// Auto-generated unified parameters struct for `/remove_entity_temporal_by_id` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct RemoveEntityTemporalByIdParams {
    // DEBUG_P_NAME: entity_id
    #[schemars(description = r#"Entity Id (query param)"#)]
    pub entity_id: Option<String>,
    // DEBUG_P_NAME: r#type
    #[schemars(description = r#"Entity Type (query param)"#)]
    pub r#type: Option<String>,
}

// Implement Endpoint for generic handler
impl Endpoint for RemoveEntityTemporalByIdParams {
    fn path() -> &'static str {
        "/temporal/entities/{entityId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        if let Some(val) = &self.entity_id {
            params.insert("entityId".to_string(), val.to_string());
        }
        if let Some(val) = &self.r#type {
            params.insert("type".to_string(), val.to_string());
        }
        params
    }
}

impl RemoveEntityTemporalByIdParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed RemoveEntityTemporalByIdRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct RemoveEntityTemporalByIdResponse(pub serde_json::Value);

impl IntoContents for RemoveEntityTemporalByIdResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![
            Content::json(self)
                .expect("Failed to serialize RemoveEntityTemporalByIdResponse to Content"),
        ]
    }
}

/// `/temporal/entities/{entityId}` endpoint handler
///
/// Removes the temporal representation of an Entity from an NGSI-LD system
#[doc = r#" - `entityId` (String, optional): Entity Id - `type` (String, optional): Entity Type"#]
#[doc = r#"Verb: GET
Path: /temporal/entities/{entityId}
Parameters: RemoveEntityTemporalByIdParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Temporal Evolution"#]
pub async fn remove_entity_temporal_by_id_handler(
    config: &Config,
    params: &RemoveEntityTemporalByIdParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "remove_entity_temporal_by_id",
        method = "DELETE",
        path = "/temporal/entities/{entityId}",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "remove_entity_temporal_by_id",
        method = "DELETE",
        path = "/temporal/entities/{entityId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "remove_entity_temporal_by_id"
    );
    let request_body = None;
    let resp = get_endpoint_response::<_, RemoveEntityTemporalByIdResponse>(
        config,
        params,
        "DELETE",
        request_body,
    )
    .await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "remove_entity_temporal_by_id",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "remove_entity_temporal_by_id", error = ?e);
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
        let params = RemoveEntityTemporalByIdParams {
            entity_id: None,
            r#type: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
