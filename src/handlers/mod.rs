//! Do not edit by hand.
//! Auto-generated handler stubs for MCP endpoints.
// MCP auto-generated: Endpoint handler modules
pub mod add_temporal_entity_attrs;
pub mod append_entity_attrs;
pub mod batch_entity_creation;
pub mod batch_entity_delete;
pub mod batch_entity_update;
pub mod batch_entity_upsert;
pub mod create_csource_subscription;
pub mod create_entity;
pub mod create_subscription;
pub mod create_update_entity_temporal;
pub mod modify_entity_temporal_attr_instance;
pub mod partial_attr_update;
pub mod query_csources;
pub mod query_entities;
pub mod query_temporal_entities;
pub mod register_csource;
pub mod remove_csource;
pub mod remove_csource_subscription;
pub mod remove_entity_attr;
pub mod remove_entity_by_id;
pub mod remove_entity_temporal_attr;
pub mod remove_entity_temporal_attr_instance;
pub mod remove_entity_temporal_by_id;
pub mod remove_subscription;
pub mod retrieve_attr_type_info;
pub mod retrieve_attr_types;
pub mod retrieve_csource;
pub mod retrieve_csource_subscriptions;
pub mod retrieve_csource_subscriptions_by_id;
pub mod retrieve_entity_by_id;
pub mod retrieve_entity_temporal_by_id;
pub mod retrieve_entity_type_info;
pub mod retrieve_entity_types;
pub mod retrieve_subscription_by_id;
pub mod retrieve_subscriptions;
pub mod update_csource_subscription;
pub mod update_entity_attrs;
pub mod update_subscription;

// Internal dependencies
use crate::config::Config;

// External dependencies
use agenterra_rmcp::{
    Error as McpError, ServerHandler, handler::server::tool::Parameters, model::*, service::*, tool,
};
use log::debug;

#[derive(Clone)]
pub struct McpServer {
    tool_router: agenterra_rmcp::handler::server::router::tool::ToolRouter<McpServer>,
    config: Config,
}

impl McpServer {
    /// Create a new MCP server instance with default configuration
    pub fn new(config: Config) -> Self {
        Self {
            tool_router: Self::tool_router(),
            config,
        }
    }
}

