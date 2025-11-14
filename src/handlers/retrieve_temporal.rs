//! Auto-generated handler for `/temporal/entities/{entityId}` endpoint.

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

/// Auto-generated unified parameters struct for `/retrieve_temporal` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct RetrieveTemporalParams {
    // DEBUG_P_NAME: aggr_methods
    #[schemars(
        description = r#"4.5.19.1 Aggregated Temporal Representation of an Entity.

Comma separated list of aggregation methods.

Only applicable if aggregatedValues is present in the options parameter.
 (query param)"#
    )]
    pub aggr_methods: Option<String>,
    // DEBUG_P_NAME: aggr_period_duration
    #[schemars(
        description = r#"If not specified, it defaults to a duration of 0 seconds and is interpreted as a duration spanning
the whole time range specified by the temporal query.

Only applicable if aggregatedValues is present in the options parameter.
 (query param)"#
    )]
    pub aggr_period_duration: Option<String>,
    // DEBUG_P_NAME: attrs
    #[schemars(
        description = r#"List of Attributes to be matched by the Entity and included in the response. If the Entity does not
have any of the Attributes in attrs, then a 404 Not Found shall be retrieved. If attrs is not
specified, no matching is performed and all Attributes related to the Entity shall be retrieved.

A synonym for a combination of the pick and q parameters. DEPRECATED.
Each String is an Attribute (Property or Relationship) name.
 (query param)"#
    )]
    pub attrs: Option<Vec<String>>,
    // DEBUG_P_NAME: dataset_id
    #[schemars(
        description = r#"Specifies the datasetIds of the Attribute instances to be selected for each matched Attribute as per clause 4.5.5, 
or the datasetId of the dataset to be deleted.
 (query param)"#
    )]
    pub dataset_id: Option<String>,
    // DEBUG_P_NAME: end_time_at
    #[schemars(
        description = r#"It shall be a DateTime. Cardinality shall be 1 if timerel is equal to "between".
String representing the endTimeAt parameter as defined by clause 4.11.
 (query param)"#
    )]
    pub end_time_at: Option<String>,
    // DEBUG_P_NAME: entity_id
    #[schemars(
        description = r#"Id (URI) of the Entity to be retrieved, updated or deleted. (query param)"#
    )]
    pub entity_id: String,
    // DEBUG_P_NAME: format
    #[schemars(description = r#"Query parameter"#)]
    pub format: Option<String>,
    // DEBUG_P_NAME: lang
    #[schemars(
        description = r#"It is used to reduce languageMaps to a string or string array property in a single preferred language.
 (query param)"#
    )]
    pub lang: Option<String>,
    // DEBUG_P_NAME: last_n
    #[schemars(
        description = r#"Only the last n instances, per Attribute, per Entity (under the specified time interval) shall be retrieved.
 (query param)"#
    )]
    pub last_n: Option<i32>,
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
        description = r#"Each String is an Entity member ("id", "type", "scope" or a projected Attribute name). 
When defined, the listed Entity members are removed from each Entity within the payload.
 (query param)"#
    )]
    pub omit: Option<Vec<String>>,
    // DEBUG_P_NAME: options_q
    #[schemars(description = r#"Query parameter"#)]
    pub options_q: Option<Vec<String>>,
    // DEBUG_P_NAME: options_q_1
    #[schemars(description = r#"Query parameter"#)]
    pub options_q_1: Option<Vec<String>>,
    // DEBUG_P_NAME: pick
    #[schemars(
        description = r#"Each String is an Entity member ("id", "type", "scope" or a projected Attribute name).
When defined, every Entity within the payload body is reduced down to only contain 
the listed Entity members.
 (query param)"#
    )]
    pub pick: Option<Vec<String>>,
    // DEBUG_P_NAME: time_at
    #[schemars(
        description = r#"It shall be a DateTime. Cardinality shall be 1 if timerel is present.
String representing the timeAt parameter as defined by clause 4.11.
 (query param)"#
    )]
    pub time_at: Option<String>,
    // DEBUG_P_NAME: timeproperty
    #[schemars(
        description = r#"Allowed values: "observedAt", "createdAt", "modifiedAt" and "deletedAt".
