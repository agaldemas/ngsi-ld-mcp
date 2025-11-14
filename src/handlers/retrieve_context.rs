//! Auto-generated handler for `/jsonldContexts/{contextId}` endpoint.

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

/// Auto-generated unified parameters struct for `/retrieve_context` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct RetrieveContextParams {
    // DEBUG_P_NAME: context_id
    #[schemars(
        description = r#"Local identifier of the @context to be managed (served or deleted). For @contexts of kind "Cached"
this can also be the original URL the Broker downloaded the @context from.
 (query param)"#
    )]
    pub context_id: String,
    // DEBUG_P_NAME: details
    #[schemars(
        description = r#"Whether a list of URLs or a more detailed list of JSON Objects is requested. (query param)"#
    )]
    pub details: Option<bool>,
    // DEBUG_P_NAME: ngsild_tenant
    #[schemars(
        description = r#"6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted.
 (query param)"#
    )]
    pub ngsild_tenant: Option<String>,
}

// Implement Endpoint for generic handler
impl Endpoint for RetrieveContextParams {
    fn path() -> &'static str {
        "/jsonldContexts/{contextId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        // Parameter is required, so it's not an Option
        let val = &self.context_id;
        params.insert("contextId".to_string(), val.to_string());
        if let Some(val) = &self.details {
            params.insert("details".to_string(), val.to_string());
        }
        if let Some(val) = &self.ngsild_tenant {
            params.insert("NGSILD-Tenant".to_string(), val.to_string());
        }
        params
    }
}

impl RetrieveContextParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed RetrieveContextRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct RetrieveContextResponse(pub serde_json::Value);

impl IntoContents for RetrieveContextResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize RetrieveContextResponse to Content")]
    }
}

/// `/jsonldContexts/{contextId}` endpoint handler
/// Serve one specific user @context
/// 5.13.4 Serve @context. With this operation a client can obtain the full content of a specific @context (only for @contexts of kind \"Hosted\" or \"ImplicitlyCreated\"), which is currently stored in the Broker's internal storage, or its metadata (for all kinds of stored @contexts).
#[doc = r#" - `contextId` (String, optional): Local identifier of the @context to be managed (served or deleted). For @contexts of kind \"Cached\" this can also be the original URL the Broker downloaded the @context from. - `details` (bool, optional): Whether a list of URLs or a more detailed list of JSON Objects is requested. - `NGSILD-Tenant` (String, optional): 6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted."#]
#[doc = r#"Verb: GET
Path: /jsonldContexts/{contextId}
Parameters: RetrieveContextParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: JSON-LD Context API"#]
pub async fn retrieve_context_handler(
    config: &Config,
    params: &RetrieveContextParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "retrieve_context",
        method = "GET",
        path = "/jsonldContexts/{contextId}",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "retrieve_context",
        method = "GET",
        path = "/jsonldContexts/{contextId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "retrieve_context"
    );
    let request_body = None;
    let resp =
        get_endpoint_response::<_, RetrieveContextResponse>(config, params, "GET", request_body)
            .await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "retrieve_context",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "retrieve_context", error = ?e);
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
        let params = RetrieveContextParams {
            context_id: "test_value".to_string(),
            details: None,
            ngsild_tenant: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
