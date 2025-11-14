//! Auto-generated handler for `/jsonldContexts` endpoint.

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

/// Auto-generated unified parameters struct for `/list_contexts` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct ListContextsParams {
    // DEBUG_P_NAME: details
    #[schemars(
        description = r#"Whether a list of URLs or a more detailed list of JSON Objects is requested. (query param)"#
    )]
    pub details: Option<bool>,
    // DEBUG_P_NAME: kind
    #[schemars(
        description = r#"Can be either "Cached", "Hosted", or "ImplicitlyCreated".
 (query param)"#
    )]
    pub kind: Option<String>,
    // DEBUG_P_NAME: ngsild_tenant
    #[schemars(
        description = r#"6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted.
 (query param)"#
    )]
    pub ngsild_tenant: Option<String>,
}

// Implement Endpoint for generic handler
impl Endpoint for ListContextsParams {
    fn path() -> &'static str {
        "/jsonldContexts"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        if let Some(val) = &self.details {
            params.insert("details".to_string(), val.to_string());
        }
        if let Some(val) = &self.kind {
            params.insert("kind".to_string(), val.to_string());
        }
        if let Some(val) = &self.ngsild_tenant {
            params.insert("NGSILD-Tenant".to_string(), val.to_string());
        }
        params
    }
}

impl ListContextsParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed ListContextsRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct ListContextsResponse(pub serde_json::Value);

impl IntoContents for ListContextsResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize ListContextsResponse to Content")]
    }
}

/// `/jsonldContexts` endpoint handler
/// List all cached @contexts
/// 5.13.3 List @contexts. With this operation a client can obtain a list of URLs that represent all of the @contexts stored in the local context store of the Broker. Each URL can be used to download the corresponding @context, and, in case the @context's kind is \"Cached\", it shall be the original URL the Broker downloaded the @context from. In case a \"details\" flag is set to true, the client obtains a list of JSON objects, each representing information (metadata) about an @context currently stored by the Broker. Each JSON object contains information about the @context's original URL (if any), its local identifier in the Broker's storage, its kind (\"Cached\", \"Hosted\" and \"ImplicitlyCreated\"), its creation timestamp, its expiry date (if \"Cached\"), and additional optional information.
#[doc = r#" - `details` (bool, optional): Whether a list of URLs or a more detailed list of JSON Objects is requested. - `kind` (String, optional): Can be either \"Cached\", \"Hosted\", or \"ImplicitlyCreated\". - `NGSILD-Tenant` (String, optional): 6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted."#]
#[doc = r#"Verb: GET
Path: /jsonldContexts
Parameters: ListContextsParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: JSON-LD Context API"#]
pub async fn list_contexts_handler(
    config: &Config,
    params: &ListContextsParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "list_contexts",
        method = "GET",
        path = "/jsonldContexts",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "list_contexts",
        method = "GET",
        path = "/jsonldContexts",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "list_contexts"
    );
    let request_body = None;
    let resp =
        get_endpoint_response::<_, ListContextsResponse>(config, params, "GET", request_body).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "list_contexts",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "list_contexts", error = ?e);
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
        let params = ListContextsParams {
            details: None,
            kind: None,
            ngsild_tenant: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
