//! Auto-generated handler for `/entities/{entityId}` endpoint.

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

/// Auto-generated unified parameters struct for `/retrieve_entity` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct RetrieveEntityParams {
    // DEBUG_P_NAME: attrs
    #[schemars(
        description = r#"List of Attributes to be matched by the Entity and included in the response. If the Entity does not
have any of the Attributes in attrs, then a 404 Not Found shall be retrieved. If attrs is not
specified, no matching is performed and all Attributes related to the Entity shall be retrieved.
 (query param)"#
    )]
    pub attrs: Option<Vec<String>>,
    // DEBUG_P_NAME: entity_id
    #[schemars(description = r#"Id (URI) of the entity to be retrieved. (query param)"#)]
    pub entity_id: String,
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
    // DEBUG_P_NAME: lang
    #[schemars(
        description = r#"It is used to reduce languageMaps to a string or string array property in a single preferred language.
 (query param)"#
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
 (query param)"#
    )]
    pub local: Option<bool>,
    // DEBUG_P_NAME: ngsild_tenant
    #[schemars(
        description = r#"6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted.
 (query param)"#
    )]
    pub ngsild_tenant: Option<String>,
    // DEBUG_P_NAME: options
    #[schemars(description = r#"Query parameter"#)]
    pub options: Option<Vec<String>>,
    // DEBUG_P_NAME: r#type
    #[schemars(description = r#"Selection of Entity Types as per clause 4.17.
 (query param)"#)]
    pub r#type: Option<String>,
}

// Implement Endpoint for generic handler
impl Endpoint for RetrieveEntityParams {
    fn path() -> &'static str {
        "/entities/{entityId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        if let Some(val) = &self.attrs {
            // Handle array parameters by joining values with commas
            // This creates query strings like: ?tags=tag1,tag2,tag3
            // Server must split by comma to reconstruct the array
            params.insert("attrs".to_string(), val.join(","));
        } // Parameter is required, so it's not an Option
        let val = &self.entity_id;
        params.insert("entityId".to_string(), val.to_string());
        if let Some(val) = &self.geometry_property {
            params.insert("geometryProperty".to_string(), val.to_string());
        }
        if let Some(val) = &self.lang {
            params.insert("lang".to_string(), val.to_string());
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
        if let Some(val) = &self.options {
            // Handle array parameters by joining values with commas
            // This creates query strings like: ?tags=tag1,tag2,tag3
            // Server must split by comma to reconstruct the array
            params.insert("options".to_string(), val.join(","));
        }
        if let Some(val) = &self.r#type {
            params.insert("type".to_string(), val.to_string());
        }
        params
    }
}

impl RetrieveEntityParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed RetrieveEntityRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct RetrieveEntityResponse(pub serde_json::Value);

impl IntoContents for RetrieveEntityResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize RetrieveEntityResponse to Content")]
    }
}

/// `/entities/{entityId}` endpoint handler
/// Entity retrieval by id
/// 5.7.1 Retrieve Entity. This operation allows retrieving an NGSI-LD Entity.
#[doc = r#" - `entityId` (String, optional): Id (URI) of the entity to be retrieved. - `type` (String, optional): Selection of Entity Types as per clause 4.17. - `attrs` (Vec<String>, optional): List of Attributes to be matched by the Entity and included in the response. If the Entity does not have any of the Attributes in attrs, then a 404 Not Found shall be retrieved. If attrs is not specified, no matching is performed and all Attributes related to the Entity shall be retrieved. - `geometryProperty` (String, optional): 4.5.16.1 Top-level \"geometry\" field selection algorithm. A parameter of the request (named \"geometryProperty\") may be used to indicate the name of the GeoProperty to be selected. If this parameter is not present, then the default name of \"location\" shall be used. In the case of GeoJSON Entity representation, this parameter indicates which GeoProperty to use for the toplevel geometry field. - `lang` (String, optional): It is used to reduce languageMaps to a string or string array property in a single preferred language. - `options` (Vec<String>, optional): No description - `local` (bool, optional): 6.3.18 Limiting Distributed Operations. If local=true then no Context Source Registrations shall be considered as matching to avoid cascading distributed operations (see clause 4.3.6.4). - `Link` (String, optional): 6.3.5 JSON-LD @context resolution In summary, from a developer's perspective, for POST, PATCH and PUT operations, if MIME type is \"application/ld+json\", then the associated @context shall be provided only as part of the request payload body. Likewise, if MIME type is \"application/json\", then the associated @context shall be provided only by using the JSON-LD Link header. No mixes are allowed, i.e. mixing options shall result in HTTP response errors. Implementations should provide descriptive error messages when these situations arise. In contrast, GET and DELETE operations always take their input @context from the JSON-LD Link Header. - `NGSILD-Tenant` (String, optional): 6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted."#]
#[doc = r#"Verb: GET
Path: /entities/{entityId}
Parameters: RetrieveEntityParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Context Information Consumption"#]
pub async fn retrieve_entity_handler(
    config: &Config,
    params: &RetrieveEntityParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "retrieve_entity",
        method = "GET",
        path = "/entities/{entityId}",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "retrieve_entity",
        method = "GET",
        path = "/entities/{entityId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "retrieve_entity"
    );
    let request_body = None;
    let resp =
        get_endpoint_response::<_, RetrieveEntityResponse>(config, params, "GET", request_body)
            .await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "retrieve_entity",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "retrieve_entity", error = ?e);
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
        let params = RetrieveEntityParams {
            attrs: None,
            entity_id: "test_value".to_string(),
            geometry_property: None,
            lang: None,
            link: None,
            local: None,
            ngsild_tenant: None,
            options: None,
            r#type: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
