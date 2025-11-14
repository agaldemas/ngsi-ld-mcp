//! Auto-generated handler for `/temporal/entities/{entityId}/attrs/{attrId}/{instanceId}` endpoint.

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

/// Auto-generated unified parameters struct for `/modify_entity_temporal_attr_instance` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct ModifyEntityTemporalAttrInstanceParams {
    // DEBUG_P_NAME: attr_id
    #[schemars(description = r#"Attribute Id (query param)"#)]
    pub attr_id: Option<String>,
    // DEBUG_P_NAME: entity_id
    #[schemars(description = r#"Entity Id (query param)"#)]
    pub entity_id: Option<String>,
    // DEBUG_P_NAME: instance_id
    #[schemars(description = r#"Instance Id (query param)"#)]
    pub instance_id: Option<String>,
}

// Implement Endpoint for generic handler
impl Endpoint for ModifyEntityTemporalAttrInstanceParams {
    fn path() -> &'static str {
        "/temporal/entities/{entityId}/attrs/{attrId}/{instanceId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        if let Some(val) = &self.attr_id {
            params.insert("attrId".to_string(), val.to_string());
        }
        if let Some(val) = &self.entity_id {
            params.insert("entityId".to_string(), val.to_string());
        }
        if let Some(val) = &self.instance_id {
            params.insert("instanceId".to_string(), val.to_string());
        }
        params
    }
}

impl ModifyEntityTemporalAttrInstanceParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed ModifyEntityTemporalAttrInstanceRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct ModifyEntityTemporalAttrInstanceResponse(pub serde_json::Value);

impl IntoContents for ModifyEntityTemporalAttrInstanceResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![
            Content::json(self)
                .expect("Failed to serialize ModifyEntityTemporalAttrInstanceResponse to Content"),
        ]
    }
}

/// `/temporal/entities/{entityId}/attrs/{attrId}/{instanceId}` endpoint handler
///
/// Allows modifying a specific Attribute (Property or Relationship) instance, identified by its instanceId, of a Temporal Representation of an Entity.
#[doc = r#" - `entityId` (String, optional): Entity Id - `attrId` (String, optional): Attribute Id - `instanceId` (String, optional): Instance Id"#]
#[doc = r#"Verb: GET
Path: /temporal/entities/{entityId}/attrs/{attrId}/{instanceId}
Parameters: ModifyEntityTemporalAttrInstanceParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Temporal Evolution"#]
pub async fn modify_entity_temporal_attr_instance_handler(
    config: &Config,
    params: &ModifyEntityTemporalAttrInstanceParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "modify_entity_temporal_attr_instance",
        method = "PATCH",
        path = "/temporal/entities/{entityId}/attrs/{attrId}/{instanceId}",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "modify_entity_temporal_attr_instance",
        method = "PATCH",
        path = "/temporal/entities/{entityId}/attrs/{attrId}/{instanceId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "modify_entity_temporal_attr_instance"
    );
    let request_body = None;
    let resp = get_endpoint_response::<_, ModifyEntityTemporalAttrInstanceResponse>(
        config,
        params,
        "PATCH",
        request_body,
    )
    .await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "modify_entity_temporal_attr_instance",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "modify_entity_temporal_attr_instance", error = ?e);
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
        let params = ModifyEntityTemporalAttrInstanceParams {
            attr_id: None,
            entity_id: None,
            instance_id: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
