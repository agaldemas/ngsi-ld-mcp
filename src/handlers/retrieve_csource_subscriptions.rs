//! Auto-generated handler for `/csourceSubscriptions/` endpoint.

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

/// Auto-generated unified parameters struct for `/retrieve_csource_subscriptions` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct RetrieveCsourceSubscriptionsParams {
    // DEBUG_P_NAME: limit
    #[schemars(description = r#"Pagination limit (query param)"#)]
    pub limit: Option<i32>,
}

// Implement Endpoint for generic handler
impl Endpoint for RetrieveCsourceSubscriptionsParams {
    fn path() -> &'static str {
        "/csourceSubscriptions/"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        if let Some(val) = &self.limit {
            params.insert("limit".to_string(), val.to_string());
        }
        params
    }
}

impl RetrieveCsourceSubscriptionsParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed RetrieveCsourceSubscriptionsRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct RetrieveCsourceSubscriptionsResponse(pub serde_json::Value);

impl IntoContents for RetrieveCsourceSubscriptionsResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![
            Content::json(self)
                .expect("Failed to serialize RetrieveCsourceSubscriptionsResponse to Content"),
        ]
    }
}

/// `/csourceSubscriptions/` endpoint handler
///
/// Retrieves the context source discovery subscriptions available in an NGSI-LD system
#[doc = r#" - `limit` (i32, optional): Pagination limit"#]
#[doc = r#"Verb: GET
Path: /csourceSubscriptions/
Parameters: RetrieveCsourceSubscriptionsParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Context Sources"#]
pub async fn retrieve_csource_subscriptions_handler(
    config: &Config,
    params: &RetrieveCsourceSubscriptionsParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "retrieve_csource_subscriptions",
        method = "GET",
        path = "/csourceSubscriptions/",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "retrieve_csource_subscriptions",
        method = "GET",
        path = "/csourceSubscriptions/",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "retrieve_csource_subscriptions"
    );
    let request_body = None;
    let resp = get_endpoint_response::<_, RetrieveCsourceSubscriptionsResponse>(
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
                endpoint = "retrieve_csource_subscriptions",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "retrieve_csource_subscriptions", error = ?e);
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
        let params = RetrieveCsourceSubscriptionsParams { limit: None };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
