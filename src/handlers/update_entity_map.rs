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

/// Auto-generated unified parameters struct for `/update_entity_map` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct UpdateEntityMapParams {
    // DEBUG_P_NAME: entity_map
    #[schemars(
        description = r#"System generated mapping of Entities to CSourceRegistrations. A set of key-value pairs whose keys shall be strings representing Entity ids and whose values shall be an array holding every CSourceRegistration id which is relevant to the ongoing Context Information Consumption request (see clause 4.21). The key \"@none\" shall be used to refer to an Entity that is held locally. (body property)"#
    )]
    pub entity_map: Option<serde_json::Value>,
    // DEBUG_P_NAME: entity_map_id
    #[schemars(
        description = r#"Id (URI) of the EntityMap to be retrieved, updated or deleted. (query param)"#
    )]
    pub entity_map_id: String,
    // DEBUG_P_NAME: expires_at
    #[schemars(description = r#"Expiration date for the EntityMap. (body property)"#)]
    pub expires_at: Option<String>,
    // DEBUG_P_NAME: id
    #[schemars(description = r#"EntityMap id. (body property)"#)]
    pub id: Option<String>,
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
    // DEBUG_P_NAME: linked_maps
    #[schemars(
        description = r#"System generated mapping of Context CSourceRegistrations to a URI indicating which EntityMaps was used by the Context Source. A set of key-value pairs whose keys shall be strings representing CSourceRegistration ids which are relevant to the ongoing Context Information request and whose values shall represent the associated EntityMap id used by the ContextSource. (body property)"#
    )]
    pub linked_maps: Option<serde_json::Value>,
    // DEBUG_P_NAME: ngsild_tenant
    #[schemars(
        description = r#"6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted.
 (query param)"#
    )]
    pub ngsild_tenant: Option<String>,
    // DEBUG_P_NAME: r#type
    #[schemars(description = r#"Node type. (body property)"#)]
    pub r#type: Option<String>,
}

// Implement Endpoint for generic handler
impl Endpoint for UpdateEntityMapParams {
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

impl UpdateEntityMapParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
    /// Extract request body properties for REST API calls
    /// Returns a serde_json::Value::Object with original OpenAPI property names as keys.
    pub fn to_request_body_json(&self) -> Result<serde_json::Value, serde_json::Error> {
        let mut body_map = serde_json::Map::new();
        if let Some(val) = &self.entity_map {
            body_map.insert("entityMap".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.expires_at {
            body_map.insert("expiresAt".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.id {
            body_map.insert("id".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.linked_maps {
            body_map.insert("linkedMaps".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.r#type {
            body_map.insert("r#type".to_string(), serde_json::to_value(val)?);
        }
        Ok(serde_json::Value::Object(body_map))
    }
}

// Removed UpdateEntityMapRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct UpdateEntityMapResponse(pub serde_json::Value);

impl IntoContents for UpdateEntityMapResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize UpdateEntityMapResponse to Content")]
    }
}

/// `/entityMap/{entityMapId}` endpoint handler
/// EntityMap Update by id
/// 5.14.2 Update EntityMap. This operation allows performing a partial update on an NGSI-LD EntityMap. A partial update only changes the elements provided in the EntityMap, leaving the rest as they are.
#[doc = r#" - `entityMapId` (String, optional): Id (URI) of the EntityMap to be retrieved, updated or deleted. - `Link` (String, optional): 6.3.5 JSON-LD @context resolution In summary, from a developer's perspective, for POST, PATCH and PUT operations, if MIME type is \"application/ld+json\", then the associated @context shall be provided only as part of the request payload body. Likewise, if MIME type is \"application/json\", then the associated @context shall be provided only by using the JSON-LD Link header. No mixes are allowed, i.e. mixing options shall result in HTTP response errors. Implementations should provide descriptive error messages when these situations arise. In contrast, GET and DELETE operations always take their input @context from the JSON-LD Link Header. - `NGSILD-Tenant` (String, optional): 6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted."#]
#[doc = r#"Verb: GET
Path: /entityMap/{entityMapId}
Parameters: UpdateEntityMapParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Entity Map Operations"#]
pub async fn update_entity_map_handler(
    config: &Config,
    params: &UpdateEntityMapParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "update_entity_map",
        method = "PATCH",
        path = "/entityMap/{entityMapId}",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "update_entity_map",
        method = "PATCH",
        path = "/entityMap/{entityMapId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "update_entity_map"
    );
    let request_body = Some(params.to_request_body_json().map_err(|e| {
        error!("Failed to serialize request body: {}", e);
        agenterra_rmcp::Error::internal_error(format!("Serialization failed: {e}"), None)
    })?);
    let resp =
        get_endpoint_response::<_, UpdateEntityMapResponse>(config, params, "PATCH", request_body)
            .await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "update_entity_map",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "update_entity_map", error = ?e);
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
        let params = UpdateEntityMapParams {
            entity_map: None,
            entity_map_id: "test_value".to_string(),
            expires_at: None,
            id: None,
            link: None,
            linked_maps: None,
            ngsild_tenant: None,
            r#type: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