If not specified, the default is "observedAt". (See clause 4.8)
 (query param)"#
    )]
    pub timeproperty: Option<String>,
    // DEBUG_P_NAME: timerel
    #[schemars(description = r#"Allowed values: "before", "after", "between"
 (query param)"#)]
    pub timerel: Option<String>,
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
impl Endpoint for RetrieveTemporalParams {
    fn path() -> &'static str {
        "/temporal/entities/{entityId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        if let Some(val) = &self.aggr_methods {
            params.insert("aggrMethods".to_string(), val.to_string());
        }
        if let Some(val) = &self.aggr_period_duration {
            params.insert("aggrPeriodDuration".to_string(), val.to_string());
        }
        if let Some(val) = &self.attrs {
            // Handle array parameters by joining values with commas
            // This creates query strings like: ?tags=tag1,tag2,tag3
            // Server must split by comma to reconstruct the array
            params.insert("attrs".to_string(), val.join(","));
        }
        if let Some(val) = &self.dataset_id {
            params.insert("datasetId".to_string(), val.to_string());
        }
        if let Some(val) = &self.end_time_at {
            params.insert("endTimeAt".to_string(), val.to_string());
        } // Parameter is required, so it's not an Option
        let val = &self.entity_id;
        params.insert("entityId".to_string(), val.to_string());
        if let Some(val) = &self.format {
            params.insert("format".to_string(), val.to_string());
        }
        if let Some(val) = &self.lang {
            params.insert("lang".to_string(), val.to_string());
        }
        if let Some(val) = &self.last_n {
            params.insert("lastN".to_string(), val.to_string());
        }
        if let Some(val) = &self.link {
            params.insert("Link".to_string(), val.to_string());
        }
        if let Some(val) = &self.local {
            params.insert("local".to_string(), val.to_string());
        }
        if let Some(val) = &self.ngsild_tenant {
            params.insert("NGSILD-Tenant".to_string(), val.to_string());
        }
        if let Some(val) = &self.omit {
            // Handle array parameters by joining values with commas
            // This creates query strings like: ?tags=tag1,tag2,tag3
            // Server must split by comma to reconstruct the array
            params.insert("omit".to_string(), val.join(","));
        }
        if let Some(val) = &self.options_q {
            // Handle array parameters by joining values with commas
            // This creates query strings like: ?tags=tag1,tag2,tag3
            // Server must split by comma to reconstruct the array
            params.insert("options".to_string(), val.join(","));
        }
        if let Some(val) = &self.options_q_1 {
            // Handle array parameters by joining values with commas
            // This creates query strings like: ?tags=tag1,tag2,tag3
            // Server must split by comma to reconstruct the array
            params.insert("options".to_string(), val.join(","));
        }
        if let Some(val) = &self.pick {
            // Handle array parameters by joining values with commas
            // This creates query strings like: ?tags=tag1,tag2,tag3
            // Server must split by comma to reconstruct the array
            params.insert("pick".to_string(), val.join(","));
        }
        if let Some(val) = &self.time_at {
            params.insert("timeAt".to_string(), val.to_string());
        }
        if let Some(val) = &self.timeproperty {
            params.insert("timeproperty".to_string(), val.to_string());
        }
        if let Some(val) = &self.timerel {
            params.insert("timerel".to_string(), val.to_string());
        }
        if let Some(val) = &self.via {
            params.insert("Via".to_string(), val.to_string());
        }
        params
    }
}

impl RetrieveTemporalParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed RetrieveTemporalRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct RetrieveTemporalResponse(pub serde_json::Value);

impl IntoContents for RetrieveTemporalResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize RetrieveTemporalResponse to Content")]
    }
}

