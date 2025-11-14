//! Auto-generated handler for `/entities/{entityId}/attrs/` endpoint.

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

/// Auto-generated unified parameters struct for `/append_entity_attrs` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct AppendEntityAttrsParams {
    // DEBUG_P_NAME: entity_id
    #[schemars(description = r#"Entity Id (query param)"#)]
    pub entity_id: Option<String>,
    // DEBUG_P_NAME: options
    #[schemars(
        description = r#"Indicates that no attribute overwrite shall be performed (query param)"#
    )]
    pub options: Option<String>,
    /// The request body data (no validation - context broker will handle it)
    pub data: Option<serde_json::Value>,
}

// Implement Endpoint for generic handler
impl Endpoint for AppendEntityAttrsParams {
    fn path() -> &'static str {
        "/entities/{entityId}/attrs/"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        if let Some(val) = &self.entity_id {
            params.insert("entityId".to_string(), val.to_string());
        }
        if let Some(val) = &self.options {
            params.insert("options".to_string(), val.to_string());
        }
        params
    }
}

impl AppendEntityAttrsParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed AppendEntityAttrsRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct AppendEntityAttrsResponse(pub serde_json::Value);

impl IntoContents for AppendEntityAttrsResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize AppendEntityAttrsResponse to Content")]
    }
}

/// `/entities/{entityId}/attrs/` endpoint handler
///
/// Append new Entity attributes to an existing Entity within an NGSI-LD system
#[doc = r#" - `entityId` (String, optional): Entity Id - `options` (String, optional): Indicates that no attribute overwrite shall be performed"#]
#[doc = r#"Verb: GET
Path: /entities/{entityId}/attrs/
Parameters: AppendEntityAttrsParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Context Information"#]
pub async fn append_entity_attrs_handler(
    config: &Config,
    params: &AppendEntityAttrsParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "append_entity_attrs",
        method = "POST",
        path = "/entities/{entityId}/attrs/",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "append_entity_attrs",
        method = "POST",
        path = "/entities/{entityId}/attrs/",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "append_entity_attrs"
    );
    let request_body = params.data.clone();
    let resp =
        get_endpoint_response::<_, AppendEntityAttrsResponse>(config, params, "POST", request_body)
            .await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "append_entity_attrs",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "append_entity_attrs", error = ?e);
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
        let params = AppendEntityAttrsParams {
            entity_id: None,
            options: None,
            data: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
