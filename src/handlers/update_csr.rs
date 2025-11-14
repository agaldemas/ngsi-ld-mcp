//! Auto-generated handler for `/csourceRegistrations/{registrationId}` endpoint.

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

/// Auto-generated unified parameters struct for `/update_csr` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct UpdateCsrParams {
    // DEBUG_P_NAME: context_source_alias
    #[schemars(
        description = r#"(Schema for 'contextSourceAlias' truncated due to max depth limit of 2) (body property)"#
    )]
    pub context_source_alias: Option<serde_json::Value>,
    // DEBUG_P_NAME: context_source_info
    #[schemars(
        description = r#"(Schema for 'contextSourceInfo' truncated due to max depth limit of 2) (body property)"#
    )]
    pub context_source_info: Option<serde_json::Value>,
    // DEBUG_P_NAME: created_at
    #[schemars(
        description = r#"(Schema for 'createdAt' truncated due to max depth limit of 2) (body property)"#
    )]
    pub created_at: Option<serde_json::Value>,
    // DEBUG_P_NAME: dataset_id
    #[schemars(
        description = r#"(Schema for 'datasetId' truncated due to max depth limit of 2) (body property)"#
    )]
    pub dataset_id: Option<serde_json::Value>,
    // DEBUG_P_NAME: deleted_at
    #[schemars(
        description = r#"(Schema for 'deletedAt' truncated due to max depth limit of 2) (body property)"#
    )]
    pub deleted_at: Option<serde_json::Value>,
    // DEBUG_P_NAME: description
    #[schemars(
        description = r#"(Schema for 'description' truncated due to max depth limit of 2) (body property)"#
    )]
    pub description: Option<serde_json::Value>,
    // DEBUG_P_NAME: endpoint
    #[schemars(
        description = r#"(Schema for 'endpoint' truncated due to max depth limit of 2) (body property)"#
    )]
    pub endpoint: Option<serde_json::Value>,
    // DEBUG_P_NAME: expires_at
    #[schemars(
        description = r#"(Schema for 'expiresAt' truncated due to max depth limit of 2) (body property)"#
    )]
    pub expires_at: Option<serde_json::Value>,
    // DEBUG_P_NAME: id
    #[schemars(
        description = r#"(Schema for 'id' truncated due to max depth limit of 2) (body property)"#
    )]
    pub id: Option<serde_json::Value>,
    // DEBUG_P_NAME: information
    #[schemars(
        description = r#"(Schema for 'information' truncated due to max depth limit of 2) (body property)"#
    )]
    pub information: Option<serde_json::Value>,
    // DEBUG_P_NAME: last_failure
    #[schemars(
        description = r#"(Schema for 'lastFailure' truncated due to max depth limit of 2) (body property)"#
    )]
    pub last_failure: Option<serde_json::Value>,
    // DEBUG_P_NAME: last_success
    #[schemars(
        description = r#"(Schema for 'lastSuccess' truncated due to max depth limit of 2) (body property)"#
    )]
    pub last_success: Option<serde_json::Value>,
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
    // DEBUG_P_NAME: location
    #[schemars(
        description = r#"(Schema for 'location' truncated due to max depth limit of 2) (body property)"#
    )]
    pub location: Option<serde_json::Value>,
    // DEBUG_P_NAME: management
    #[schemars(
        description = r#"(Schema for 'management' truncated due to max depth limit of 2) (body property)"#
    )]
    pub management: Option<serde_json::Value>,
    // DEBUG_P_NAME: management_interval
    #[schemars(
        description = r#"(Schema for 'managementInterval' truncated due to max depth limit of 2) (body property)"#
    )]
    pub management_interval: Option<serde_json::Value>,
    // DEBUG_P_NAME: mode
    #[schemars(
        description = r#"(Schema for 'mode' truncated due to max depth limit of 2) (body property)"#
    )]
    pub mode: Option<serde_json::Value>,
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
    // DEBUG_P_NAME: observation_interval
    #[schemars(
        description = r#"(Schema for 'observationInterval' truncated due to max depth limit of 2) (body property)"#
    )]
    pub observation_interval: Option<serde_json::Value>,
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
    // DEBUG_P_NAME: operations
    #[schemars(
        description = r#"(Schema for 'operations' truncated due to max depth limit of 2) (body property)"#
    )]
    pub operations: Option<serde_json::Value>,
    // DEBUG_P_NAME: r#type
    #[schemars(
        description = r#"(Schema for 'type' truncated due to max depth limit of 2) (body property)"#
    )]
    pub r#type: Option<serde_json::Value>,
    // DEBUG_P_NAME: refresh_rate
    #[schemars(
        description = r#"(Schema for 'refreshRate' truncated due to max depth limit of 2) (body property)"#
    )]
    pub refresh_rate: Option<serde_json::Value>,
    // DEBUG_P_NAME: registration_id
    #[schemars(description = r#"Id (URI) of the context source registration. (query param)"#)]
    pub registration_id: String,
    // DEBUG_P_NAME: registration_name
    #[schemars(
        description = r#"(Schema for 'registrationName' truncated due to max depth limit of 2) (body property)"#
    )]
    pub registration_name: Option<serde_json::Value>,
    // DEBUG_P_NAME: scope
    #[schemars(
        description = r#"(Schema for 'scope' truncated due to max depth limit of 2) (body property)"#
    )]
    pub scope: Option<serde_json::Value>,
    // DEBUG_P_NAME: status
    #[schemars(
        description = r#"(Schema for 'status' truncated due to max depth limit of 2) (body property)"#
    )]
    pub status: Option<serde_json::Value>,
    // DEBUG_P_NAME: tenant
    #[schemars(
        description = r#"(Schema for 'tenant' truncated due to max depth limit of 2) (body property)"#
    )]
    pub tenant: Option<serde_json::Value>,
    // DEBUG_P_NAME: times_failed
    #[schemars(
        description = r#"(Schema for 'timesFailed' truncated due to max depth limit of 2) (body property)"#
    )]
    pub times_failed: Option<serde_json::Value>,
    // DEBUG_P_NAME: times_sent
    #[schemars(
        description = r#"(Schema for 'timesSent' truncated due to max depth limit of 2) (body property)"#
    )]
    pub times_sent: Option<serde_json::Value>,
}

