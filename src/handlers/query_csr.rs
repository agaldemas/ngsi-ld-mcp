//! Auto-generated handler for `/csourceRegistrations` endpoint.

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

/// Auto-generated unified parameters struct for `/query_csr` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct QueryCsrParams {
    // DEBUG_P_NAME: attrs
    #[schemars(
        description = r#"List of Attributes to be matched by the Entity and included in the response. If the Entity does not
have any of the Attributes in attrs, then a 404 Not Found shall be retrieved. If attrs is not
specified, no matching is performed and all Attributes related to the Entity shall be retrieved.
 (query param)"#
    )]
    pub attrs: Option<Vec<String>>,
    // DEBUG_P_NAME: coordinates
    #[schemars(
        description = r#"Coordinates serialized as a string as per clause 4.10. It is part of geoquery.
It shall be one if geometry or georel are present.
 (query param)"#
    )]
    pub coordinates: Option<String>,
    // DEBUG_P_NAME: count
    #[schemars(
        description = r#"6.3.13 Counting number of results. If true, then a special HTTP header (NGSILD-Results-Count) is set in
the response. Regardless of how many entities are actually returned (maybe due to the "limit" URI parameter),
the total number of matching results (e.g. number of Entities) is returned.
 (query param)"#
    )]
    pub count: Option<bool>,
    // DEBUG_P_NAME: csf
    #[schemars(description = r#"Context Source filter as per clause 4.9. (query param)"#)]
    pub csf: Option<String>,
    // DEBUG_P_NAME: end_time_at
    #[schemars(
        description = r#"It shall be a DateTime. Cardinality shall be 1 if timerel is equal to "between".
String representing the endTimeAt parameter as defined by clause 4.11.
 (query param)"#
    )]
    pub end_time_at: Option<String>,
    // DEBUG_P_NAME: geometry
    #[schemars(
        description = r#"Geometry as per clause 4.10. It is part of geoquery. It shall be one if geometry or georel are present.
 (query param)"#
    )]
    pub geometry: Option<String>,
    // DEBUG_P_NAME: geometry_property
    #[schemars(
        description = r#"4.5.16.1 Top-level "geometry" field selection algorithm. 
A parameter of the request (named "geometryProperty") may be used to indicate the name of the GeoProperty to be selected. 
If this parameter is not present, then the default name of "location" shall be used.

In the case of GeoJSON Entity representation, this parameter indicates which GeoProperty to use
for the toplevel geometry field.
 (query param)"#
    )]
    pub geometry_property: Option<String>,
    // DEBUG_P_NAME: geoproperty
    #[schemars(
        description = r#"The name of the Property that contains the geospatial data that will be used to resolve the geoquery.
By default, will be location (see clause 4.7). It shall be ignored unless a geoquery is present.
 (query param)"#
    )]
    pub geoproperty: Option<String>,
    // DEBUG_P_NAME: georel
    #[schemars(
        description = r#"Geo relationship as per clause 4.10. It is part of geoquery. It shall be one if
geometry or georel are present.
 (query param)"#
    )]
    pub georel: Option<String>,
    // DEBUG_P_NAME: id
    #[schemars(description = r#"List of entity ids to be retrieved. (query param)"#)]
    pub id: Option<Vec<String>>,
    // DEBUG_P_NAME: id_pattern
    #[schemars(
        description = r#"Regular expression that shall be matched by entity ids. (query param)"#
    )]
    pub id_pattern: Option<String>,
    // DEBUG_P_NAME: lang
    #[schemars(
        description = r#"It is used to reduce languageMaps to a string or string array property in a single preferred language.
 (query param)"#
    )]
    pub lang: Option<String>,
    // DEBUG_P_NAME: limit
    #[schemars(
        description = r#"6.3.10 Pagination behaviour. It defines the limit to the number of NGSI-LD Elements that shall be retrieved
at a maximum as mandated by clause 5.5.9. The value 0 is only allowed in combination with
the count URI parameter.
 (query param)"#
    )]
    pub limit: Option<i32>,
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
 (query param)"#
    )]
    pub local: Option<bool>,
    // DEBUG_P_NAME: ngsild_tenant
    #[schemars(
        description = r#"6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted.
 (query param)"#
    )]
    pub ngsild_tenant: Option<String>,
    // DEBUG_P_NAME: offset
    #[schemars(
        description = r#"it defines the offset to start used with "limit" for managing pagination
 (query param)"#
    )]
    pub offset: Option<i32>,
    // DEBUG_P_NAME: options
    #[schemars(description = r#"Query parameter"#)]
    pub options: Option<Vec<String>>,
    // DEBUG_P_NAME: q
    #[schemars(description = r#"Query as per clause 4.9.
 (query param)"#)]
    pub q: Option<String>,
    // DEBUG_P_NAME: r#type
    #[schemars(description = r#"Selection of Entity Types as per clause 4.17.
 (query param)"#)]
    pub r#type: Option<String>,
    // DEBUG_P_NAME: scope_q
    #[schemars(description = r#"Scope query (see clause 4.19).
 (query param)"#)]
    pub scope_q: Option<String>,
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
}

