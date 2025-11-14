//! Auto-generated handler for `/entityOperations/upsert` endpoint.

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

/// Auto-generated unified parameters struct for `/upsert_batch` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct UpsertBatchParams {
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
    // DEBUG_P_NAME: options
    #[schemars(description = r#"Query parameter"#)]
    pub options: Option<Vec<String>>,
    // DEBUG_P_NAME: via
    #[schemars(description = r#"6.3.18 Limiting Distributed Operations

If present, the listing of previously encountered Context Sources supplied is used when determining 
matching registrations. HTTP Via Header (IETF RFC 7230).

Any Context Broker implementation passing a distributed operation request onward to another Context Source 
shall send an additional field value on the Via header field using its own unique Context Source "hostAlias" 
(see clause 5.2.40) as the pseudonym.
 (query param)"#)]
    pub via: Option<String>,
    /// The request body data (no validation - context broker will handle it)
    pub data: Option<serde_json::Value>,
}

// Implement Endpoint for generic handler
impl Endpoint for UpsertBatchParams {
    fn path() -> &'static str {
        "/entityOperations/upsert"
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
        if let Some(val) = &self.options {
            // Handle array parameters by joining values with commas
            // This creates query strings like: ?tags=tag1,tag2,tag3
            // Server must split by comma to reconstruct the array
            params.insert("options".to_string(), val.join(","));
        }
        if let Some(val) = &self.via {
            params.insert("Via".to_string(), val.to_string());
        }
        params
    }
}

impl UpsertBatchParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed UpsertBatchRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct UpsertBatchResponse(pub serde_json::Value);

impl IntoContents for UpsertBatchResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize UpsertBatchResponse to Content")]
    }
}

/// `/entityOperations/upsert` endpoint handler
/// Batch Entity Creation or Update (Upsert)
/// 5.6.8 Batch Entity Upsert. This operation allows creating a batch of NGSI-LD Entities, updating each of them if they already existed. In some database jargon this kind of operation is known as \"upsert\".
#[doc = r#" - `options` (Vec<String>, optional): No description - `local` (bool, optional): 6.3.18 Limiting Distributed Operations. If local=true then no Context Source Registrations shall be considered as matching to avoid cascading distributed operations (see clause 4.3.6.4). The parameter described in this clause limits the execution of an operation to a local Context Source or Context Broker (clause 5.5.13). - `Link` (String, optional): 6.3.5 JSON-LD @context resolution In summary, from a developer's perspective, for POST, PATCH and PUT operations, if MIME type is \"application/ld+json\", then the associated @context shall be provided only as part of the request payload body. Likewise, if MIME type is \"application/json\", then the associated @context shall be provided only by using the JSON-LD Link header. No mixes are allowed, i.e. mixing options shall result in HTTP response errors. Implementations should provide descriptive error messages when these situations arise. In contrast, GET and DELETE operations always take their input @context from the JSON-LD Link Header. - `NGSILD-Tenant` (String, optional): 6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted. - `Via` (String, optional): 6.3.18 Limiting Distributed Operations If present, the listing of previously encountered Context Sources supplied is used when determining matching registrations. HTTP Via Header (IETF RFC 7230). Any Context Broker implementation passing a distributed operation request onward to another Context Source shall send an additional field value on the Via header field using its own unique Context Source \"hostAlias\" (see clause 5.2.40) as the pseudonym."#]
#[doc = r#"Verb: GET
Path: /entityOperations/upsert
Parameters: UpsertBatchParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Context Information Provision"#]
pub async fn upsert_batch_handler(
    config: &Config,
    params: &UpsertBatchParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "upsert_batch",
        method = "POST",
        path = "/entityOperations/upsert",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "upsert_batch",
        method = "POST",
        path = "/entityOperations/upsert",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "upsert_batch"
    );
    let request_body = params.data.clone();
    let resp =
        get_endpoint_response::<_, UpsertBatchResponse>(config, params, "POST", request_body).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "upsert_batch",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "upsert_batch", error = ?e);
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
        let params = UpsertBatchParams {
            link: None,
            local: None,
            ngsild_tenant: None,
            options: None,
            via: None,
            data: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
