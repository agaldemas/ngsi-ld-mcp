//! Auto-generated handler for `/entityMap/{entityMapId}` endpoint.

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

/// Auto-generated unified parameters struct for `/delete_entity_map` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct DeleteEntityMapParams {
    // DEBUG_P_NAME: entity_map_id
    #[schemars(
        description = r#"Id (URI) of the EntityMap to be retrieved, updated or deleted. (query param)"#
    )]
    pub entity_map_id: String,
    // DEBUG_P_NAME: link
    #[schemars(description = r#"6.3.5 JSON-LD @context resolution

In summary, from a developer's perspective, for POST, PATCH and PUT operations,
if MIME type is "application/ld+json", then the associated @context shall be provided
only as part of the request payload body. Likewise, if MIME type is "application/json",
then the associated @context shall be provided only by using the JSON-LD Link header.
No mixes are allowed, i.e. mixing options shall result in HTTP response errors.
Implementations should provide descriptive error messages when these situations arise.

In contrast, GET and DELETE operations always take their input @context from the JSON-LD Link Header.
 (query param)"#)]
    pub link: Option<String>,
    // DEBUG_P_NAME: ngsild_tenant
    #[schemars(
        description = r#"6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted.
 (query param)"#
    )]
    pub ngsild_tenant: Option<String>,
}

// Implement Endpoint for generic handler
impl Endpoint for DeleteEntityMapParams {
    fn path() -> &'static str {
        "/entityMap/{entityMapId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        // Parameter is required, so it's not an Option
        let val = &self.entity_map_id;
        params.insert("entityMapId".to_string(), val.to_string());
        if let Some(val) = &self.link {
            params.insert("Link".to_string(), val.to_string());
        }
        if let Some(val) = &self.ngsild_tenant {
            params.insert("NGSILD-Tenant".to_string(), val.to_string());
        }
        params
    }
}

impl DeleteEntityMapParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed DeleteEntityMapRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct DeleteEntityMapResponse(pub serde_json::Value);

impl IntoContents for DeleteEntityMapResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize DeleteEntityMapResponse to Content")]
    }
}

/// `/entityMap/{entityMapId}` endpoint handler
/// EntityMap Deletion by id
/// 5.14.3 Delete EntityMap. This operation allows deleting an NGSI-LD EntityMap.
#[doc = r#" - `entityMapId` (String, optional): Id (URI) of the EntityMap to be retrieved, updated or deleted. - `Link` (String, optional): 6.3.5 JSON-LD @context resolution In summary, from a developer's perspective, for POST, PATCH and PUT operations, if MIME type is \"application/ld+json\", then the associated @context shall be provided only as part of the request payload body. Likewise, if MIME type is \"application/json\", then the associated @context shall be provided only by using the JSON-LD Link header. No mixes are allowed, i.e. mixing options shall result in HTTP response errors. Implementations should provide descriptive error messages when these situations arise. In contrast, GET and DELETE operations always take their input @context from the JSON-LD Link Header. - `NGSILD-Tenant` (String, optional): 6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted."#]
#[doc = r#"Verb: GET
Path: /entityMap/{entityMapId}
Parameters: DeleteEntityMapParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Entity Map Operations"#]
pub async fn delete_entity_map_handler(
    config: &Config,
    params: &DeleteEntityMapParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "delete_entity_map",
        method = "DELETE",
        path = "/entityMap/{entityMapId}",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "delete_entity_map",
        method = "DELETE",
        path = "/entityMap/{entityMapId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "delete_entity_map"
    );
    let request_body = None;
    let resp =
        get_endpoint_response::<_, DeleteEntityMapResponse>(config, params, "DELETE", request_body)
            .await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "delete_entity_map",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "delete_entity_map", error = ?e);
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
        let params = DeleteEntityMapParams {
            entity_map_id: "test_value".to_string(),
            link: None,
            ngsild_tenant: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
