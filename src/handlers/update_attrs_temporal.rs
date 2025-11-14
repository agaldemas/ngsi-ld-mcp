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

/// Auto-generated unified parameters struct for `/update_attrs_temporal` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct UpdateAttrsTemporalParams {
    // DEBUG_P_NAME: attr_id
    #[schemars(
        description = r#"Name of the attribute for which detailed information is to be retrieved.
The Fully Qualified Name (FQN) as well as the short name can be used,
given that the latter is part of the JSON-LD @context provided.
 (query param)"#
    )]
    pub attr_id: String,
    // DEBUG_P_NAME: created_at
    #[schemars(
        description = r#"It is defined as the temporal Property at which the Entity, Property or Relationship was entered into an NGSI-LD system. Entity creation timestamp. See clause 4.8. (body property)"#
    )]
    pub created_at: Option<String>,
    // DEBUG_P_NAME: deleted_at
    #[schemars(
        description = r#"It is defined as the temporal Property at which the Entity, Property or Relationship was deleted from an NGSI-LD system. Entity deletion timestamp. See clause 4.8. It is only used in notifications reporting deletions and in the Temporal Representation of Entities (clause 4.5.6), Properties (clause 4.5.7), Relationships (clause 4.5.8) and LanguageProperties (clause 5.2.32). (body property)"#
    )]
    pub deleted_at: Option<String>,
    // DEBUG_P_NAME: entity_id
    #[schemars(
        description = r#"Id (URI) of the Entity to be retrieved, updated or deleted. (query param)"#
    )]
    pub entity_id: String,
    // DEBUG_P_NAME: id
    #[schemars(description = r#"Entity id. (body property)"#)]
    pub id: Option<String>,
    // DEBUG_P_NAME: instance_id
    #[schemars(
        description = r#"Id (URI) identifying a particular Attribute instance. (query param)"#
    )]
    pub instance_id: String,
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
    // DEBUG_P_NAME: local
    #[schemars(
        description = r#"6.3.18 Limiting Distributed Operations. If local=true then no Context Source Registrations shall be
considered as matching to avoid cascading distributed operations (see clause 4.3.6.4).

The parameter described in this clause limits the execution of an operation to a local Context Source 
or Context Broker (clause 5.5.13).
 (query param)"#
    )]
    pub local: Option<bool>,
    // DEBUG_P_NAME: location
    #[schemars(description = r#"5.2.7 NGSI-LD GeoProperty. (body property)"#)]
    pub location: Option<serde_json::Value>,
    // DEBUG_P_NAME: modified_at
    #[schemars(
        description = r#"It is defined as the temporal Property at which the Entity, Property or Relationship was last modified in an NGSI-LD system, e.g. in order to correct a previously entered incorrect value. Entity last modification timestamp. See clause 4.8. (body property)"#
    )]
    pub modified_at: Option<String>,
    // DEBUG_P_NAME: ngsild_tenant
    #[schemars(
        description = r#"6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted.
 (query param)"#
    )]
    pub ngsild_tenant: Option<String>,
    // DEBUG_P_NAME: observation_space
    #[schemars(description = r#"5.2.7 NGSI-LD GeoProperty. (body property)"#)]
    pub observation_space: Option<serde_json::Value>,
    // DEBUG_P_NAME: operation_space
    #[schemars(description = r#"5.2.7 NGSI-LD GeoProperty. (body property)"#)]
    pub operation_space: Option<serde_json::Value>,
    // DEBUG_P_NAME: r#type
    #[schemars(
        description = r#"Entity Type(s). Both short hand string(s) (type name) or URI(s) are allowed. (body property)"#
    )]
    pub r#type: Option<String>,
    // DEBUG_P_NAME: scope
    #[schemars(description = r#"Scope. (body property)"#)]
    pub scope: Option<String>,
    // DEBUG_P_NAME: via
    #[schemars(description = r#"6.3.18 Limiting Distributed Operations

If present, the listing of previously encountered Context Sources supplied is used when determining 
matching registrations. HTTP Via Header (IETF RFC 7230).

Any Context Broker implementation passing a distributed operation request onward to another Context Source 
shall send an additional field value on the Via header field using its own unique Context Source "hostAlias" 
(see clause 5.2.40) as the pseudonym.
 (query param)"#)]
    pub via: Option<String>,
}

// Implement Endpoint for generic handler
impl Endpoint for UpdateAttrsTemporalParams {
    fn path() -> &'static str {
        "/temporal/entities/{entityId}/attrs/{attrId}/{instanceId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        // Parameter is required, so it's not an Option
        let val = &self.attr_id;
        params.insert("attrId".to_string(), val.to_string());
        // Parameter is required, so it's not an Option
        let val = &self.entity_id;
        params.insert("entityId".to_string(), val.to_string());
        // Parameter is required, so it's not an Option
        let val = &self.instance_id;
        params.insert("instanceId".to_string(), val.to_string());
        if let Some(val) = &self.link {
            params.insert("Link".to_string(), val.to_string());
        }
        if let Some(val) = &self.local {
            params.insert("local".to_string(), val.to_string());
        }
        if let Some(val) = &self.ngsild_tenant {
            params.insert("NGSILD-Tenant".to_string(), val.to_string());
        }
        if let Some(val) = &self.via {
            params.insert("Via".to_string(), val.to_string());
        }
        params
    }
}

impl UpdateAttrsTemporalParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
    /// Extract request body properties for REST API calls
    /// Returns a serde_json::Value::Object with original OpenAPI property names as keys.
    pub fn to_request_body_json(&self) -> Result<serde_json::Value, serde_json::Error> {
        let mut body_map = serde_json::Map::new();
        if let Some(val) = &self.created_at {
            body_map.insert("createdAt".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.deleted_at {
            body_map.insert("deletedAt".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.id {
            body_map.insert("id".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.location {
            body_map.insert("location".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.modified_at {
            body_map.insert("modifiedAt".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.observation_space {
            body_map.insert("observationSpace".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.operation_space {
            body_map.insert("operationSpace".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.r#type {
            body_map.insert("r#type".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.scope {
            body_map.insert("scope".to_string(), serde_json::to_value(val)?);
        }
        Ok(serde_json::Value::Object(body_map))
    }
}

// Removed UpdateAttrsTemporalRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct UpdateAttrsTemporalResponse(pub serde_json::Value);

impl IntoContents for UpdateAttrsTemporalResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![
            Content::json(self)
                .expect("Failed to serialize UpdateAttrsTemporalResponse to Content"),
        ]
    }
}

/// `/temporal/entities/{entityId}/attrs/{attrId}/{instanceId}` endpoint handler
/// Attribute Instance update
/// 5.6.14 Partial Update Attribute instance in Temporal Representation of an Entity. This operation allows modifying a specific Attribute (Property or Relationship) instance, identified by its instanceId, of a Temporal Representation of an Entity. This operation enables the correction of wrong information that could have been previously added to the Temporal Representation of an Entity.
#[doc = r#" - `entityId` (String, optional): Id (URI) of the Entity to be retrieved, updated or deleted. - `attrId` (String, optional): Name of the attribute for which detailed information is to be retrieved. The Fully Qualified Name (FQN) as well as the short name can be used, given that the latter is part of the JSON-LD @context provided. - `instanceId` (String, optional): Id (URI) identifying a particular Attribute instance. - `local` (bool, optional): 6.3.18 Limiting Distributed Operations. If local=true then no Context Source Registrations shall be considered as matching to avoid cascading distributed operations (see clause 4.3.6.4). The parameter described in this clause limits the execution of an operation to a local Context Source or Context Broker (clause 5.5.13). - `Link` (String, optional): 6.3.5 JSON-LD @context resolution In summary, from a developer's perspective, for POST, PATCH and PUT operations, if MIME type is \"application/ld+json\", then the associated @context shall be provided only as part of the request payload body. Likewise, if MIME type is \"application/json\", then the associated @context shall be provided only by using the JSON-LD Link header. No mixes are allowed, i.e. mixing options shall result in HTTP response errors. Implementations should provide descriptive error messages when these situations arise. In contrast, GET and DELETE operations always take their input @context from the JSON-LD Link Header. - `NGSILD-Tenant` (String, optional): 6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted. - `Via` (String, optional): 6.3.18 Limiting Distributed Operations If present, the listing of previously encountered Context Sources supplied is used when determining matching registrations. HTTP Via Header (IETF RFC 7230). Any Context Broker implementation passing a distributed operation request onward to another Context Source shall send an additional field value on the Via header field using its own unique Context Source \"hostAlias\" (see clause 5.2.40) as the pseudonym."#]
#[doc = r#"Verb: GET
Path: /temporal/entities/{entityId}/attrs/{attrId}/{instanceId}
Parameters: UpdateAttrsTemporalParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Temporal Context Information Provision"#]
pub async fn update_attrs_temporal_handler(
    config: &Config,
    params: &UpdateAttrsTemporalParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "update_attrs_temporal",
        method = "PATCH",
        path = "/temporal/entities/{entityId}/attrs/{attrId}/{instanceId}",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "update_attrs_temporal",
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
        endpoint = "update_attrs_temporal"
    );
    let request_body = Some(params.to_request_body_json().map_err(|e| {
        error!("Failed to serialize request body: {}", e);
        agenterra_rmcp::Error::internal_error(format!("Serialization failed: {e}"), None)
    })?);
    let resp = get_endpoint_response::<_, UpdateAttrsTemporalResponse>(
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
                endpoint = "update_attrs_temporal",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "update_attrs_temporal", error = ?e);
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
        let params = UpdateAttrsTemporalParams {
            attr_id: "test_value".to_string(),
            created_at: None,
            deleted_at: None,
            entity_id: "test_value".to_string(),
            id: None,
            instance_id: "test_value".to_string(),
            link: None,
            local: None,
            location: None,
            modified_at: None,
            ngsild_tenant: None,
            observation_space: None,
            operation_space: None,
            r#type: None,
            scope: None,
            via: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
