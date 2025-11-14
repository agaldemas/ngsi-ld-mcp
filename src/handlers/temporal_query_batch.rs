//! Auto-generated handler for `/temporal/entityOperations/query` endpoint.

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

/// Auto-generated unified parameters struct for `/temporal_query_batch` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct TemporalQueryBatchParams {
    // DEBUG_P_NAME: attrs
    #[schemars(
        description = r#"List of Attributes that shall be matched by Entities in order to be retrieved. If not present all Attributes will be retrieved. A synonym for a combination of the pick and q parameter. DEPRECATED. (body property)"#
    )]
    pub attrs: Option<Vec<String>>,
    // DEBUG_P_NAME: contained_by
    #[schemars(
        description = r#"List of entity ids which have previously been encountered whilst retrieving the Entity Graph. Only applicable if joinLevel is present. Only applicable for the \"Query Entities\" operation (clause 5.7.2). (body property)"#
    )]
    pub contained_by: Option<Vec<String>>,
    // DEBUG_P_NAME: csf
    #[schemars(
        description = r#"Context source filter that shall be matched by Context Source Registrations describing Context Sources to be used for retrieving Entities. (body property)"#
    )]
    pub csf: Option<String>,
    // DEBUG_P_NAME: dataset_id
    #[schemars(
        description = r#"Specifies the datasetIds of the Attribute instances to be selected for each matched Attribute as per clause 4.5.5. Valid URIs, \"@none\" for including the default Attribute instances. (body property)"#
    )]
    pub dataset_id: Option<Vec<String>>,
    // DEBUG_P_NAME: entities
    #[schemars(
        description = r#"Entity ids, id pattern and Entity types that shall be matched by Entities in order to be retrieved. (body property)"#
    )]
    pub entities: Option<Vec<serde_json::Value>>,
    // DEBUG_P_NAME: entity_map
    #[schemars(
        description = r#"If true, the location of the EntityMap used in the operation is returned in the response. Only applicable for the \"Query Entities\" operation (clause 5.7.2). (body property)"#
    )]
    pub entity_map: Option<bool>,
    // DEBUG_P_NAME: geo_q
    #[schemars(
        description = r#"5.2.13 This datatype represents a geoquery used for Subscriptions. (body property)"#
    )]
    pub geo_q: Option<serde_json::Value>,
    // DEBUG_P_NAME: lang
    #[schemars(
        description = r#"Language filter to be applied to the query (clause 4.15). (body property)"#
    )]
    pub lang: Option<String>,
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
    // DEBUG_P_NAME: omit
    #[schemars(
        description = r#"When defined, the specified Entity members are removed from each Entity within the payload. Entity member (\"id\", \"type\", \"scope\" or a projected Attribute name) as a valid attribute projection language string as per clause 4.21). (body property)"#
    )]
    pub omit: Option<Vec<String>>,
    // DEBUG_P_NAME: pick
    #[schemars(
        description = r#"When defined, every Entity within payload body is reduced down to only contain the specified Entity members. Entity member (\"id\", \"type\", \"scope\" or a projected Attribute name) as a valid attribute projection language string as per clause 4.21). (body property)"#
    )]
    pub pick: Option<Vec<String>>,
    // DEBUG_P_NAME: q
    #[schemars(
        description = r#"Query that shall be matched by Entities in order to be retrieved. (body property)"#
    )]
    pub q: Option<String>,
    // DEBUG_P_NAME: r#type
    #[schemars(description = r#"JSON-LD @type. (body property)"#)]
    pub r#type: Option<String>,
    // DEBUG_P_NAME: scope_q
    #[schemars(description = r#"Scope query. (body property)"#)]
    pub scope_q: Option<String>,
    // DEBUG_P_NAME: temporal_q
    #[schemars(
        description = r#"5.2.21 This datatype represents a temporal query. (body property)"#
    )]
    pub temporal_q: Option<serde_json::Value>,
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
impl Endpoint for TemporalQueryBatchParams {
    fn path() -> &'static str {
        "/temporal/entityOperations/query"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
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

impl TemporalQueryBatchParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
    /// Extract request body properties for REST API calls
    /// Returns a serde_json::Value::Object with original OpenAPI property names as keys.
    pub fn to_request_body_json(&self) -> Result<serde_json::Value, serde_json::Error> {
        let mut body_map = serde_json::Map::new();
        if let Some(val) = &self.attrs {
            body_map.insert("attrs".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.contained_by {
            body_map.insert("containedBy".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.csf {
            body_map.insert("csf".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.dataset_id {
            body_map.insert("datasetId".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.entities {
            body_map.insert("entities".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.entity_map {
            body_map.insert("entityMap".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.geo_q {
            body_map.insert("geoQ".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.lang {
            body_map.insert("lang".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.omit {
            body_map.insert("omit".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.pick {
            body_map.insert("pick".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.q {
            body_map.insert("q".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.r#type {
            body_map.insert("r#type".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.scope_q {
            body_map.insert("scopeQ".to_string(), serde_json::to_value(val)?);
        }
        if let Some(val) = &self.temporal_q {
            body_map.insert("temporalQ".to_string(), serde_json::to_value(val)?);
        }
        Ok(serde_json::Value::Object(body_map))
    }
}

// Removed TemporalQueryBatchRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct TemporalQueryBatchResponse(pub serde_json::Value);

impl IntoContents for TemporalQueryBatchResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![
            Content::json(self).expect("Failed to serialize TemporalQueryBatchResponse to Content"),
        ]
    }
}

/// `/temporal/entityOperations/query` endpoint handler
/// Temporal Representation of Entity Query based on POST
/// 5.7.4 Query Temporal Evolution of Entities. This operation allows querying the temporal evolution of Entities present in an NGSI-LD system. It is similar to the operation defined by clause 5.7.2 (Query Entities) with the addition of a temporal query.
#[doc = r#" - `local` (bool, optional): 6.3.18 Limiting Distributed Operations. If local=true then no Context Source Registrations shall be considered as matching to avoid cascading distributed operations (see clause 4.3.6.4). The parameter described in this clause limits the execution of an operation to a local Context Source or Context Broker (clause 5.5.13). - `Link` (String, optional): 6.3.5 JSON-LD @context resolution In summary, from a developer's perspective, for POST, PATCH and PUT operations, if MIME type is \"application/ld+json\", then the associated @context shall be provided only as part of the request payload body. Likewise, if MIME type is \"application/json\", then the associated @context shall be provided only by using the JSON-LD Link header. No mixes are allowed, i.e. mixing options shall result in HTTP response errors. Implementations should provide descriptive error messages when these situations arise. In contrast, GET and DELETE operations always take their input @context from the JSON-LD Link Header. - `NGSILD-Tenant` (String, optional): 6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted. - `Via` (String, optional): 6.3.18 Limiting Distributed Operations If present, the listing of previously encountered Context Sources supplied is used when determining matching registrations. HTTP Via Header (IETF RFC 7230). Any Context Broker implementation passing a distributed operation request onward to another Context Source shall send an additional field value on the Via header field using its own unique Context Source \"hostAlias\" (see clause 5.2.40) as the pseudonym."#]
#[doc = r#"Verb: GET
Path: /temporal/entityOperations/query
Parameters: TemporalQueryBatchParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Temporal Context Information Consumption"#]
pub async fn temporal_query_batch_handler(
    config: &Config,
    params: &TemporalQueryBatchParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "temporal_query_batch",
        method = "POST",
        path = "/temporal/entityOperations/query",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "temporal_query_batch",
        method = "POST",
        path = "/temporal/entityOperations/query",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "temporal_query_batch"
    );
    let request_body = Some(params.to_request_body_json().map_err(|e| {
        error!("Failed to serialize request body: {}", e);
        agenterra_rmcp::Error::internal_error(format!("Serialization failed: {e}"), None)
    })?);
    let resp = get_endpoint_response::<_, TemporalQueryBatchResponse>(
        config,
        params,
        "POST",
        request_body,
    )
    .await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "temporal_query_batch",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "temporal_query_batch", error = ?e);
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
        let params = TemporalQueryBatchParams {
            attrs: None,
            contained_by: None,
            csf: None,
            dataset_id: None,
            entities: None,
            entity_map: None,
            geo_q: None,
            lang: None,
            link: None,
            local: None,
            ngsild_tenant: None,
            omit: None,
            pick: None,
            q: None,
            r#type: None,
            scope_q: None,
            temporal_q: None,
            via: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
