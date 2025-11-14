//! Auto-generated handler for `/temporal/entities/{entityId}/attrs/{attrId}` endpoint.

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

/// Auto-generated unified parameters struct for `/delete_attrs_temporal` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct DeleteAttrsTemporalParams {
    // DEBUG_P_NAME: attr_id
    #[schemars(
        description = r#"Name of the attribute for which detailed information is to be retrieved.
The Fully Qualified Name (FQN) as well as the short name can be used,
given that the latter is part of the JSON-LD @context provided.
 (query param)"#
    )]
    pub attr_id: String,
    // DEBUG_P_NAME: dataset_id
    #[schemars(
        description = r#"Specifies the datasetIds of the Attribute instances to be selected for each matched Attribute as per clause 4.5.5, 
or the datasetId of the dataset to be deleted.
 (query param)"#
    )]
    pub dataset_id: Option<String>,
    // DEBUG_P_NAME: delete_all
    #[schemars(
        description = r#"If true, all attribute instances are deleted. Otherwise (default) only the Attribute instance specified
by the datasetId is deleted. In case neither the deleteAll flag nor a datasetId is present,
the default Attribute instance is deleted.
 (query param)"#
    )]
    pub delete_all: Option<bool>,
    // DEBUG_P_NAME: entity_id
    #[schemars(
        description = r#"Id (URI) of the Entity to be retrieved, updated or deleted. (query param)"#
    )]
    pub entity_id: String,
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
    // DEBUG_P_NAME: ngsild_tenant
    #[schemars(
        description = r#"6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted.
 (query param)"#
    )]
    pub ngsild_tenant: Option<String>,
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
impl Endpoint for DeleteAttrsTemporalParams {
    fn path() -> &'static str {
        "/temporal/entities/{entityId}/attrs/{attrId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        // Parameter is required, so it's not an Option
        let val = &self.attr_id;
        params.insert("attrId".to_string(), val.to_string());
        if let Some(val) = &self.dataset_id {
            params.insert("datasetId".to_string(), val.to_string());
        }
        if let Some(val) = &self.delete_all {
            params.insert("deleteAll".to_string(), val.to_string());
        } // Parameter is required, so it's not an Option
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
        if let Some(val) = &self.via {
            params.insert("Via".to_string(), val.to_string());
        }
        params
    }
}

impl DeleteAttrsTemporalParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed DeleteAttrsTemporalRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct DeleteAttrsTemporalResponse(pub serde_json::Value);

impl IntoContents for DeleteAttrsTemporalResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![
            Content::json(self)
                .expect("Failed to serialize DeleteAttrsTemporalResponse to Content"),
        ]
    }
}

/// `/temporal/entities/{entityId}/attrs/{attrId}` endpoint handler
/// Attribute from Temporal Representation of Entity deletion
/// 5.6.13 Delete Attributes from Temporal Representation of an Entity. This operation allows deleting an Attribute (Property or Relationship) of the Temporal Representation of an Entity. The Attribute itself and all its children shall be deleted.
#[doc = r#" - `entityId` (String, optional): Id (URI) of the Entity to be retrieved, updated or deleted. - `attrId` (String, optional): Name of the attribute for which detailed information is to be retrieved. The Fully Qualified Name (FQN) as well as the short name can be used, given that the latter is part of the JSON-LD @context provided. - `deleteAll` (bool, optional): If true, all attribute instances are deleted. Otherwise (default) only the Attribute instance specified by the datasetId is deleted. In case neither the deleteAll flag nor a datasetId is present, the default Attribute instance is deleted. - `datasetId` (String, optional): Specifies the datasetIds of the Attribute instances to be selected for each matched Attribute as per clause 4.5.5, or the datasetId of the dataset to be deleted. - `local` (bool, optional): 6.3.18 Limiting Distributed Operations. If local=true then no Context Source Registrations shall be considered as matching to avoid cascading distributed operations (see clause 4.3.6.4). The parameter described in this clause limits the execution of an operation to a local Context Source or Context Broker (clause 5.5.13). - `Link` (String, optional): 6.3.5 JSON-LD @context resolution In summary, from a developer's perspective, for POST, PATCH and PUT operations, if MIME type is \"application/ld+json\", then the associated @context shall be provided only as part of the request payload body. Likewise, if MIME type is \"application/json\", then the associated @context shall be provided only by using the JSON-LD Link header. No mixes are allowed, i.e. mixing options shall result in HTTP response errors. Implementations should provide descriptive error messages when these situations arise. In contrast, GET and DELETE operations always take their input @context from the JSON-LD Link Header. - `NGSILD-Tenant` (String, optional): 6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted. - `Via` (String, optional): 6.3.18 Limiting Distributed Operations If present, the listing of previously encountered Context Sources supplied is used when determining matching registrations. HTTP Via Header (IETF RFC 7230). Any Context Broker implementation passing a distributed operation request onward to another Context Source shall send an additional field value on the Via header field using its own unique Context Source \"hostAlias\" (see clause 5.2.40) as the pseudonym."#]
#[doc = r#"Verb: GET
Path: /temporal/entities/{entityId}/attrs/{attrId}
Parameters: DeleteAttrsTemporalParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Temporal Context Information Provision"#]
pub async fn delete_attrs_temporal_handler(
    config: &Config,
    params: &DeleteAttrsTemporalParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "delete_attrs_temporal",
        method = "DELETE",
        path = "/temporal/entities/{entityId}/attrs/{attrId}",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "delete_attrs_temporal",
        method = "DELETE",
        path = "/temporal/entities/{entityId}/attrs/{attrId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "delete_attrs_temporal"
    );
    let request_body = None;
    let resp = get_endpoint_response::<_, DeleteAttrsTemporalResponse>(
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
                endpoint = "delete_attrs_temporal",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "delete_attrs_temporal", error = ?e);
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
        let params = DeleteAttrsTemporalParams {
            attr_id: "test_value".to_string(),
            dataset_id: None,
            delete_all: None,
            entity_id: "test_value".to_string(),
            link: None,
            local: None,
            ngsild_tenant: None,
            via: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
