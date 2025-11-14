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

/// Auto-generated unified parameters struct for `/delete_context` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct DeleteContextParams {
    // DEBUG_P_NAME: context_id
    #[schemars(
        description = r#"Local identifier of the @context to be managed (served or deleted). For @contexts of kind "Cached"
this can also be the original URL the Broker downloaded the @context from.
 (query param)"#
    )]
    pub context_id: String,
    // DEBUG_P_NAME: ngsild_tenant
    #[schemars(
        description = r#"6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted.
 (query param)"#
    )]
    pub ngsild_tenant: Option<String>,
    // DEBUG_P_NAME: reload
    #[schemars(
        description = r#"Indicates to perform a download and replace of the @context, as specified in clause 5.13.5.4.
 (query param)"#
    )]
    pub reload: Option<bool>,
}

// Implement Endpoint for generic handler
impl Endpoint for DeleteContextParams {
    fn path() -> &'static str {
        "/jsonldContexts/{contextId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        // Parameter is required, so it's not an Option
        let val = &self.context_id;
        params.insert("contextId".to_string(), val.to_string());
        if let Some(val) = &self.ngsild_tenant {
            params.insert("NGSILD-Tenant".to_string(), val.to_string());
        }
        if let Some(val) = &self.reload {
            params.insert("reload".to_string(), val.to_string());
        }
        params
    }
}

impl DeleteContextParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed DeleteContextRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct DeleteContextResponse(pub serde_json::Value);

impl IntoContents for DeleteContextResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize DeleteContextResponse to Content")]
    }
}

/// `/jsonldContexts/{contextId}` endpoint handler
/// Delete one specific @context from internal cache, possibly re-inserting a freshly downloaded copy of it
/// 5.13.5 Delete and Reload @context With this operation, a client supplies a local identifier to the Broker, indicating a stored @context, that the Broker shall remove from its storage. For @contexts of kind \"Cached\" this can also be the original URL the Broker downloaded the @context from. If the entry in the local storage that corresponds to the identifier is itself an array of @contexts, this operation will not delete the children, i.e. the @contexts in the array, but just the entry.
#[doc = r#" - `contextId` (String, optional): Local identifier of the @context to be managed (served or deleted). For @contexts of kind \"Cached\" this can also be the original URL the Broker downloaded the @context from. - `reload` (bool, optional): Indicates to perform a download and replace of the @context, as specified in clause 5.13.5.4. - `NGSILD-Tenant` (String, optional): 6.3.14 Tenant specification. The tenant to which the NGSI-LD HTTP operation is targeted."#]
#[doc = r#"Verb: GET
Path: /jsonldContexts/{contextId}
Parameters: DeleteContextParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: JSON-LD Context API"#]
pub async fn delete_context_handler(
    config: &Config,
    params: &DeleteContextParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "delete_context",
        method = "DELETE",
        path = "/jsonldContexts/{contextId}",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "delete_context",
        method = "DELETE",
        path = "/jsonldContexts/{contextId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "delete_context"
    );
    let request_body = None;
    let resp =
        get_endpoint_response::<_, DeleteContextResponse>(config, params, "DELETE", request_body)
            .await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "delete_context",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "delete_context", error = ?e);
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
        let params = DeleteContextParams {
            context_id: "test_value".to_string(),
            ngsild_tenant: None,
            reload: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
