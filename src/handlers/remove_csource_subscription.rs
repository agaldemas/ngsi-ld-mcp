//! Auto-generated handler for `/csourceSubscriptions/{subscriptionId}` endpoint.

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

/// Auto-generated unified parameters struct for `/remove_csource_subscription` endpoint.
/// Combines query parameters and request body properties into a single MCP interface.
/// Spec:
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct RemoveCsourceSubscriptionParams {
    // DEBUG_P_NAME: subscription_id
    #[schemars(description = r#"Subscription Id (query param)"#)]
    pub subscription_id: Option<String>,
}

// Implement Endpoint for generic handler
impl Endpoint for RemoveCsourceSubscriptionParams {
    fn path() -> &'static str {
        "/csourceSubscriptions/{subscriptionId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        if let Some(val) = &self.subscription_id {
            params.insert("subscriptionId".to_string(), val.to_string());
        }
        params
    }
}

impl RemoveCsourceSubscriptionParams {
    /// Extract query parameters for REST API calls
    pub fn to_query_params(&self) -> HashMap<String, String> {
        self.get_params()
    }
}

// Removed RemoveCsourceSubscriptionRequestBody struct as it's no longer needed.
// The request body is now constructed directly as a JSON object using original names.

// Simplified response handling - no schema validation needed for MCP proxy
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct RemoveCsourceSubscriptionResponse(pub serde_json::Value);

impl IntoContents for RemoveCsourceSubscriptionResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![
            Content::json(self)
                .expect("Failed to serialize RemoveCsourceSubscriptionResponse to Content"),
        ]
    }
}

/// `/csourceSubscriptions/{subscriptionId}` endpoint handler
///
/// Removes a specific Context Source Subscription from an NGSI-LD system
#[doc = r#" - `subscriptionId` (String, optional): Subscription Id"#]
#[doc = r#"Verb: GET
Path: /csourceSubscriptions/{subscriptionId}
Parameters: RemoveCsourceSubscriptionParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Context Sources"#]
pub async fn remove_csource_subscription_handler(
    config: &Config,
    params: &RemoveCsourceSubscriptionParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming MCP request details for debugging
    tracing::info!(
        target = "mcp_request",
        event = "incoming_mcp_request",
        endpoint = "remove_csource_subscription",
        method = "DELETE",
        path = "/csourceSubscriptions/{subscriptionId}",
        params = ?params
    );

    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "remove_csource_subscription",
        method = "DELETE",
        path = "/csourceSubscriptions/{subscriptionId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "remove_csource_subscription"
    );
    let request_body = None;
    let resp = get_endpoint_response::<_, RemoveCsourceSubscriptionResponse>(
        config,
        params,
        "DELETE",
        request_body,
    )
    .await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "remove_csource_subscription",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "remove_csource_subscription", error = ?e);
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
        let params = RemoveCsourceSubscriptionParams {
            subscription_id: None,
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }
}