#[agenterra_rmcp::tool_router]
impl McpServer {
    /// Returns MCP server status for Inspector/health validation
    #[tool(description = "Returns MCP server status for Inspector/health validation")]
    pub async fn ping(&self) -> Result<CallToolResult, McpError> {
        Ok(CallToolResult::success(vec![Content::text(
            "The MCP server is alive!",
        )]))
    }
    /// MCP API `/retrieve_attr_types` endpoint handler
    #[tool(
        description = r#"Available attributes - 5.7.8 Retrieve Available Attributes. This operation allows retrieving a list of NGSI-LD attributes that belong to entity instances existing within the NGSI-LD system. 5.7.9 Retrieve Details of Available Attributes. This operation allows retrieving a list with a detailed representation of NGSI-LD attributes that belong to entity instances existing within the NGSI-LD system. - Context Information Consumption"#
    )]
    pub async fn retrieve_attr_types(
        &self,
        Parameters(params): Parameters<retrieve_attr_types::RetrieveAttrTypesParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_attr_types::retrieve_attr_types_handler(&self.config, &params).await
    }
    /// MCP API `/retrieve_attr_type_info` endpoint handler
    #[tool(
        description = r#"Details about available attribute - 5.7.10 Retrieve Available Attribute Information. This operation allows retrieving detailed attribute information about a specified NGSI-LD attribute that belongs to entity instances existing within the NGSI-LD system. The detailed representation includes the attribute name (as short name if available in the provided @context) and the type names for which entity instances exist that have the respective attribute, a count of available attribute instances and a list of types the attribute can have (e.g. Property, Relationship or GeoProperty). - Context Information Consumption"#
    )]
    pub async fn retrieve_attr_type_info(
        &self,
        Parameters(params): Parameters<retrieve_attr_type_info::RetrieveAttrTypeInfoParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_attr_type_info::retrieve_attr_type_info_handler(&self.config, &params).await
    }
    /// MCP API `/query_csources` endpoint handler
    #[tool(
        description = r#" - Retrieve a set of context sources which matches a specific query from an NGSI-LD system - Context Sources"#
    )]
    pub async fn query_csources(
        &self,
        Parameters(params): Parameters<query_csources::QueryCsourcesParams>,
    ) -> Result<CallToolResult, McpError> {
        query_csources::query_csources_handler(&self.config, &params).await
    }
    /// MCP API `/register_csource` endpoint handler
    #[tool(
        description = r#" - Registers a new context source within an NGSI-LD system - Context Sources"#
    )]
    pub async fn register_csource(
        &self,
        Parameters(params): Parameters<register_csource::RegisterCsourceParams>,
    ) -> Result<CallToolResult, McpError> {
        register_csource::register_csource_handler(&self.config, &params).await
    }
    /// MCP API `/retrieve_csource` endpoint handler
    #[tool(
        description = r#" - Retrieves a specific context source registration from an NGSI-LD system - Context Sources"#
    )]
    pub async fn retrieve_csource(
        &self,
        Parameters(params): Parameters<retrieve_csource::RetrieveCsourceParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_csource::retrieve_csource_handler(&self.config, &params).await
    }
    /// MCP API `/remove_csource` endpoint handler
    #[tool(
        description = r#" - Removes an specific context source registration within an NGSI-LD system - Context Sources"#
    )]
    pub async fn remove_csource(
        &self,
        Parameters(params): Parameters<remove_csource::RemoveCsourceParams>,
    ) -> Result<CallToolResult, McpError> {
        remove_csource::remove_csource_handler(&self.config, &params).await
    }
    /// MCP API `/retrieve_csource_subscriptions` endpoint handler
    #[tool(
        description = r#" - Retrieves the context source discovery subscriptions available in an NGSI-LD system - Context Sources"#
    )]
    pub async fn retrieve_csource_subscriptions(
        &self,
        Parameters(params): Parameters<
            retrieve_csource_subscriptions::RetrieveCsourceSubscriptionsParams,
        >,
    ) -> Result<CallToolResult, McpError> {
        retrieve_csource_subscriptions::retrieve_csource_subscriptions_handler(
            &self.config,
            &params,
        )
        .await
    }
    /// MCP API `/create_csource_subscription` endpoint handler
    #[tool(
        description = r#" - Creates a context source discovery Subscription within an NGSI-LD system - Context Sources"#
    )]
    pub async fn create_csource_subscription(
        &self,
        Parameters(params): Parameters<
            create_csource_subscription::CreateCsourceSubscriptionParams,
        >,
    ) -> Result<CallToolResult, McpError> {
        create_csource_subscription::create_csource_subscription_handler(&self.config, &params)
            .await
    }
    /// MCP API `/retrieve_csource_subscriptions_by_id` endpoint handler
    #[tool(
        description = r#" - Retrieves a specific Subscription from an NGSI-LD system - Context Sources"#
    )]
    pub async fn retrieve_csource_subscriptions_by_id(
        &self,
        Parameters(params): Parameters<
            retrieve_csource_subscriptions_by_id::RetrieveCsourceSubscriptionsByIdParams,
        >,
    ) -> Result<CallToolResult, McpError> {
        retrieve_csource_subscriptions_by_id::retrieve_csource_subscriptions_by_id_handler(
            &self.config,
            &params,
        )
        .await
    }
    /// MCP API `/remove_csource_subscription` endpoint handler
    #[tool(
        description = r#" - Removes a specific Context Source Subscription from an NGSI-LD system - Context Sources"#
    )]
    pub async fn remove_csource_subscription(
        &self,
        Parameters(params): Parameters<
            remove_csource_subscription::RemoveCsourceSubscriptionParams,
        >,
    ) -> Result<CallToolResult, McpError> {
        remove_csource_subscription::remove_csource_subscription_handler(&self.config, &params)
            .await
    }
    /// MCP API `/update_csource_subscription` endpoint handler
    #[tool(
        description = r#" - Updates a specific context source discovery Subscription within an NGSI-LD system - Context Sources"#
    )]
    pub async fn update_csource_subscription(
        &self,
        Parameters(params): Parameters<
            update_csource_subscription::UpdateCsourceSubscriptionParams,
        >,
    ) -> Result<CallToolResult, McpError> {
        update_csource_subscription::update_csource_subscription_handler(&self.config, &params)
            .await
    }
    /// MCP API `/query_entities` endpoint handler
    #[tool(
        description = r#" - Retrieve a set of entities which matches a specific query from an NGSI-LD system - Context Information"#
    )]
    pub async fn query_entities(
        &self,
        Parameters(params): Parameters<query_entities::QueryEntitiesParams>,
    ) -> Result<CallToolResult, McpError> {
        query_entities::query_entities_handler(&self.config, &params).await
    }
    /// MCP API `/create_entity` endpoint handler
    #[tool(
        description = r#" - Create a new Entity within an NGSI-LD system - Context Information"#
    )]
    pub async fn create_entity(
        &self,
        Parameters(params): Parameters<create_entity::CreateEntityParams>,
    ) -> Result<CallToolResult, McpError> {
        create_entity::create_entity_handler(&self.config, &params).await
    }
    /// MCP API `/retrieve_entity_by_id` endpoint handler
    #[tool(
        description = r#" - Retrieve an specific Entity from an NGSI-LD system. It's possible to specify the Entity attributes to be retrieved by using query parameters - Context Information"#
    )]
    pub async fn retrieve_entity_by_id(
        &self,
        Parameters(params): Parameters<retrieve_entity_by_id::RetrieveEntityByIdParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_entity_by_id::retrieve_entity_by_id_handler(&self.config, &params).await
    }
    /// MCP API `/remove_entity_by_id` endpoint handler
    #[tool(
        description = r#" - Removes an specific Entity from an NGSI-LD system - Context Information"#
    )]
    pub async fn remove_entity_by_id(
        &self,
        Parameters(params): Parameters<remove_entity_by_id::RemoveEntityByIdParams>,
    ) -> Result<CallToolResult, McpError> {
        remove_entity_by_id::remove_entity_by_id_handler(&self.config, &params).await
    }
    /// MCP API `/append_entity_attrs` endpoint handler
    #[tool(
        description = r#" - Append new Entity attributes to an existing Entity within an NGSI-LD system - Context Information"#
    )]
    pub async fn append_entity_attrs(
        &self,
        Parameters(params): Parameters<append_entity_attrs::AppendEntityAttrsParams>,
    ) -> Result<CallToolResult, McpError> {
        append_entity_attrs::append_entity_attrs_handler(&self.config, &params).await
    }
    /// MCP API `/update_entity_attrs` endpoint handler
    #[tool(
        description = r#" - Update existing Entity attributes within an NGSI-LD system - Context Information"#
    )]
    pub async fn update_entity_attrs(
        &self,
        Parameters(params): Parameters<update_entity_attrs::UpdateEntityAttrsParams>,
    ) -> Result<CallToolResult, McpError> {
        update_entity_attrs::update_entity_attrs_handler(&self.config, &params).await
    }
    /// MCP API `/remove_entity_attr` endpoint handler
    #[tool(
        description = r#" - Removes an existing Entity attribute within an NGSI-LD system - Context Information"#
    )]
    pub async fn remove_entity_attr(
        &self,
        Parameters(params): Parameters<remove_entity_attr::RemoveEntityAttrParams>,
    ) -> Result<CallToolResult, McpError> {
        remove_entity_attr::remove_entity_attr_handler(&self.config, &params).await
    }
    /// MCP API `/partial_attr_update` endpoint handler
    #[tool(
        description = r#" - Update existing Entity attributes within an NGSI-LD system - Context Information"#
    )]
    pub async fn partial_attr_update(
        &self,
        Parameters(params): Parameters<partial_attr_update::PartialAttrUpdateParams>,
    ) -> Result<CallToolResult, McpError> {
        partial_attr_update::partial_attr_update_handler(&self.config, &params).await
    }
    /// MCP API `/batch_entity_creation` endpoint handler
    #[tool(description = r#" - Batch Entity creation - Batch Operations"#)]
    pub async fn batch_entity_creation(
        &self,
        Parameters(params): Parameters<batch_entity_creation::BatchEntityCreationParams>,
    ) -> Result<CallToolResult, McpError> {
        batch_entity_creation::batch_entity_creation_handler(&self.config, &params).await
    }
    /// MCP API `/batch_entity_delete` endpoint handler
    #[tool(description = r#" - Batch Entity delete - Batch Operations"#)]
    pub async fn batch_entity_delete(
        &self,
        Parameters(params): Parameters<batch_entity_delete::BatchEntityDeleteParams>,
    ) -> Result<CallToolResult, McpError> {
        batch_entity_delete::batch_entity_delete_handler(&self.config, &params).await
    }
    /// MCP API `/batch_entity_update` endpoint handler
    #[tool(description = r#" - Batch Entity update - Batch Operations"#)]
    pub async fn batch_entity_update(
        &self,
        Parameters(params): Parameters<batch_entity_update::BatchEntityUpdateParams>,
    ) -> Result<CallToolResult, McpError> {
        batch_entity_update::batch_entity_update_handler(&self.config, &params).await
    }
    /// MCP API `/batch_entity_upsert` endpoint handler
    #[tool(description = r#" - Batch Entity upsert - Batch Operations"#)]
    pub async fn batch_entity_upsert(
        &self,
        Parameters(params): Parameters<batch_entity_upsert::BatchEntityUpsertParams>,
    ) -> Result<CallToolResult, McpError> {
        batch_entity_upsert::batch_entity_upsert_handler(&self.config, &params).await
    }
    /// MCP API `/retrieve_subscriptions` endpoint handler
    #[tool(
        description = r#" - Retrieves the subscriptions available in an NGSI-LD system - Context Subscription"#
    )]
    pub async fn retrieve_subscriptions(
        &self,
        Parameters(params): Parameters<retrieve_subscriptions::RetrieveSubscriptionsParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_subscriptions::retrieve_subscriptions_handler(&self.config, &params).await
    }
    /// MCP API `/create_subscription` endpoint handler
    #[tool(
        description = r#" - Creates a new Subscription within an NGSI-LD system - Context Subscription"#
    )]
    pub async fn create_subscription(
        &self,
        Parameters(params): Parameters<create_subscription::CreateSubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        create_subscription::create_subscription_handler(&self.config, &params).await
    }
    /// MCP API `/retrieve_subscription_by_id` endpoint handler
    #[tool(
        description = r#" - Retrieves a specific Subscription from an NGSI-LD system - Context Subscription"#
    )]
    pub async fn retrieve_subscription_by_id(
        &self,
        Parameters(params): Parameters<retrieve_subscription_by_id::RetrieveSubscriptionByIdParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_subscription_by_id::retrieve_subscription_by_id_handler(&self.config, &params)
            .await
    }
    /// MCP API `/remove_subscription` endpoint handler
    #[tool(
        description = r#" - Removes a specific Subscription from an NGSI-LD system - Context Subscription"#
    )]
    pub async fn remove_subscription(
        &self,
        Parameters(params): Parameters<remove_subscription::RemoveSubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        remove_subscription::remove_subscription_handler(&self.config, &params).await
    }
    /// MCP API `/update_subscription` endpoint handler
    #[tool(
        description = r#" - Updates a specific Subscription within an NGSI-LD system - Context Subscription"#
    )]
    pub async fn update_subscription(
        &self,
        Parameters(params): Parameters<update_subscription::UpdateSubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        update_subscription::update_subscription_handler(&self.config, &params).await
    }
    /// MCP API `/query_temporal_entities` endpoint handler
    #[tool(
        description = r#" - Query temporal evolution of Entities from an NGSI-LD system - Temporal Evolution"#
    )]
    pub async fn query_temporal_entities(
        &self,
        Parameters(params): Parameters<query_temporal_entities::QueryTemporalEntitiesParams>,
    ) -> Result<CallToolResult, McpError> {
        query_temporal_entities::query_temporal_entities_handler(&self.config, &params).await
    }
    /// MCP API `/create_update_entity_temporal` endpoint handler
    #[tool(
        description = r#" - Create or update temporal representation of an Entity within an NGSI-LD system - Temporal Evolution"#
    )]
    pub async fn create_update_entity_temporal(
        &self,
        Parameters(params): Parameters<
            create_update_entity_temporal::CreateUpdateEntityTemporalParams,
        >,
    ) -> Result<CallToolResult, McpError> {
        create_update_entity_temporal::create_update_entity_temporal_handler(&self.config, &params)
            .await
    }
    /// MCP API `/retrieve_entity_temporal_by_id` endpoint handler
    #[tool(
        description = r#" - Retrieve the temporal representation of an specific Entity from an NGSI-LD system. It's possible to specify the Entity attributes to be retrieved by using query parameters - Temporal Evolution"#
    )]
    pub async fn retrieve_entity_temporal_by_id(
        &self,
        Parameters(params): Parameters<
            retrieve_entity_temporal_by_id::RetrieveEntityTemporalByIdParams,
        >,
    ) -> Result<CallToolResult, McpError> {
        retrieve_entity_temporal_by_id::retrieve_entity_temporal_by_id_handler(
            &self.config,
            &params,
        )
        .await
    }
    /// MCP API `/remove_entity_temporal_by_id` endpoint handler
    #[tool(
        description = r#" - Removes the temporal representation of an Entity from an NGSI-LD system - Temporal Evolution"#
    )]
    pub async fn remove_entity_temporal_by_id(
        &self,
        Parameters(params): Parameters<
            remove_entity_temporal_by_id::RemoveEntityTemporalByIdParams,
        >,
    ) -> Result<CallToolResult, McpError> {
        remove_entity_temporal_by_id::remove_entity_temporal_by_id_handler(&self.config, &params)
            .await
    }
    /// MCP API `/add_temporal_entity_attrs` endpoint handler
    #[tool(
        description = r#" - Add new attributes to an existing Temporal Entity within an NGSI-LD system - Temporal Evolution"#
    )]
    pub async fn add_temporal_entity_attrs(
        &self,
        Parameters(params): Parameters<add_temporal_entity_attrs::AddTemporalEntityAttrsParams>,
    ) -> Result<CallToolResult, McpError> {
        add_temporal_entity_attrs::add_temporal_entity_attrs_handler(&self.config, &params).await
    }
    /// MCP API `/remove_entity_temporal_attr` endpoint handler
    #[tool(
        description = r#" - Attribute from Temporal Representation of Entity deletion - Temporal Evolution"#
    )]
    pub async fn remove_entity_temporal_attr(
        &self,
        Parameters(params): Parameters<remove_entity_temporal_attr::RemoveEntityTemporalAttrParams>,
    ) -> Result<CallToolResult, McpError> {
        remove_entity_temporal_attr::remove_entity_temporal_attr_handler(&self.config, &params)
            .await
    }
    /// MCP API `/remove_entity_temporal_attr_instance` endpoint handler
    #[tool(description = r#" - Attribute Instance deletion by instance id. - Temporal Evolution"#)]
    pub async fn remove_entity_temporal_attr_instance(
        &self,
        Parameters(params): Parameters<
            remove_entity_temporal_attr_instance::RemoveEntityTemporalAttrInstanceParams,
        >,
    ) -> Result<CallToolResult, McpError> {
        remove_entity_temporal_attr_instance::remove_entity_temporal_attr_instance_handler(
            &self.config,
            &params,
        )
        .await
    }
    /// MCP API `/modify_entity_temporal_attr_instance` endpoint handler
    #[tool(
        description = r#" - Allows modifying a specific Attribute (Property or Relationship) instance, identified by its instanceId, of a Temporal Representation of an Entity. - Temporal Evolution"#
    )]
    pub async fn modify_entity_temporal_attr_instance(
        &self,
        Parameters(params): Parameters<
            modify_entity_temporal_attr_instance::ModifyEntityTemporalAttrInstanceParams,
        >,
    ) -> Result<CallToolResult, McpError> {
        modify_entity_temporal_attr_instance::modify_entity_temporal_attr_instance_handler(
            &self.config,
            &params,
        )
        .await
    }
    /// MCP API `/retrieve_entity_types` endpoint handler
    #[tool(
        description = r#"Retrieve available entity types - 5.7.5 Retrieve Available Entity Types. This operation allows retrieving a list of NGSI-LD entity types for which entity instances exist within the NGSI-LD system. 5.7.6 Retrieve Details of Available Entity Types. This operation allows retrieving a list with a detailed representation of NGSI-LD entity types for which entity instances exist within the NGSI-LD system. - Context Information Consumption"#
    )]
    pub async fn retrieve_entity_types(
        &self,
        Parameters(params): Parameters<retrieve_entity_types::RetrieveEntityTypesParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_entity_types::retrieve_entity_types_handler(&self.config, &params).await
    }
    /// MCP API `/retrieve_entity_type_info` endpoint handler
    #[tool(
        description = r#"Details about available entity type - 5.7.7 Retrieve Available Entity Type information. This operation allows retrieving detailed entity type information about a specified NGSI-LD entity type for which entity instances exist within the NGSI-LD system. The detailed representation includes the type name (as short name if available in the provided @context), the count of available entity instances and details about attributes that existing instances of this entity type have, including their name (as short name if available in the provided @context) and a list of types the attribute can have (e.g. Property, Relationship or GeoProperty). - Context Information Consumption"#
    )]
    pub async fn retrieve_entity_type_info(
        &self,
        Parameters(params): Parameters<retrieve_entity_type_info::RetrieveEntityTypeInfoParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_entity_type_info::retrieve_entity_type_info_handler(&self.config, &params).await
    }
}

