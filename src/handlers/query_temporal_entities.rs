//! Auto-generated handler for `/query_temporal_entities` endpoint.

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

/// Auto-generated unified parameters struct for `/query_temporal_entities` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct QueryTemporalEntitiesParams {
    #[schemars(description = r#"Comma separated list of URIs to be retrieved (query param)"#)]
    pub id: Option<String>,
    #[schemars(
        description = r#"Regular expression that must be matched by Entity ids (query param)"#
    )]
    pub id_pattern: Option<String>,
    #[schemars(
        description = r#"Comma separated list of Entity type names to be retrieved (query param)"#
    )]
    pub r#type: Option<String>,
    #[schemars(
        description = r#"Comma separated list of attribute names (properties or relationships) to be retrieved (query param)"#
    )]
    pub attrs: Option<String>,
    #[schemars(description = r#"A query expression, composed of a list of statements
separated by `;`, i.e., q=statement1;statement2;statement3.
See [Simple Query Language specification](#simple_query_language). (query param)"#)]
    pub q: Option<String>,
    #[schemars(description = r#"Geo-relationship (query param)"#)]
    pub georel: Option<serde_json::Value>,
    #[schemars(description = r#"Geometry (query param)"#)]
    pub geometry: Option<String>,
    #[schemars(description = r#"Coordinates serialized as a string (query param)"#)]
    pub coordinates: Option<serde_json::Value>,
    #[schemars(
        description = r#"The name of the property that contains the geo-spatial data that will be used to resolve the geoquery (query param)"#
    )]
    pub geoproperty: Option<String>,
    #[schemars(description = r#"Time relationship (query param)"#)]
    pub timerel: Option<String>,
    #[schemars(
        description = r#"The name of the property that contains the temporal data that will be used to resolve the temporal query (query param)"#
    )]
    pub timeproperty: Option<String>,
    #[schemars(description = r#"start time for temporal query (query param)"#)]
    pub time: Option<String>,
    #[schemars(description = r#"end time for temporal query (query param)"#)]
    pub end_time: Option<String>,
    #[schemars(description = r#"Context Source Filter (query param)"#)]
    pub csf: Option<String>,
    #[schemars(description = r#"Pagination limit (query param)"#)]
    pub limit: Option<i32>,
    #[schemars(description = r#"Options dictionary (query param)"#)]
    pub options: Option<String>,
    #[schemars(description = r#"Only retrieve last N instances (query param)"#)]
    pub last_n: Option<i32>,
}

// Implement Endpoint for generic handler
impl Endpoint for QueryTemporalEntitiesParams {
    fn path() -> &'static str {
        "/temporal/entities/"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        if let Some(val) = &self.id {
            params.insert("id".to_string(), val.to_string());
        }
        if let Some(val) = &self.id_pattern {
            params.insert("idPattern".to_string(), val.to_string());
        }
        if let Some(val) = &self.r#type {
            params.insert("type".to_string(), val.to_string());
        }
        if let Some(val) = &self.attrs {
            params.insert("attrs".to_string(), val.to_string());
        }
        if let Some(val) = &self.q {
            params.insert("q".to_string(), val.to_string());
        }
        if let Some(val) = &self.georel {
            params.insert("georel".to_string(), val.to_string());
        }
        if let Some(val) = &self.geometry {
            params.insert("geometry".to_string(), val.to_string());
        }
        if let Some(val) = &self.coordinates {
            params.insert("coordinates".to_string(), val.to_string());
        }
        if let Some(val) = &self.geoproperty {
            params.insert("geoproperty".to_string(), val.to_string());
        }
        if let Some(val) = &self.timerel {
            params.insert("timerel".to_string(), val.to_string());
        }
        if let Some(val) = &self.timeproperty {
            params.insert("timeproperty".to_string(), val.to_string());
        }
        if let Some(val) = &self.time {
            params.insert("time".to_string(), val.to_string());
        }
        if let Some(val) = &self.end_time {
            params.insert("endTime".to_string(), val.to_string());
        }
        if let Some(val) = &self.csf {
            params.insert("csf".to_string(), val.to_string());
        }
        if let Some(val) = &self.limit {
            params.insert("limit".to_string(), val.to_string());
        }
        if let Some(val) = &self.options {
            params.insert("options".to_string(), val.to_string());
        }
        if let Some(val) = &self.last_n {
            params.insert("lastN".to_string(), val.to_string());
        }
        params
    }
}

impl QueryTemporalEntitiesParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed QueryTemporalEntitiesRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct QueryTemporalEntitiesResponse(pub serde_json::Value);

impl IntoContents for QueryTemporalEntitiesResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![
            Content::json(self)
                .expect("Failed to serialize QueryTemporalEntitiesResponse to Content"),
        ]
    }
}

/// `/temporal/entities/` endpoint handler
///
/// Query temporal evolution of Entities from an NGSI-LD system
#[doc = r#" - `id` (String, optional): Comma separated list of URIs to be retrieved - `idPattern` (String, optional): Regular expression that must be matched by Entity ids - `type` (String, optional): Comma separated list of Entity type names to be retrieved - `attrs` (String, optional): Comma separated list of attribute names (properties or relationships) to be retrieved - `q` (String, optional): A query expression, composed of a list of statements separated by `;`, i.e., q=statement1;statement2;statement3. See &#91;Simple Query Language specification&#93;(#simple_query_language). - `georel` (serde_json::Value, optional): Geo-relationship - `geometry` (String, optional): Geometry - `coordinates` (serde_json::Value, optional): Coordinates serialized as a string - `geoproperty` (String, optional): The name of the property that contains the geo-spatial data that will be used to resolve the geoquery - `timerel` (String, optional): Time relationship - `timeproperty` (String, optional): The name of the property that contains the temporal data that will be used to resolve the temporal query - `time` (String, optional): start time for temporal query - `endTime` (String, optional): end time for temporal query - `csf` (String, optional): Context Source Filter - `limit` (i32, optional): Pagination limit - `options` (String, optional): Options dictionary - `lastN` (i32, optional): Only retrieve last N instances"#]
#[doc = r#"Verb: GET
Path: /temporal/entities/
Parameters: QueryTemporalEntitiesParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Temporal Evolution"#]
pub async fn query_temporal_entities_handler(
    config: &Config,
    params: &QueryTemporalEntitiesParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "query_temporal_entities",
        method = "GET",
        path = "/temporal/entities/",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "query_temporal_entities",
        method = "GET",
        path = "/temporal/entities/",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "query_temporal_entities"
    );
    let request_body = None;
    let resp = get_endpoint_response::<_, QueryTemporalEntitiesResponse>(
        config,
        params,
        "GET",
        request_body,
    )
    .await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "query_temporal_entities",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "query_temporal_entities", error = ?e);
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
        let params = QueryTemporalEntitiesParams {
            id: None,
            id_pattern: None,
            r#type: None,
            attrs: None,
            q: None,
            georel: None,
            geometry: None,
            coordinates: None,
            geoproperty: None,
            timerel: None,
            timeproperty: None,
            time: None,
            end_time: None,
            csf: None,
            limit: None,
            options: None,
            last_n: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