/// `/temporal/entities/{entityId}` endpoint handler
/// Temporal Representation of Entity retrieval by id
/// 5.7.3 Retrieve Temporal Evolution of an Entity. This operation allows retrieving the temporal evolution of an NGSI-LD Entity.
#[doc = r#" - `entityId` (String, optional): Id (URI) of the Entity to be retrieved, updated or deleted. - `attrs` (Vec<String>, optional): List of Attributes to be matched by the Entity and included in the response. If the Entity does not have any of the Attributes in attrs, then a 404 Not Found shall be retrieved. If attrs is not specified, no matching is performed and all Attributes related to the Entity shall be retrieved. A synonym for a combination of the pick and q parameters. DEPRECATED. Each String is an Attribute (Property or Relationship) name. - `pick` (Vec<String>, optional): Each String is an Entity member (\"id\", \"type\", \"scope\" or a projected Attribute name). When defined, every Entity within the payload body is reduced down to only contain the listed Entity members. - `omit` (Vec<String>, optional): Each String is an Entity member (\"id\", \"type\", \"scope\" or a projected Attribute name). When defined, the listed Entity members are removed from each Entity within the payload. - `timeproperty` (String, optional): Allowed values: \"observedAt\", \"createdAt\", \"modifiedAt\" and \"deletedAt\". If not specified, the default is \"observedAt\". (See clause 4.8) - `timerel` (String, optional): Allowed values: \"before\", \"after\", \"between\" - `timeAt` (String, optional): It shall be a DateTime. Cardinality shall be 1 if timerel is present. String representing the timeAt parameter as defined by clause 4.11. - `endTimeAt` (String, optional): It shall be a DateTime. Cardinality shall be 1 if timerel is equal to \"between\". String representing the endTimeAt parameter as defined by clause 4.11. - `lastN` (i32, optional): Only the last n instances, per Attribute, per Entity (under the specified time interval) shall be retrieved. - `lang` (String, optional): It is used to reduce languageMaps to a string or string array property in a single preferred language. - `aggrMethods` (String, optional): 4.5.19.1 Aggregated Temporal Representation of an Entity. Comma separated list of aggregation methods. Only applicable if aggregatedValues is present in the options parameter. - `aggrPeriodDuration` (String, optional): If not specified, it defaults to a duration of 0 seconds and is interpreted as a duration spanning the whole time range specified by the temporal query. Only applicable if aggregatedValues is present in the options parameter. - `datasetId` (String, optional): Specifies the datasetIds of the Attribute instances to be selected for each matched Attribute as per clause 4.5.5, or the datasetId of the dataset to be deleted. - `options` (Vec<String>, optional): No description - `format` (String, optional): No description - `options` (Vec<String>, optional): No description - `local` (bool, optional): 6.3.18 Limiting Distributed Operations. If local=true then no Context Source Registrations shall be considered as matching to avoid cascading distributed operations (see clause 4.3.6.4). The parameter described in this clause limits the execution of an operation to a local Context Source or Context Broker (clause 5.5.13). - `Link` (String, optional): 6.3.5 JSON-LD @context resolution In summary, from a developer's perspective, for POST, PATCH and PUT operations, if MIME type is \"application/ld+json\", then the associated @context shall be provided only as part of the request payload body. Likewise, if MIME type is \"application/json\", then the associated @context shall be provided only by using the JSON-LD Link header. No mixes are allowed, i.e. mixing options shall result in HTTP response errors. Implementations should provide descriptive error messages when these situations arise. In contrast, GET and DELETE operations always take their input @context from the JSON-LD Link Header. - `NGSILD-Tenant` (String, optional): 6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted. - `Via` (String, optional): 6.3.18 Limiting Distributed Operations If present, the listing of previously encountered Context Sources supplied is used when determining matching registrations. HTTP Via Header (IETF RFC 7230). Any Context Broker implementation passing a distributed operation request onward to another Context Source shall send an additional field value on the Via header field using its own unique Context Source \"hostAlias\" (see clause 5.2.40) as the pseudonym."#]
#[doc = r#"Verb: GET
Path: /temporal/entities/{entityId}
Parameters: RetrieveTemporalParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Temporal Context Information Consumption"#]
pub async fn retrieve_temporal_handler(
    config: &Config,
    params: &RetrieveTemporalParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "retrieve_temporal",
        method = "GET",
        path = "/temporal/entities/{entityId}",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "retrieve_temporal",
        method = "GET",
        path = "/temporal/entities/{entityId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "retrieve_temporal"
    );
    let request_body = None;
    let resp =
        get_endpoint_response::<_, RetrieveTemporalResponse>(config, params, "GET", request_body)
            .await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "retrieve_temporal",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "retrieve_temporal", error = ?e);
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
        let params = RetrieveTemporalParams {
            aggr_methods: None,
            aggr_period_duration: None,
            attrs: None,
            dataset_id: None,
            end_time_at: None,
            entity_id: "test_value".to_string(),
            format: None,
            lang: None,
            last_n: None,
            link: None,
            local: None,
            ngsild_tenant: None,
            omit: None,
            options_q: None,
            options_q_1: None,
            pick: None,
            time_at: None,
            timeproperty: None,
            timerel: None,
            via: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