// Implement Endpoint for generic handler
impl Endpoint for UpdateCsrParams {
    fn path() -> &'static str {
        "/csourceRegistrations/{registrationId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        if let Some(val) = &self.link {
            params.insert("Link".to_string(), val.to_string());
        }
        if let Some(val) = &self.ngsild_tenant {
            params.insert("NGSILD-Tenant".to_string(), val.to_string());
        } // Parameter is required, so it's not an Option
        let val = &self.registration_id;
        params.insert("registrationId".to_string(), val.to_string());
        params
    }
}

impl UpdateCsrParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
    /// Extract request body properties for REST API calls
    /// Returns a serde_json::Value::Object with original OpenAPI property names as keys.
    pub fn to_request_body_json(&self) -> Result<serde_json::Value, serde_json::Error> {
        let mut body_map = serde_json::Map::new();
        if let Some(val) = &self.context_source_alias {
            body_map.insert("contextSourceAlias".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.context_source_info {
            body_map.insert("contextSourceInfo".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.created_at {
            body_map.insert("createdAt".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.dataset_id {
            body_map.insert("datasetId".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.deleted_at {
            body_map.insert("deletedAt".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.description {
            body_map.insert("description".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.endpoint {
            body_map.insert("endpoint".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.expires_at {
            body_map.insert("expiresAt".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.id {
            body_map.insert("id".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.information {
            body_map.insert("information".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.last_failure {
            body_map.insert("lastFailure".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.last_success {
            body_map.insert("lastSuccess".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.location {
            body_map.insert("location".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.management {
            body_map.insert("management".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.management_interval {
            body_map.insert("managementInterval".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.mode {
            body_map.insert("mode".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.modified_at {
            body_map.insert("modifiedAt".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.observation_interval {
            body_map.insert(
                "observationInterval".to_string(),
                serde_json::to_value(val)?,
            );
        }
        if let Some(val) = &self.observation_space {
            body_map.insert("observationSpace".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.operation_space {
            body_map.insert("operationSpace".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.operations {
            body_map.insert("operations".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.r#type {
            body_map.insert("r#type".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.refresh_rate {
            body_map.insert("refreshRate".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.registration_name {
            body_map.insert("registrationName".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.scope {
            body_map.insert("scope".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.status {
            body_map.insert("status".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.tenant {
            body_map.insert("tenant".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.times_failed {
            body_map.insert("timesFailed".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.times_sent {
            body_map.insert("timesSent".to_string(), serde_json::to_value(val)?);
        }
        Ok(serde_json::Value::Object(body_map))
    }
}

// Removed UpdateCsrRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct UpdateCsrResponse(pub serde_json::Value);

impl IntoContents for UpdateCsrResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize UpdateCsrResponse to Content")]
    }
}

/// `/csourceRegistrations/{registrationId}` endpoint handler
/// Csource registration update by id
/// 5.9.3 Update Context Source Registration. This operation allows updating a Context Source Registration in an NGSI-LD system.
#[doc = r#" - `registrationId` (String, optional): Id (URI) of the context source registration. - `Link` (String, optional): 6.3.5 JSON-LD @context resolution In summary, from a developer's perspective, for POST, PATCH and PUT operations, if MIME type is \"application/ld+json\", then the associated @context shall be provided only as part of the request payload body. Likewise, if MIME type is \"application/json\", then the associated @context shall be provided only by using the JSON-LD Link header. No mixes are allowed, i.e. mixing options shall result in HTTP response errors. Implementations should provide descriptive error messages when these situations arise. In contrast, GET and DELETE operations always take their input @context from the JSON-LD Link Header. - `NGSILD-Tenant` (String, optional): 6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted."#]
#[doc = r#"Verb: GET
Path: /csourceRegistrations/{registrationId}
Parameters: UpdateCsrParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Context Source Registration"#]
pub async fn update_csr_handler(
    config: &Config,
    params: &UpdateCsrParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "update_csr",
        method = "PATCH",
        path = "/csourceRegistrations/{registrationId}",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "update_csr",
        method = "PATCH",
        path = "/csourceRegistrations/{registrationId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "update_csr"
    );
    let request_body = Some(params.to_request_body_json().map_err(|e| {
        error!("Failed to serialize request body: {}", e);
        agenterra_rmcp::Error::internal_error(format!("Serialization failed: {e}"), None)
    })?);
    let resp =
        get_endpoint_response::<_, UpdateCsrResponse>(config, params, "PATCH", request_body).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "update_csr",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "update_csr", error = ?e);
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
        let params = UpdateCsrParams {
            context_source_alias: None,
            context_source_info: None,
            created_at: None,
            dataset_id: None,
            deleted_at: None,
            description: None,
            endpoint: None,
            expires_at: None,
            id: None,
            information: None,
            last_failure: None,
            last_success: None,
            link: None,
            location: None,
            management: None,
            management_interval: None,
            mode: None,
            modified_at: None,
            ngsild_tenant: None,
            observation_interval: None,
            observation_space: None,
            operation_space: None,
            operations: None,
            r#type: None,
            refresh_rate: None,
            registration_id: "test_value".to_string(),
            registration_name: None,
            scope: None,
            status: None,
            tenant: None,
            times_failed: None,
            times_sent: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
