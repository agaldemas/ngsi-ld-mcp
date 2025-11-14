//! Auto-generated handler for `/entities/{entityId}/attrs` endpoint.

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

/// Auto-generated unified parameters struct for `/append_attrs` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct AppendAttrsParams {
    // DEBUG_P_NAME: created_at
    #[schemars(
        description = r#"(Schema for 'createdAt' truncated due to max depth limit of 2) (body property)"#
    )]
    pub created_at: Option<serde_json::Value>,
    // DEBUG_P_NAME: deleted_at
    #[schemars(
        description = r#"(Schema for 'deletedAt' truncated due to max depth limit of 2) (body property)"#
    )]
    pub deleted_at: Option<serde_json::Value>,
    // DEBUG_P_NAME: entity_id
    #[schemars(
        description = r#"Id (URI) of the Entity to be retrieved, updated or deleted. (query param)"#
    )]
    pub entity_id: String,
    // DEBUG_P_NAME: id
    #[schemars(
        description = r#"(Schema for 'id' truncated due to max depth limit of 2) (body property)"#
    )]
    pub id: Option<serde_json::Value>,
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
    #[schemars(
        description = r#"(Schema for 'location' truncated due to max depth limit of 2) (body property)"#
    )]
    pub location: Option<serde_json::Value>,
    // DEBUG_P_NAME: modified_at
    #[schemars(
        description = r#"(Schema for 'modifiedAt' truncated due to max depth limit of 2) (body property)"#
    )]
    pub modified_at: Option<serde_json::Value>,
    // DEBUG_P_NAME: ngsild_tenant
    #[schemars(
        description = r#"6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted.
 (query param)"#
    )]
    pub ngsild_tenant: Option<String>,
    // DEBUG_P_NAME: observation_space
    #[schemars(
        description = r#"(Schema for 'observationSpace' truncated due to max depth limit of 2) (body property)"#
    )]
    pub observation_space: Option<serde_json::Value>,
    // DEBUG_P_NAME: operation_space
    #[schemars(
        description = r#"(Schema for 'operationSpace' truncated due to max depth limit of 2) (body property)"#
    )]
    pub operation_space: Option<serde_json::Value>,
    // DEBUG_P_NAME: options
    #[schemars(description = r#"Query parameter"#)]
    pub options: Option<Vec<String>>,
    // DEBUG_P_NAME: r#type_b
    #[schemars(
        description = r#"(Schema for 'type' truncated due to max depth limit of 2) (body property)"#
    )]
    pub r#type_b: Option<serde_json::Value>,
    // DEBUG_P_NAME: r#type_q
    #[schemars(
        description = r#"Selection of Entity Types as per clause 4.17. "*" is also allowed as a value and local is 
implicitly set to true and shall not be explicitly set to false.
 (query param)"#
    )]
    pub r#type_q: Option<String>,
    // DEBUG_P_NAME: scope
    #[schemars(
        description = r#"(Schema for 'scope' truncated due to max depth limit of 2) (body property)"#
    )]
    pub scope: Option<serde_json::Value>,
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
impl Endpoint for AppendAttrsParams {
    fn path() -> &'static str {
        "/entities/{entityId}/attrs"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        // Parameter is required, so it's not an Option
        let val = &self.entity_id;
        params.insert("entityId".to_string(), val.to_string());
        if let Some(val) = &self.link {
            params.insert("Link".to_string(), val.to_string());
        }
        if let Some(val) = &self.local {
            params.insert("local".to_string(), val.to_string());
        }
        if let Some(val) = &self.ngsild_tenant {
            params.insert("NGSILD-Tenant".to_string(), val.to_string());
        }
        if let Some(val) = &self.options {
            // Handle array parameters by joining values with commas
            // This creates query strings like: ?tags=tag1,tag2,tag3
            // Server must split by comma to reconstruct the array
            params.insert("options".to_string(), val.join(","));
        }
        if let Some(val) = &self.r#type_q {
            params.insert("type".to_string(), val.to_string());
        }
        if let Some(val) = &self.via {
            params.insert("Via".to_string(), val.to_string());
        }
        params
    }
}

impl AppendAttrsParams {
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
        if let Some(val) = &self.r#type_b {
            body_map.insert("r#type".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.scope {
            body_map.insert("scope".to_string(), serde_json::to_value(val)?);
        }
        Ok(serde_json::Value::Object(body_map))
    }
}

// Removed AppendAttrsRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct AppendAttrsResponse(pub serde_json::Value);

impl IntoContents for AppendAttrsResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize AppendAttrsResponse to Content")]
    }
}

/// `/entities/{entityId}/attrs` endpoint handler
/// Append Attributes to Entity
/// 5.6.3 Append Entity Attributes. This operation allows modifying an NGSI-LD Entity by adding new attributes (Properties or Relationships).
#[doc = r#" - `entityId` (String, optional): Id (URI) of the Entity to be retrieved, updated or deleted. - `type` (String, optional): Selection of Entity Types as per clause 4.17. \"*\" is also allowed as a value and local is implicitly set to true and shall not be explicitly set to false. - `options` (Vec<String>, optional): No description - `local` (bool, optional): 6.3.18 Limiting Distributed Operations. If local=true then no Context Source Registrations shall be considered as matching to avoid cascading distributed operations (see clause 4.3.6.4). The parameter described in this clause limits the execution of an operation to a local Context Source or Context Broker (clause 5.5.13). - `Link` (String, optional): 6.3.5 JSON-LD @context resolution In summary, from a developer's perspective, for POST, PATCH and PUT operations, if MIME type is \"application/ld+json\", then the associated @context shall be provided only as part of the request payload body. Likewise, if MIME type is \"application/json\", then the associated @context shall be provided only by using the JSON-LD Link header. No mixes are allowed, i.e. mixing options shall result in HTTP response errors. Implementations should provide descriptive error messages when these situations arise. In contrast, GET and DELETE operations always take their input @context from the JSON-LD Link Header. - `NGSILD-Tenant` (String, optional): 6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted. - `Via` (String, optional): 6.3.18 Limiting Distributed Operations If present, the listing of previously encountered Context Sources supplied is used when determining matching registrations. HTTP Via Header (IETF RFC 7230). Any Context Broker implementation passing a distributed operation request onward to another Context Source shall send an additional field value on the Via header field using its own unique Context Source \"hostAlias\" (see clause 5.2.40) as the pseudonym."#]
#[doc = r#"Verb: GET
Path: /entities/{entityId}/attrs
Parameters: AppendAttrsParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Context Information Provision"#]
pub async fn append_attrs_handler(
    config: &Config,
    params: &AppendAttrsParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "append_attrs",
        method = "POST",
        path = "/entities/{entityId}/attrs",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "append_attrs",
        method = "POST",
        path = "/entities/{entityId}/attrs",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "append_attrs"
    );
    let request_body = Some(params.to_request_body_json().map_err(|e| {
        error!("Failed to serialize request body: {}", e);
        agenterra_rmcp::Error::internal_error(format!("Serialization failed: {e}"), None)
    })?);
    let resp =
        get_endpoint_response::<_, AppendAttrsResponse>(config, params, "POST", request_body).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "append_attrs",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "append_attrs", error = ?e);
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
        let params = AppendAttrsParams {
            created_at: None,
            deleted_at: None,
            entity_id: "test_value".to_string(),
            id: None,
            link: None,
            local: None,
            location: None,
            modified_at: None,
            ngsild_tenant: None,
            observation_space: None,
            operation_space: None,
            options: None,
            r#type_b: None,
            r#type_q: None,
            scope: None,
            via: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