// Implement Endpoint for generic handler
impl Endpoint for QueryCsrParams {
    fn path() -> &'static str {
        "/csourceRegistrations"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        if let Some(val) = &self.attrs {
            // Handle array parameters by joining values with commas
            // This creates query strings like: ?tags=tag1,tag2,tag3
            // Server must split by comma to reconstruct the array
            params.insert("attrs".to_string(), val.join(","));
        }
        if let Some(val) = &self.coordinates {
            params.insert("coordinates".to_string(), val.to_string());
        }
        if let Some(val) = &self.count {
            params.insert("count".to_string(), val.to_string());
        }
        if let Some(val) = &self.csf {
            params.insert("csf".to_string(), val.to_string());
        }
        if let Some(val) = &self.end_time_at {
            params.insert("endTimeAt".to_string(), val.to_string());
        }
        if let Some(val) = &self.geometry {
            params.insert("geometry".to_string(), val.to_string());
        }
        if let Some(val) = &self.geometry_property {
            params.insert("geometryProperty".to_string(), val.to_string());
        }
        if let Some(val) = &self.geoproperty {
            params.insert("geoproperty".to_string(), val.to_string());
        }
        if let Some(val) = &self.georel {
            params.insert("georel".to_string(), val.to_string());
        }
        if let Some(val) = &self.id {
            // Handle array parameters by joining values with commas
            // This creates query strings like: ?tags=tag1,tag2,tag3
            // Server must split by comma to reconstruct the array
            params.insert("id".to_string(), val.join(","));
        }
        if let Some(val) = &self.id_pattern {
            params.insert("idPattern".to_string(), val.to_string());
        }
        if let Some(val) = &self.lang {
            params.insert("lang".to_string(), val.to_string());
        }
        if let Some(val) = &self.limit {
            params.insert("limit".to_string(), val.to_string());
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
        if let Some(val) = &self.offset {
            params.insert("offset".to_string(), val.to_string());
        }
        if let Some(val) = &self.options {
            // Handle array parameters by joining values with commas
            // This creates query strings like: ?tags=tag1,tag2,tag3
            // Server must split by comma to reconstruct the array
            params.insert("options".to_string(), val.join(","));
        }
        if let Some(val) = &self.q {
            params.insert("q".to_string(), val.to_string());
        }
        if let Some(val) = &self.r#type {
            params.insert("type".to_string(), val.to_string());
        }
        if let Some(val) = &self.scope_q {
            params.insert("scopeQ".to_string(), val.to_string());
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
        params
    }
}

impl QueryCsrParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed QueryCsrRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct QueryCsrResponse(pub serde_json::Value);

impl IntoContents for QueryCsrResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize QueryCsrResponse to Content")]
    }
}

