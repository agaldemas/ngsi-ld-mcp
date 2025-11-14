//! Auto-generated handler for `/entities/{entityId}` endpoint.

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

/// Auto-generated unified parameters struct for `/retrieve_entity_by_id` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct RetrieveEntityByIdParams {
    // DEBUG_P_NAME: attrs
    #[schemars(
        description = r#"Comma separated list of attribute names (properties or relationships) to be retrieved (query param)"#
    )]
    pub attrs: Option<String>,
    // DEBUG_P_NAME: entity_id
    #[schemars(description = r#"Entity Id (query param)"#)]
    pub entity_id: Option<String>,
    // DEBUG_P_NAME: options
    #[schemars(description = r#"Options dictionary (query param)"#)]
    pub options: Option<String>,
    // DEBUG_P_NAME: r#type
    #[schemars(description = r#"Entity Type (query param)"#)]
    pub r#type: Option<String>,
}

// Implement Endpoint for generic handler
impl Endpoint for RetrieveEntityByIdParams {
    fn path() -> &'static str {
        "/entities/{entityId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        if let Some(val) = &self.attrs {
            params.insert("attrs".to_string(), val.to_string());
        }
        if let Some(val) = &self.entity_id {
            params.insert("entityId".to_string(), val.to_string());
        }
        if let Some(val) = &self.options {
            params.insert("options".to_string(), val.to_string());
        }
        if let Some(val) = &self.r#type {
            params.insert("type".to_string(), val.to_string());
        }
        params
    }
}

impl RetrieveEntityByIdParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed RetrieveEntityByIdRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct RetrieveEntityByIdResponse(pub serde_json::Value);

impl IntoContents for RetrieveEntityByIdResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![
            Content::json(self).expect("Failed to serialize RetrieveEntityByIdResponse to Content"),
        ]
    }
}

/// `/entities/{entityId}` endpoint handler
///
/// Retrieve an specific Entity from an NGSI-LD system. It's possible to specify the Entity attributes to be retrieved by using query parameters
#[doc = r#" - `entityId` (String, optional): Entity Id - `attrs` (String, optional): Comma separated list of attribute names (properties or relationships) to be retrieved - `type` (String, optional): Entity Type - `options` (String, optional): Options dictionary"#]
#[doc = r#"Verb: GET
Path: /entities/{entityId}
Parameters: RetrieveEntityByIdParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Context Information"#]
pub async fn retrieve_entity_by_id_handler(
    config: &Config,
    params: &RetrieveEntityByIdParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "retrieve_entity_by_id",
        method = "GET",
        path = "/entities/{entityId}",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "retrieve_entity_by_id",
        method = "GET",
        path = "/entities/{entityId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "retrieve_entity_by_id"
    );
    let request_body = None;
    let resp =
        get_endpoint_response::<_, RetrieveEntityByIdResponse>(config, params, "GET", request_body)
            .await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "retrieve_entity_by_id",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "retrieve_entity_by_id", error = ?e);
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
        let params = RetrieveEntityByIdParams {
            attrs: None,
            entity_id: None,
            options: None,
            r#type: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