#[agenterra_rmcp::tool_handler]
impl ServerHandler for McpServer {
    fn get_info(&self) -> ServerInfo {
        debug!("[MCP] get_info() called - should show tools!");

        // Set up explicit capabilities for tools and resources
        let tools_capability = ToolsCapability {
            list_changed: Some(true),
        };

        let resources_capability = ResourcesCapability {
            list_changed: Some(true),
            ..ResourcesCapability::default()
        };

        let info = ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities {
                experimental: None,
                logging: None,
                completions: None,
                prompts: None,
                resources: Some(resources_capability),
                tools: Some(tools_capability),
            },
            server_info: Implementation::from_build_env(),

            instructions: None,
        };

        debug!("[MCP] Returning ServerInfo with enabled tools and resources: {info:?}");
        info
    }

    /// Implements MCP resource enumeration for all schema resources (one per endpoint)
    fn list_resources(
        &self,
        _request: Option<PaginatedRequestParam>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListResourcesResult, McpError>> + Send + '_ {
        use agenterra_rmcp::model::{Annotated, RawResource};
        let resources = vec![
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_attr_types"),
                    name: "retrieve_attr_types".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_attr_types endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_attr_type_info"),
                    name: "retrieve_attr_type_info".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_attr_type_info endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "query_csources"),
                    name: "query_csources".to_string(),
                    description: Some(
                        "JSON schema for the /query_csources endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "register_csource"),
                    name: "register_csource".to_string(),
                    description: Some(
                        "JSON schema for the /register_csource endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_csource"),
                    name: "retrieve_csource".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_csource endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "remove_csource"),
                    name: "remove_csource".to_string(),
                    description: Some(
                        "JSON schema for the /remove_csource endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_csource_subscriptions"),
                    name: "retrieve_csource_subscriptions".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_csource_subscriptions endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "create_csource_subscription"),
                    name: "create_csource_subscription".to_string(),
                    description: Some(
                        "JSON schema for the /create_csource_subscription endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_csource_subscriptions_by_id"),
                    name: "retrieve_csource_subscriptions_by_id".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_csource_subscriptions_by_id endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "remove_csource_subscription"),
                    name: "remove_csource_subscription".to_string(),
                    description: Some(
                        "JSON schema for the /remove_csource_subscription endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_csource_subscription"),
                    name: "update_csource_subscription".to_string(),
                    description: Some(
                        "JSON schema for the /update_csource_subscription endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "query_entities"),
                    name: "query_entities".to_string(),
                    description: Some(
                        "JSON schema for the /query_entities endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "create_entity"),
                    name: "create_entity".to_string(),
                    description: Some(
                        "JSON schema for the /create_entity endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_entity_by_id"),
                    name: "retrieve_entity_by_id".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_entity_by_id endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "remove_entity_by_id"),
                    name: "remove_entity_by_id".to_string(),
                    description: Some(
                        "JSON schema for the /remove_entity_by_id endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "append_entity_attrs"),
                    name: "append_entity_attrs".to_string(),
                    description: Some(
                        "JSON schema for the /append_entity_attrs endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_entity_attrs"),
                    name: "update_entity_attrs".to_string(),
                    description: Some(
                        "JSON schema for the /update_entity_attrs endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "remove_entity_attr"),
                    name: "remove_entity_attr".to_string(),
                    description: Some(
                        "JSON schema for the /remove_entity_attr endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "partial_attr_update"),
                    name: "partial_attr_update".to_string(),
                    description: Some(
                        "JSON schema for the /partial_attr_update endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "batch_entity_creation"),
                    name: "batch_entity_creation".to_string(),
                    description: Some(
                        "JSON schema for the /batch_entity_creation endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "batch_entity_delete"),
                    name: "batch_entity_delete".to_string(),
                    description: Some(
                        "JSON schema for the /batch_entity_delete endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "batch_entity_update"),
                    name: "batch_entity_update".to_string(),
                    description: Some(
                        "JSON schema for the /batch_entity_update endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "batch_entity_upsert"),
                    name: "batch_entity_upsert".to_string(),
                    description: Some(
                        "JSON schema for the /batch_entity_upsert endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_subscriptions"),
                    name: "retrieve_subscriptions".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_subscriptions endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "create_subscription"),
                    name: "create_subscription".to_string(),
                    description: Some(
                        "JSON schema for the /create_subscription endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_subscription_by_id"),
                    name: "retrieve_subscription_by_id".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_subscription_by_id endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "remove_subscription"),
                    name: "remove_subscription".to_string(),
                    description: Some(
                        "JSON schema for the /remove_subscription endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_subscription"),
                    name: "update_subscription".to_string(),
                    description: Some(
                        "JSON schema for the /update_subscription endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "query_temporal_entities"),
                    name: "query_temporal_entities".to_string(),
                    description: Some(
                        "JSON schema for the /query_temporal_entities endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "create_update_entity_temporal"),
                    name: "create_update_entity_temporal".to_string(),
                    description: Some(
                        "JSON schema for the /create_update_entity_temporal endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_entity_temporal_by_id"),
                    name: "retrieve_entity_temporal_by_id".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_entity_temporal_by_id endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "remove_entity_temporal_by_id"),
                    name: "remove_entity_temporal_by_id".to_string(),
                    description: Some(
                        "JSON schema for the /remove_entity_temporal_by_id endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "add_temporal_entity_attrs"),
                    name: "add_temporal_entity_attrs".to_string(),
                    description: Some(
                        "JSON schema for the /add_temporal_entity_attrs endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "remove_entity_temporal_attr"),
                    name: "remove_entity_temporal_attr".to_string(),
                    description: Some(
                        "JSON schema for the /remove_entity_temporal_attr endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "remove_entity_temporal_attr_instance"),
                    name: "remove_entity_temporal_attr_instance".to_string(),
                    description: Some(
                        "JSON schema for the /remove_entity_temporal_attr_instance endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "modify_entity_temporal_attr_instance"),
                    name: "modify_entity_temporal_attr_instance".to_string(),
                    description: Some(
                        "JSON schema for the /modify_entity_temporal_attr_instance endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_entity_types"),
                    name: "retrieve_entity_types".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_entity_types endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_entity_type_info"),
                    name: "retrieve_entity_type_info".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_entity_type_info endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
        ];
        std::future::ready(Ok(ListResourcesResult {
            resources,
            next_cursor: None,
        }))
    }

    /// Implements MCP resource fetching for schema resources by URI
    fn read_resource(
        &self,
        request: ReadResourceRequestParam,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ReadResourceResult, McpError>> + Send + '_ {
        use agenterra_rmcp::model::{ReadResourceResult, ResourceContents};
        let uri = request.uri;
        let prefix = "/schema/";
        let result = if let Some(endpoint) = uri.strip_prefix(prefix) {
            let ep_lower = endpoint.to_lowercase();
            let schema_json = match ep_lower.as_str() {
                "retrieve_attr_types" => include_str!("../../schemas/retrieve_attr_types.json"),
                "retrieve_attr_type_info" => {
                    include_str!("../../schemas/retrieve_attr_type_info.json")
                }
                "query_csources" => include_str!("../../schemas/query_csources.json"),
                "register_csource" => include_str!("../../schemas/register_csource.json"),
                "retrieve_csource" => include_str!("../../schemas/retrieve_csource.json"),
                "remove_csource" => include_str!("../../schemas/remove_csource.json"),
                "retrieve_csource_subscriptions" => {
                    include_str!("../../schemas/retrieve_csource_subscriptions.json")
                }
                "create_csource_subscription" => {
                    include_str!("../../schemas/create_csource_subscription.json")
                }
                "retrieve_csource_subscriptions_by_id" => {
                    include_str!("../../schemas/retrieve_csource_subscriptions_by_id.json")
                }
                "remove_csource_subscription" => {
                    include_str!("../../schemas/remove_csource_subscription.json")
                }
                "update_csource_subscription" => {
                    include_str!("../../schemas/update_csource_subscription.json")
                }
                "query_entities" => include_str!("../../schemas/query_entities.json"),
                "create_entity" => include_str!("../../schemas/create_entity.json"),
                "retrieve_entity_by_id" => include_str!("../../schemas/retrieve_entity_by_id.json"),
                "remove_entity_by_id" => include_str!("../../schemas/remove_entity_by_id.json"),
                "append_entity_attrs" => include_str!("../../schemas/append_entity_attrs.json"),
                "update_entity_attrs" => include_str!("../../schemas/update_entity_attrs.json"),
                "remove_entity_attr" => include_str!("../../schemas/remove_entity_attr.json"),
                "partial_attr_update" => include_str!("../../schemas/partial_attr_update.json"),
                "batch_entity_creation" => include_str!("../../schemas/batch_entity_creation.json"),
                "batch_entity_delete" => include_str!("../../schemas/batch_entity_delete.json"),
                "batch_entity_update" => include_str!("../../schemas/batch_entity_update.json"),
                "batch_entity_upsert" => include_str!("../../schemas/batch_entity_upsert.json"),
                "retrieve_subscriptions" => {
                    include_str!("../../schemas/retrieve_subscriptions.json")
                }
                "create_subscription" => include_str!("../../schemas/create_subscription.json"),
                "retrieve_subscription_by_id" => {
                    include_str!("../../schemas/retrieve_subscription_by_id.json")
                }
                "remove_subscription" => include_str!("../../schemas/remove_subscription.json"),
                "update_subscription" => include_str!("../../schemas/update_subscription.json"),
                "query_temporal_entities" => {
                    include_str!("../../schemas/query_temporal_entities.json")
                }
                "create_update_entity_temporal" => {
                    include_str!("../../schemas/create_update_entity_temporal.json")
                }
                "retrieve_entity_temporal_by_id" => {
                    include_str!("../../schemas/retrieve_entity_temporal_by_id.json")
                }
                "remove_entity_temporal_by_id" => {
                    include_str!("../../schemas/remove_entity_temporal_by_id.json")
                }
                "add_temporal_entity_attrs" => {
                    include_str!("../../schemas/add_temporal_entity_attrs.json")
                }
                "remove_entity_temporal_attr" => {
                    include_str!("../../schemas/remove_entity_temporal_attr.json")
                }
                "remove_entity_temporal_attr_instance" => {
                    include_str!("../../schemas/remove_entity_temporal_attr_instance.json")
                }
                "modify_entity_temporal_attr_instance" => {
                    include_str!("../../schemas/modify_entity_temporal_attr_instance.json")
                }
                "retrieve_entity_types" => include_str!("../../schemas/retrieve_entity_types.json"),
                "retrieve_entity_type_info" => {
                    include_str!("../../schemas/retrieve_entity_type_info.json")
                }
                _ => {
                    return std::future::ready(Err(McpError::resource_not_found(
                        format!("Schema not found for endpoint '{endpoint}': unknown endpoint"),
                        None,
                    )));
                }
            };
            let resource = ResourceContents::text(schema_json, format!("/schema/{ep_lower}"));
            Ok(ReadResourceResult {
                contents: vec![resource],
            })
        } else {
            Err(McpError::resource_not_found(
                format!("Unknown resource URI: {uri}"),
                None,
            ))
        };
        std::future::ready(result)
    }
}