/// `/csourceRegistrations` endpoint handler
/// Discover Csource registrations
/// 5.10.2 Query Context Source Registrations. This operation allows discovering context source registrations from an NGSI-LD system. The behaviour of the discovery of context source registrations differs significantly from the querying of entities as described in clause 5.7.2. The approach is that the client submits a query for entities as described in clause 5.7.2, but instead of receiving the Entity information, it receives a list of Context Source Registrations describing Context Sources that possibly have some of the requested Entity information. This means that the requested Entities and Attributes are matched against the 'information' property as described in clause 5.12. If no temporal query is present, only Context Source Registrations for Context Sources providing latest information, i.e. without specified time intervals, are considered. If a temporal query is present only Context Source Registrations with matching time intervals, i.e. observationInterval or managementInterval, are considered.
#[doc = r#" - `id` (Vec<String>, optional): List of entity ids to be retrieved. - `type` (String, optional): Selection of Entity Types as per clause 4.17. - `idPattern` (String, optional): Regular expression that shall be matched by entity ids. - `attrs` (Vec<String>, optional): List of Attributes to be matched by the Entity and included in the response. If the Entity does not have any of the Attributes in attrs, then a 404 Not Found shall be retrieved. If attrs is not specified, no matching is performed and all Attributes related to the Entity shall be retrieved. - `q` (String, optional): Query as per clause 4.9. - `csf` (String, optional): Context Source filter as per clause 4.9. - `geometry` (String, optional): Geometry as per clause 4.10. It is part of geoquery. It shall be one if geometry or georel are present. - `georel` (String, optional): Geo relationship as per clause 4.10. It is part of geoquery. It shall be one if geometry or georel are present. - `coordinates` (String, optional): Coordinates serialized as a string as per clause 4.10. It is part of geoquery. It shall be one if geometry or georel are present. - `geoproperty` (String, optional): The name of the Property that contains the geospatial data that will be used to resolve the geoquery. By default, will be location (see clause 4.7). It shall be ignored unless a geoquery is present. - `timeproperty` (String, optional): Allowed values: \"observedAt\", \"createdAt\", \"modifiedAt\" and \"deletedAt\". If not specified, the default is \"observedAt\". (See clause 4.8) - `timerel` (String, optional): Allowed values: \"before\", \"after\", \"between\" - `timeAt` (String, optional): It shall be a DateTime. Cardinality shall be 1 if timerel is present. String representing the timeAt parameter as defined by clause 4.11. - `endTimeAt` (String, optional): It shall be a DateTime. Cardinality shall be 1 if timerel is equal to \"between\". String representing the endTimeAt parameter as defined by clause 4.11. - `geometryProperty` (String, optional): 4.5.16.1 Top-level \"geometry\" field selection algorithm. A parameter of the request (named \"geometryProperty\") may be used to indicate the name of the GeoProperty to be selected. If this parameter is not present, then the default name of \"location\" shall be used. In the case of GeoJSON Entity representation, this parameter indicates which GeoProperty to use for the toplevel geometry field. - `lang` (String, optional): It is used to reduce languageMaps to a string or string array property in a single preferred language. - `scopeQ` (String, optional): Scope query (see clause 4.19). - `options` (Vec<String>, optional): No description - `limit` (i32, optional): 6.3.10 Pagination behaviour. It defines the limit to the number of NGSI-LD Elements that shall be retrieved at a maximum as mandated by clause 5.5.9. The value 0 is only allowed in combination with the count URI parameter. - `offset` (i32, optional): it defines the offset to start used with \"limit\" for managing pagination - `count` (bool, optional): 6.3.13 Counting number of results. If true, then a special HTTP header (NGSILD-Results-Count) is set in the response. Regardless of how many entities are actually returned (maybe due to the \"limit\" URI parameter), the total number of matching results (e.g. number of Entities) is returned. - `local` (bool, optional): 6.3.18 Limiting Distributed Operations. If local=true then no Context Source Registrations shall be considered as matching to avoid cascading distributed operations (see clause 4.3.6.4). - `Link` (String, optional): 6.3.5 JSON-LD @context resolution In summary, from a developer's perspective, for POST, PATCH and PUT operations, if MIME type is \"application/ld+json\", then the associated @context shall be provided only as part of the request payload body. Likewise, if MIME type is \"application/json\", then the associated @context shall be provided only by using the JSON-LD Link header. No mixes are allowed, i.e. mixing options shall result in HTTP response errors. Implementations should provide descriptive error messages when these situations arise. In contrast, GET and DELETE operations always take their input @context from the JSON-LD Link Header. - `NGSILD-Tenant` (String, optional): 6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted."#]
#[doc = r#"Verb: GET
Path: /csourceRegistrations
Parameters: QueryCsrParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Context Source Discovery"#]
pub async fn query_csr_handler(
    config: &Config,
    params: &QueryCsrParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "query_csr",
        method = "GET",
        path = "/csourceRegistrations",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "query_csr",
        method = "GET",
        path = "/csourceRegistrations",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "query_csr"
    );
    let request_body = None;
    let resp =
        get_endpoint_response::<_, QueryCsrResponse>(config, params, "GET", request_body).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "query_csr",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "query_csr", error = ?e);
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
        let params = QueryCsrParams {
            attrs: None,
            coordinates: None,
            count: None,
            csf: None,
            end_time_at: None,
            geometry: None,
            geometry_property: None,
            geoproperty: None,
            georel: None,
            id: None,
            id_pattern: None,
            lang: None,
            limit: None,
            link: None,
            local: None,
            ngsild_tenant: None,
            offset: None,
            options: None,
            q: None,
            r#type: None,
            scope_q: None,
            time_at: None,
            timeproperty: None,
            timerel: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
