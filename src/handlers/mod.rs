//! Do not edit by hand.
//! Auto-generated handler stubs for MCP endpoints.
// MCP auto-generated: Endpoint handler modules
pub mod append_attrs;
pub mod append_attrs_temporal;
pub mod create_batch;
pub mod create_context;
pub mod create_csr;
pub mod create_csrsubscription;
pub mod create_entity;
pub mod create_subscription;
pub mod delete_attr_instance_temporal;
pub mod delete_attrs;
pub mod delete_attrs_temporal;
pub mod delete_batch;
pub mod delete_context;
pub mod delete_csr;
pub mod delete_csrsubscription;
pub mod delete_entity;
pub mod delete_entity_map;
pub mod delete_subscription;
pub mod delete_temporal;
pub mod list_contexts;
pub mod merge_batch;
pub mod merge_entity;
pub mod query_batch;
pub mod query_csr;
pub mod query_csrsubscription;
pub mod query_entity;
pub mod query_subscription;
pub mod query_temporal;
pub mod replace_attrs;
pub mod replace_entity;
pub mod retrieve_attr_type_info;
pub mod retrieve_attr_types;
pub mod retrieve_context;
pub mod retrieve_csidentity_info;
pub mod retrieve_csr;
pub mod retrieve_csrsubscription;
pub mod retrieve_entity;
pub mod retrieve_entity_map;
pub mod retrieve_entity_type_info;
pub mod retrieve_entity_types;
pub mod retrieve_subscription;
pub mod retrieve_temporal;
pub mod temporal_query_batch;
pub mod update_attrs;
pub mod update_attrs_temporal;
pub mod update_batch;
pub mod update_csr;
pub mod update_csrsubscription;
pub mod update_entity;
pub mod update_entity_map;
pub mod update_subscription;
pub mod upsert_batch;
pub mod upsert_temporal;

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
    /// MCP API `/query_csr` endpoint handler
    #[tool(
        description = r#"Discover Csource registrations - 5.10.2 Query Context Source Registrations. This operation allows discovering context source registrations from an NGSI-LD system. The behaviour of the discovery of context source registrations differs significantly from the querying of entities as described in clause 5.7.2. The approach is that the client submits a query for entities as described in clause 5.7.2, but instead of receiving the Entity information, it receives a list of Context Source Registrations describing Context Sources that possibly have some of the requested Entity information. This means that the requested Entities and Attributes are matched against the 'information' property as described in clause 5.12. If no temporal query is present, only Context Source Registrations for Context Sources providing latest information, i.e. without specified time intervals, are considered. If a temporal query is present only Context Source Registrations with matching time intervals, i.e. observationInterval or managementInterval, are considered. - Context Source Discovery"#
    )]
    pub async fn query_csr(
        &self,
        Parameters(params): Parameters<query_csr::QueryCsrParams>,
    ) -> Result<CallToolResult, McpError> {
        query_csr::query_csr_handler(&self.config, &params).await
    }
    /// MCP API `/create_csr` endpoint handler
    #[tool(
        description = r#"Csource registration creation - 5.9.2 Register Context Source. This operation allows registering a context source within an NGSI-LD system. - Context Source Registration"#
    )]
    pub async fn create_csr(
        &self,
        Parameters(params): Parameters<create_csr::CreateCsrParams>,
    ) -> Result<CallToolResult, McpError> {
        create_csr::create_csr_handler(&self.config, &params).await
    }
    /// MCP API `/retrieve_csr` endpoint handler
    #[tool(
        description = r#"Csource registration retrieval by id - 5.10.1 Retrieve Context Source Registration. This operation allows retrieving a specific context source registration from an NGSI-LD system. - Context Source Discovery"#
    )]
    pub async fn retrieve_csr(
        &self,
        Parameters(params): Parameters<retrieve_csr::RetrieveCsrParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_csr::retrieve_csr_handler(&self.config, &params).await
    }
    /// MCP API `/delete_csr` endpoint handler
    #[tool(
        description = r#"Csource registration deletion by id - 5.9.4 Delete Context Source Registration. This operation allows deleting a Context Source Registration from an NGSI-LD system. - Context Source Registration"#
    )]
    pub async fn delete_csr(
        &self,
        Parameters(params): Parameters<delete_csr::DeleteCsrParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_csr::delete_csr_handler(&self.config, &params).await
    }
    /// MCP API `/update_csr` endpoint handler
    #[tool(
        description = r#"Csource registration update by id - 5.9.3 Update Context Source Registration. This operation allows updating a Context Source Registration in an NGSI-LD system. - Context Source Registration"#
    )]
    pub async fn update_csr(
        &self,
        Parameters(params): Parameters<update_csr::UpdateCsrParams>,
    ) -> Result<CallToolResult, McpError> {
        update_csr::update_csr_handler(&self.config, &params).await
    }
    /// MCP API `/query_csrsubscription` endpoint handler
    #[tool(
        description = r#"Retrieval of list of subscriptions to Csource registrations - 5.11.5 Query Context Source Registration Subscriptions. This operation allows querying existing Context Source Registration Subscriptions. - Context Source Registration Subscription"#
    )]
    pub async fn query_csrsubscription(
        &self,
        Parameters(params): Parameters<query_csrsubscription::QueryCsrsubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        query_csrsubscription::query_csrsubscription_handler(&self.config, &params).await
    }
    /// MCP API `/create_csrsubscription` endpoint handler
    #[tool(
        description = r#"Create subscription to Csource registration - 5.11.2 Create Context Source Registration Subscription. This operation allows creating a new Context Source Registration Subscription. - Context Source Registration Subscription"#
    )]
    pub async fn create_csrsubscription(
        &self,
        Parameters(params): Parameters<create_csrsubscription::CreateCsrsubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        create_csrsubscription::create_csrsubscription_handler(&self.config, &params).await
    }
    /// MCP API `/retrieve_csrsubscription` endpoint handler
    #[tool(
        description = r#"Csource registration subscription update by id - 5.11.4 Retrieve Context Source Registration Subscription. This operation allows retrieving an existing Context Source Registration Subscription. - Context Source Registration Subscription"#
    )]
    pub async fn retrieve_csrsubscription(
        &self,
        Parameters(params): Parameters<retrieve_csrsubscription::RetrieveCsrsubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_csrsubscription::retrieve_csrsubscription_handler(&self.config, &params).await
    }
    /// MCP API `/delete_csrsubscription` endpoint handler
    #[tool(
        description = r#"Csource registration subscription deletion by id - 5.11.6 Delete Context Source Registration Subscription. This operation allows deleting an existing Context Source Registration Subscription. - Context Source Registration Subscription"#
    )]
    pub async fn delete_csrsubscription(
        &self,
        Parameters(params): Parameters<delete_csrsubscription::DeleteCsrsubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_csrsubscription::delete_csrsubscription_handler(&self.config, &params).await
    }
    /// MCP API `/update_csrsubscription` endpoint handler
    #[tool(
        description = r#"Csource registration subscription update by id - 5.11.3 Update Context Source Registration Subscription. This operation allows updating an existing Context Source Registration Subscription. - Context Source Registration Subscription"#
    )]
    pub async fn update_csrsubscription(
        &self,
        Parameters(params): Parameters<update_csrsubscription::UpdateCsrsubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        update_csrsubscription::update_csrsubscription_handler(&self.config, &params).await
    }
    /// MCP API `/query_entity` endpoint handler
    #[tool(
        description = r#"Query entities - 5.7.2 Query Entities (excluding batch entity queries). This operation allows querying an NGSI-LD system. - Context Information Consumption"#
    )]
    pub async fn query_entity(
        &self,
        Parameters(params): Parameters<query_entity::QueryEntityParams>,
    ) -> Result<CallToolResult, McpError> {
        query_entity::query_entity_handler(&self.config, &params).await
    }
    /// MCP API `/create_entity` endpoint handler
    #[tool(
        description = r#"Entity creation - 5.6.1 Create Entity This operation allows creating a new NGSI-LD Entity. - Context Information Provision"#
    )]
    pub async fn create_entity(
        &self,
        Parameters(params): Parameters<create_entity::CreateEntityParams>,
    ) -> Result<CallToolResult, McpError> {
        create_entity::create_entity_handler(&self.config, &params).await
    }
    /// MCP API `/retrieve_entity` endpoint handler
    #[tool(
        description = r#"Entity retrieval by id - 5.7.1 Retrieve Entity. This operation allows retrieving an NGSI-LD Entity. - Context Information Consumption"#
    )]
    pub async fn retrieve_entity(
        &self,
        Parameters(params): Parameters<retrieve_entity::RetrieveEntityParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_entity::retrieve_entity_handler(&self.config, &params).await
    }
    /// MCP API `/replace_entity` endpoint handler
    #[tool(
        description = r#"Entity replacement by id - 5.6.18 Replace Entity. This operation allows the modification of an existing NGSI-LD Entity by replacing all of the Attributes (Properties or Relationships). - Context Information Provision"#
    )]
    pub async fn replace_entity(
        &self,
        Parameters(params): Parameters<replace_entity::ReplaceEntityParams>,
    ) -> Result<CallToolResult, McpError> {
        replace_entity::replace_entity_handler(&self.config, &params).await
    }
    /// MCP API `/delete_entity` endpoint handler
    #[tool(
        description = r#"Entity deletion by id - 5.6.6 Delete entity. This operation allows deleting an NGSI-LD Entity. - Context Information Provision"#
    )]
    pub async fn delete_entity(
        &self,
        Parameters(params): Parameters<delete_entity::DeleteEntityParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_entity::delete_entity_handler(&self.config, &params).await
    }
    /// MCP API `/merge_entity` endpoint handler
    #[tool(
        description = r#"Entity merge by id - 5.6.17 Merge Entity. This operation allows modification of an existing NGSI-LD Entity aligning to the JSON Merge Patch processing rules defined in IETF RFC 7396 by adding new Attributes (Properties or Relationships) or modifying or deleting existing Attributes associated with an existing Entity. - Context Information Provision"#
    )]
    pub async fn merge_entity(
        &self,
        Parameters(params): Parameters<merge_entity::MergeEntityParams>,
    ) -> Result<CallToolResult, McpError> {
        merge_entity::merge_entity_handler(&self.config, &params).await
    }
    /// MCP API `/append_attrs` endpoint handler
    #[tool(
        description = r#"Append Attributes to Entity - 5.6.3 Append Entity Attributes. This operation allows modifying an NGSI-LD Entity by adding new attributes (Properties or Relationships). - Context Information Provision"#
    )]
    pub async fn append_attrs(
        &self,
        Parameters(params): Parameters<append_attrs::AppendAttrsParams>,
    ) -> Result<CallToolResult, McpError> {
        append_attrs::append_attrs_handler(&self.config, &params).await
    }
    /// MCP API `/update_entity` endpoint handler
    #[tool(
        description = r#"Update Attributes of an Entity - 5.6.2 Update Entity Attributes. This operation allows modifying an existing NGSI-LD Entity by updating already existing Attributes (Properties or Relationships). - Context Information Provision"#
    )]
    pub async fn update_entity(
        &self,
        Parameters(params): Parameters<update_entity::UpdateEntityParams>,
    ) -> Result<CallToolResult, McpError> {
        update_entity::update_entity_handler(&self.config, &params).await
    }
    /// MCP API `/replace_attrs` endpoint handler
    #[tool(
        description = r#"Attribute replace - 5.6.19 Attribute Replace. This operation allows the replacement of a single Attribute (Property or Relationship) within an NGSI-LD Entity. - Context Information Provision"#
    )]
    pub async fn replace_attrs(
        &self,
        Parameters(params): Parameters<replace_attrs::ReplaceAttrsParams>,
    ) -> Result<CallToolResult, McpError> {
        replace_attrs::replace_attrs_handler(&self.config, &params).await
    }
    /// MCP API `/delete_attrs` endpoint handler
    #[tool(
        description = r#"Attribute delete - 5.6.5 Delete Entity Attribute. This operation allows deleting an NGSI-LD Entity's Attribute (Property or Relationship). The Attribute itself and all its children shall be deleted. - Context Information Provision"#
    )]
    pub async fn delete_attrs(
        &self,
        Parameters(params): Parameters<delete_attrs::DeleteAttrsParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_attrs::delete_attrs_handler(&self.config, &params).await
    }
    /// MCP API `/update_attrs` endpoint handler
    #[tool(
        description = r#"Partial Attribute Update - 5.6.4 Partial Attribute Update. This operation allows performing a partial update on an NGSI-LD Entity's Attribute (Property or Relationship). A partial update only changes the elements provided in an Entity Fragment, leaving the rest as they are. This operation supports the deletion of sub-Attributes but not the deletion of the whole Attribute itself. - Context Information Provision"#
    )]
    pub async fn update_attrs(
        &self,
        Parameters(params): Parameters<update_attrs::UpdateAttrsParams>,
    ) -> Result<CallToolResult, McpError> {
        update_attrs::update_attrs_handler(&self.config, &params).await
    }
    /// MCP API `/retrieve_entity_map` endpoint handler
    #[tool(
        description = r#"EntityMap Retrieval by id - 5.14.1 Retrieve EntityMap. With this operation a client can obtain a cached EntityMap which is currently stored in the broker's internal storage, or memory. - Entity Map Operations"#
    )]
    pub async fn retrieve_entity_map(
        &self,
        Parameters(params): Parameters<retrieve_entity_map::RetrieveEntityMapParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_entity_map::retrieve_entity_map_handler(&self.config, &params).await
    }
    /// MCP API `/delete_entity_map` endpoint handler
    #[tool(
        description = r#"EntityMap Deletion by id - 5.14.3 Delete EntityMap. This operation allows deleting an NGSI-LD EntityMap. - Entity Map Operations"#
    )]
    pub async fn delete_entity_map(
        &self,
        Parameters(params): Parameters<delete_entity_map::DeleteEntityMapParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_entity_map::delete_entity_map_handler(&self.config, &params).await
    }
    /// MCP API `/update_entity_map` endpoint handler
    #[tool(
        description = r#"EntityMap Update by id - 5.14.2 Update EntityMap. This operation allows performing a partial update on an NGSI-LD EntityMap. A partial update only changes the elements provided in the EntityMap, leaving the rest as they are. - Entity Map Operations"#
    )]
    pub async fn update_entity_map(
        &self,
        Parameters(params): Parameters<update_entity_map::UpdateEntityMapParams>,
    ) -> Result<CallToolResult, McpError> {
        update_entity_map::update_entity_map_handler(&self.config, &params).await
    }
    /// MCP API `/create_batch` endpoint handler
    #[tool(
        description = r#"Batch Entity Creation - 5.6.7 Batch Entity Creation. This operation allows creating a batch of NGSI-LD Entities. - Context Information Provision"#
    )]
    pub async fn create_batch(
        &self,
        Parameters(params): Parameters<create_batch::CreateBatchParams>,
    ) -> Result<CallToolResult, McpError> {
        create_batch::create_batch_handler(&self.config, &params).await
    }
    /// MCP API `/delete_batch` endpoint handler
    #[tool(
        description = r#"Batch Entity Delete - 5.6.10 Batch Entity Delete. This operation allows deleting a batch of NGSI-LD Entities. - Context Information Provision"#
    )]
    pub async fn delete_batch(
        &self,
        Parameters(params): Parameters<delete_batch::DeleteBatchParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_batch::delete_batch_handler(&self.config, &params).await
    }
    /// MCP API `/merge_batch` endpoint handler
    #[tool(
        description = r#"Batch Entity Merge - 5.6.20 Batch Entity Merge. This operation allows modification of a batch of NGSI-LD Entities according to the JSON Merge Patch processing rules defined in IETF RFC 7396 by adding new attributes (Properties or Relationships) or modifying or deleting existing attributes associated with an existing Entity. - Context Information Provision"#
    )]
    pub async fn merge_batch(
        &self,
        Parameters(params): Parameters<merge_batch::MergeBatchParams>,
    ) -> Result<CallToolResult, McpError> {
        merge_batch::merge_batch_handler(&self.config, &params).await
    }
    /// MCP API `/query_batch` endpoint handler
    #[tool(
        description = r#"Query entities based on POST - 5.7.2 Query Entity (batch entity queries only). This operation allows querying an NGSI-LD system. - Context Information Consumption"#
    )]
    pub async fn query_batch(
        &self,
        Parameters(params): Parameters<query_batch::QueryBatchParams>,
    ) -> Result<CallToolResult, McpError> {
        query_batch::query_batch_handler(&self.config, &params).await
    }
    /// MCP API `/update_batch` endpoint handler
    #[tool(
        description = r#"Batch Entity Update - 5.6.9 Batch Entity Update. This operation allows updating a batch of NGSI-LD Entities. - Context Information Provision"#
    )]
    pub async fn update_batch(
        &self,
        Parameters(params): Parameters<update_batch::UpdateBatchParams>,
    ) -> Result<CallToolResult, McpError> {
        update_batch::update_batch_handler(&self.config, &params).await
    }
    /// MCP API `/upsert_batch` endpoint handler
    #[tool(
        description = r#"Batch Entity Creation or Update (Upsert) - 5.6.8 Batch Entity Upsert. This operation allows creating a batch of NGSI-LD Entities, updating each of them if they already existed. In some database jargon this kind of operation is known as \"upsert\". - Context Information Provision"#
    )]
    pub async fn upsert_batch(
        &self,
        Parameters(params): Parameters<upsert_batch::UpsertBatchParams>,
    ) -> Result<CallToolResult, McpError> {
        upsert_batch::upsert_batch_handler(&self.config, &params).await
    }
    /// MCP API `/retrieve_csidentity_info` endpoint handler
    #[tool(
        description = r#"Context Source Identity Retrieval - 5.15.1 Retrieve Context Source Identity Information. With this operation, a client can obtain Context Source identity information which uniquely defines the Context Source itself. In the multi-tenancy use case (see clause 4.14), a client can obtain identify information about a specific Tenant within a Context Source. - Context Source Identity Information Operations"#
    )]
    pub async fn retrieve_csidentity_info(
        &self,
        Parameters(params): Parameters<retrieve_csidentity_info::RetrieveCsidentityInfoParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_csidentity_info::retrieve_csidentity_info_handler(&self.config, &params).await
    }
    /// MCP API `/list_contexts` endpoint handler
    #[tool(
        description = r#"List all cached @contexts - 5.13.3 List @contexts. With this operation a client can obtain a list of URLs that represent all of the @contexts stored in the local context store of the Broker. Each URL can be used to download the corresponding @context, and, in case the @context's kind is \"Cached\", it shall be the original URL the Broker downloaded the @context from. In case a \"details\" flag is set to true, the client obtains a list of JSON objects, each representing information (metadata) about an @context currently stored by the Broker. Each JSON object contains information about the @context's original URL (if any), its local identifier in the Broker's storage, its kind (\"Cached\", \"Hosted\" and \"ImplicitlyCreated\"), its creation timestamp, its expiry date (if \"Cached\"), and additional optional information. - JSON-LD Context API"#
    )]
    pub async fn list_contexts(
        &self,
        Parameters(params): Parameters<list_contexts::ListContextsParams>,
    ) -> Result<CallToolResult, McpError> {
        list_contexts::list_contexts_handler(&self.config, &params).await
    }
    /// MCP API `/create_context` endpoint handler
    #[tool(
        description = r#"Add a user @context to the internal cache - 5.13.2 Add @context. With this operation, a client can ask the Broker to store the full content of a specific @context, by giving it to the Broker. - JSON-LD Context API"#
    )]
    pub async fn create_context(
        &self,
        Parameters(params): Parameters<create_context::CreateContextParams>,
    ) -> Result<CallToolResult, McpError> {
        create_context::create_context_handler(&self.config, &params).await
    }
    /// MCP API `/retrieve_context` endpoint handler
    #[tool(
        description = r#"Serve one specific user @context - 5.13.4 Serve @context. With this operation a client can obtain the full content of a specific @context (only for @contexts of kind \"Hosted\" or \"ImplicitlyCreated\"), which is currently stored in the Broker's internal storage, or its metadata (for all kinds of stored @contexts). - JSON-LD Context API"#
    )]
    pub async fn retrieve_context(
        &self,
        Parameters(params): Parameters<retrieve_context::RetrieveContextParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_context::retrieve_context_handler(&self.config, &params).await
    }
    /// MCP API `/delete_context` endpoint handler
    #[tool(
        description = r#"Delete one specific @context from internal cache, possibly re-inserting a freshly downloaded copy of it - 5.13.5 Delete and Reload @context With this operation, a client supplies a local identifier to the Broker, indicating a stored @context, that the Broker shall remove from its storage. For @contexts of kind \"Cached\" this can also be the original URL the Broker downloaded the @context from. If the entry in the local storage that corresponds to the identifier is itself an array of @contexts, this operation will not delete the children, i.e. the @contexts in the array, but just the entry. - JSON-LD Context API"#
    )]
    pub async fn delete_context(
        &self,
        Parameters(params): Parameters<delete_context::DeleteContextParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_context::delete_context_handler(&self.config, &params).await
    }
    /// MCP API `/query_subscription` endpoint handler
    #[tool(
        description = r#"Retrieve list of Subscriptions - 5.8.4 Query Subscriptions. This operation allows querying existing Subscriptions. - Context Information Subscription"#
    )]
    pub async fn query_subscription(
        &self,
        Parameters(params): Parameters<query_subscription::QuerySubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        query_subscription::query_subscription_handler(&self.config, &params).await
    }
    /// MCP API `/create_subscription` endpoint handler
    #[tool(
        description = r#"Create Subscription - 5.8.1 Create subscription. This operation allows creating a new subscription. - Context Information Subscription"#
    )]
    pub async fn create_subscription(
        &self,
        Parameters(params): Parameters<create_subscription::CreateSubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        create_subscription::create_subscription_handler(&self.config, &params).await
    }
    /// MCP API `/retrieve_subscription` endpoint handler
    #[tool(
        description = r#"Subscription retrieval by id - 5.8.3 Retrieve Subscription. This operation allows retrieving an existing subscription. - Context Information Subscription"#
    )]
    pub async fn retrieve_subscription(
        &self,
        Parameters(params): Parameters<retrieve_subscription::RetrieveSubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_subscription::retrieve_subscription_handler(&self.config, &params).await
    }
    /// MCP API `/delete_subscription` endpoint handler
    #[tool(
        description = r#"Subscription deletion by id - 5.8.5 Delete Subscription. This operation allows deleting an existing subscription. - Context Information Subscription"#
    )]
    pub async fn delete_subscription(
        &self,
        Parameters(params): Parameters<delete_subscription::DeleteSubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_subscription::delete_subscription_handler(&self.config, &params).await
    }
    /// MCP API `/update_subscription` endpoint handler
    #[tool(
        description = r#"Subscription update by id - 5.8.2 Update Subscription. This operation allows updating an existing subscription. - Context Information Subscription"#
    )]
    pub async fn update_subscription(
        &self,
        Parameters(params): Parameters<update_subscription::UpdateSubscriptionParams>,
    ) -> Result<CallToolResult, McpError> {
        update_subscription::update_subscription_handler(&self.config, &params).await
    }
    /// MCP API `/query_temporal` endpoint handler
    #[tool(
        description = r#"Query temporal evolution of Entities - 5.7.4 Query Temporal Evolution of Entities. This operation allows querying the temporal evolution of Entities present in an NGSI-LD system. It is similar to the operation defined by clause 5.7.2 (Query Entities) with the addition of a temporal query. *The query parameters timerel and timeAt are required. - Temporal Context Information Consumption"#
    )]
    pub async fn query_temporal(
        &self,
        Parameters(params): Parameters<query_temporal::QueryTemporalParams>,
    ) -> Result<CallToolResult, McpError> {
        query_temporal::query_temporal_handler(&self.config, &params).await
    }
    /// MCP API `/upsert_temporal` endpoint handler
    #[tool(
        description = r#"Temporal Representation of Entity creation - 5.6.11 Create or Update Temporal Representation of an Entity. This operation allows creating or updating (by adding new Attribute instances) a Temporal Representation of an Entity. - Temporal Context Information Provision"#
    )]
    pub async fn upsert_temporal(
        &self,
        Parameters(params): Parameters<upsert_temporal::UpsertTemporalParams>,
    ) -> Result<CallToolResult, McpError> {
        upsert_temporal::upsert_temporal_handler(&self.config, &params).await
    }
    /// MCP API `/retrieve_temporal` endpoint handler
    #[tool(
        description = r#"Temporal Representation of Entity retrieval by id - 5.7.3 Retrieve Temporal Evolution of an Entity. This operation allows retrieving the temporal evolution of an NGSI-LD Entity. - Temporal Context Information Consumption"#
    )]
    pub async fn retrieve_temporal(
        &self,
        Parameters(params): Parameters<retrieve_temporal::RetrieveTemporalParams>,
    ) -> Result<CallToolResult, McpError> {
        retrieve_temporal::retrieve_temporal_handler(&self.config, &params).await
    }
    /// MCP API `/delete_temporal` endpoint handler
    #[tool(
        description = r#"Temporal Representation of Entity deletion by id - 5.6.16 Delete Temporal Representation of an Entity. This operation allows deleting the Temporal Representation of an Entity. - Temporal Context Information Provision"#
    )]
    pub async fn delete_temporal(
        &self,
        Parameters(params): Parameters<delete_temporal::DeleteTemporalParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_temporal::delete_temporal_handler(&self.config, &params).await
    }
    /// MCP API `/append_attrs_temporal` endpoint handler
    #[tool(
        description = r#"Temporal Representation of Entity Attribute instance addition - 5.6.12 Add Attributes to Temporal Representation of an Entity. This operation allows modifying a Temporal Representation of an Entity by adding new Attribute instances. - Temporal Context Information Provision"#
    )]
    pub async fn append_attrs_temporal(
        &self,
        Parameters(params): Parameters<append_attrs_temporal::AppendAttrsTemporalParams>,
    ) -> Result<CallToolResult, McpError> {
        append_attrs_temporal::append_attrs_temporal_handler(&self.config, &params).await
    }
    /// MCP API `/delete_attrs_temporal` endpoint handler
    #[tool(
        description = r#"Attribute from Temporal Representation of Entity deletion - 5.6.13 Delete Attributes from Temporal Representation of an Entity. This operation allows deleting an Attribute (Property or Relationship) of the Temporal Representation of an Entity. The Attribute itself and all its children shall be deleted. - Temporal Context Information Provision"#
    )]
    pub async fn delete_attrs_temporal(
        &self,
        Parameters(params): Parameters<delete_attrs_temporal::DeleteAttrsTemporalParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_attrs_temporal::delete_attrs_temporal_handler(&self.config, &params).await
    }
    /// MCP API `/delete_attr_instance_temporal` endpoint handler
    #[tool(
        description = r#"Attribute Instance deletion by instance id - 5.6.15 Delete Attribute Instance from Temporal Representation of an Entity. This operation allows deleting one Attribute instance (Property or Relationship), identified by its instanceId, of a Temporal Representation of an Entity. The Attribute itself and all its child elements shall be deleted. This operation enables the removal of individual Attribute instances that could have been previously added to the Temporal Representation of an Entity. - Temporal Context Information Provision"#
    )]
    pub async fn delete_attr_instance_temporal(
        &self,
        Parameters(params): Parameters<
            delete_attr_instance_temporal::DeleteAttrInstanceTemporalParams,
        >,
    ) -> Result<CallToolResult, McpError> {
        delete_attr_instance_temporal::delete_attr_instance_temporal_handler(&self.config, &params)
            .await
    }
    /// MCP API `/update_attrs_temporal` endpoint handler
    #[tool(
        description = r#"Attribute Instance update - 5.6.14 Partial Update Attribute instance in Temporal Representation of an Entity. This operation allows modifying a specific Attribute (Property or Relationship) instance, identified by its instanceId, of a Temporal Representation of an Entity. This operation enables the correction of wrong information that could have been previously added to the Temporal Representation of an Entity. - Temporal Context Information Provision"#
    )]
    pub async fn update_attrs_temporal(
        &self,
        Parameters(params): Parameters<update_attrs_temporal::UpdateAttrsTemporalParams>,
    ) -> Result<CallToolResult, McpError> {
        update_attrs_temporal::update_attrs_temporal_handler(&self.config, &params).await
    }
    /// MCP API `/temporal_query_batch` endpoint handler
    #[tool(
        description = r#"Temporal Representation of Entity Query based on POST - 5.7.4 Query Temporal Evolution of Entities. This operation allows querying the temporal evolution of Entities present in an NGSI-LD system. It is similar to the operation defined by clause 5.7.2 (Query Entities) with the addition of a temporal query. - Temporal Context Information Consumption"#
    )]
    pub async fn temporal_query_batch(
        &self,
        Parameters(params): Parameters<temporal_query_batch::TemporalQueryBatchParams>,
    ) -> Result<CallToolResult, McpError> {
        temporal_query_batch::temporal_query_batch_handler(&self.config, &params).await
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
                    uri: format!("/schema/{}", "query_csr"),
                    name: "query_csr".to_string(),
                    description: Some(
                        "JSON schema for the /query_csr endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "create_csr"),
                    name: "create_csr".to_string(),
                    description: Some(
                        "JSON schema for the /create_csr endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_csr"),
                    name: "retrieve_csr".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_csr endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_csr"),
                    name: "delete_csr".to_string(),
                    description: Some(
                        "JSON schema for the /delete_csr endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_csr"),
                    name: "update_csr".to_string(),
                    description: Some(
                        "JSON schema for the /update_csr endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "query_csrsubscription"),
                    name: "query_csrsubscription".to_string(),
                    description: Some(
                        "JSON schema for the /query_csrsubscription endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "create_csrsubscription"),
                    name: "create_csrsubscription".to_string(),
                    description: Some(
                        "JSON schema for the /create_csrsubscription endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_csrsubscription"),
                    name: "retrieve_csrsubscription".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_csrsubscription endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_csrsubscription"),
                    name: "delete_csrsubscription".to_string(),
                    description: Some(
                        "JSON schema for the /delete_csrsubscription endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_csrsubscription"),
                    name: "update_csrsubscription".to_string(),
                    description: Some(
                        "JSON schema for the /update_csrsubscription endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "query_entity"),
                    name: "query_entity".to_string(),
                    description: Some(
                        "JSON schema for the /query_entity endpoint (fields, types, docs, envelope)"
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
                    uri: format!("/schema/{}", "retrieve_entity"),
                    name: "retrieve_entity".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_entity endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "replace_entity"),
                    name: "replace_entity".to_string(),
                    description: Some(
                        "JSON schema for the /replace_entity endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_entity"),
                    name: "delete_entity".to_string(),
                    description: Some(
                        "JSON schema for the /delete_entity endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "merge_entity"),
                    name: "merge_entity".to_string(),
                    description: Some(
                        "JSON schema for the /merge_entity endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "append_attrs"),
                    name: "append_attrs".to_string(),
                    description: Some(
                        "JSON schema for the /append_attrs endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_entity"),
                    name: "update_entity".to_string(),
                    description: Some(
                        "JSON schema for the /update_entity endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "replace_attrs"),
                    name: "replace_attrs".to_string(),
                    description: Some(
                        "JSON schema for the /replace_attrs endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_attrs"),
                    name: "delete_attrs".to_string(),
                    description: Some(
                        "JSON schema for the /delete_attrs endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_attrs"),
                    name: "update_attrs".to_string(),
                    description: Some(
                        "JSON schema for the /update_attrs endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_entity_map"),
                    name: "retrieve_entity_map".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_entity_map endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_entity_map"),
                    name: "delete_entity_map".to_string(),
                    description: Some(
                        "JSON schema for the /delete_entity_map endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_entity_map"),
                    name: "update_entity_map".to_string(),
                    description: Some(
                        "JSON schema for the /update_entity_map endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "create_batch"),
                    name: "create_batch".to_string(),
                    description: Some(
                        "JSON schema for the /create_batch endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_batch"),
                    name: "delete_batch".to_string(),
                    description: Some(
                        "JSON schema for the /delete_batch endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "merge_batch"),
                    name: "merge_batch".to_string(),
                    description: Some(
                        "JSON schema for the /merge_batch endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "query_batch"),
                    name: "query_batch".to_string(),
                    description: Some(
                        "JSON schema for the /query_batch endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_batch"),
                    name: "update_batch".to_string(),
                    description: Some(
                        "JSON schema for the /update_batch endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "upsert_batch"),
                    name: "upsert_batch".to_string(),
                    description: Some(
                        "JSON schema for the /upsert_batch endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_csidentity_info"),
                    name: "retrieve_csidentity_info".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_csidentity_info endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "list_contexts"),
                    name: "list_contexts".to_string(),
                    description: Some(
                        "JSON schema for the /list_contexts endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "create_context"),
                    name: "create_context".to_string(),
                    description: Some(
                        "JSON schema for the /create_context endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_context"),
                    name: "retrieve_context".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_context endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_context"),
                    name: "delete_context".to_string(),
                    description: Some(
                        "JSON schema for the /delete_context endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "query_subscription"),
                    name: "query_subscription".to_string(),
                    description: Some(
                        "JSON schema for the /query_subscription endpoint (fields, types, docs, envelope)"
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
                    uri: format!("/schema/{}", "retrieve_subscription"),
                    name: "retrieve_subscription".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_subscription endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_subscription"),
                    name: "delete_subscription".to_string(),
                    description: Some(
                        "JSON schema for the /delete_subscription endpoint (fields, types, docs, envelope)"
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
                    uri: format!("/schema/{}", "query_temporal"),
                    name: "query_temporal".to_string(),
                    description: Some(
                        "JSON schema for the /query_temporal endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "upsert_temporal"),
                    name: "upsert_temporal".to_string(),
                    description: Some(
                        "JSON schema for the /upsert_temporal endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "retrieve_temporal"),
                    name: "retrieve_temporal".to_string(),
                    description: Some(
                        "JSON schema for the /retrieve_temporal endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_temporal"),
                    name: "delete_temporal".to_string(),
                    description: Some(
                        "JSON schema for the /delete_temporal endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "append_attrs_temporal"),
                    name: "append_attrs_temporal".to_string(),
                    description: Some(
                        "JSON schema for the /append_attrs_temporal endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_attrs_temporal"),
                    name: "delete_attrs_temporal".to_string(),
                    description: Some(
                        "JSON schema for the /delete_attrs_temporal endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_attr_instance_temporal"),
                    name: "delete_attr_instance_temporal".to_string(),
                    description: Some(
                        "JSON schema for the /delete_attr_instance_temporal endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_attrs_temporal"),
                    name: "update_attrs_temporal".to_string(),
                    description: Some(
                        "JSON schema for the /update_attrs_temporal endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "temporal_query_batch"),
                    name: "temporal_query_batch".to_string(),
                    description: Some(
                        "JSON schema for the /temporal_query_batch endpoint (fields, types, docs, envelope)"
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
                "query_csr" => include_str!("../../schemas/query_csr.json"),
                "create_csr" => include_str!("../../schemas/create_csr.json"),
                "retrieve_csr" => include_str!("../../schemas/retrieve_csr.json"),
                "delete_csr" => include_str!("../../schemas/delete_csr.json"),
                "update_csr" => include_str!("../../schemas/update_csr.json"),
                "query_csrsubscription" => include_str!("../../schemas/query_csrsubscription.json"),
                "create_csrsubscription" => {
                    include_str!("../../schemas/create_csrsubscription.json")
                }
                "retrieve_csrsubscription" => {
                    include_str!("../../schemas/retrieve_csrsubscription.json")
                }
                "delete_csrsubscription" => {
                    include_str!("../../schemas/delete_csrsubscription.json")
                }
                "update_csrsubscription" => {
                    include_str!("../../schemas/update_csrsubscription.json")
                }
                "query_entity" => include_str!("../../schemas/query_entity.json"),
                "create_entity" => include_str!("../../schemas/create_entity.json"),
                "retrieve_entity" => include_str!("../../schemas/retrieve_entity.json"),
                "replace_entity" => include_str!("../../schemas/replace_entity.json"),
                "delete_entity" => include_str!("../../schemas/delete_entity.json"),
                "merge_entity" => include_str!("../../schemas/merge_entity.json"),
                "append_attrs" => include_str!("../../schemas/append_attrs.json"),
                "update_entity" => include_str!("../../schemas/update_entity.json"),
                "replace_attrs" => include_str!("../../schemas/replace_attrs.json"),
                "delete_attrs" => include_str!("../../schemas/delete_attrs.json"),
                "update_attrs" => include_str!("../../schemas/update_attrs.json"),
                "retrieve_entity_map" => include_str!("../../schemas/retrieve_entity_map.json"),
                "delete_entity_map" => include_str!("../../schemas/delete_entity_map.json"),
                "update_entity_map" => include_str!("../../schemas/update_entity_map.json"),
                "create_batch" => include_str!("../../schemas/create_batch.json"),
                "delete_batch" => include_str!("../../schemas/delete_batch.json"),
                "merge_batch" => include_str!("../../schemas/merge_batch.json"),
                "query_batch" => include_str!("../../schemas/query_batch.json"),
                "update_batch" => include_str!("../../schemas/update_batch.json"),
                "upsert_batch" => include_str!("../../schemas/upsert_batch.json"),
                "retrieve_csidentity_info" => {
                    include_str!("../../schemas/retrieve_csidentity_info.json")
                }
                "list_contexts" => include_str!("../../schemas/list_contexts.json"),
                "create_context" => include_str!("../../schemas/create_context.json"),
                "retrieve_context" => include_str!("../../schemas/retrieve_context.json"),
                "delete_context" => include_str!("../../schemas/delete_context.json"),
                "query_subscription" => include_str!("../../schemas/query_subscription.json"),
                "create_subscription" => include_str!("../../schemas/create_subscription.json"),
                "retrieve_subscription" => include_str!("../../schemas/retrieve_subscription.json"),
                "delete_subscription" => include_str!("../../schemas/delete_subscription.json"),
                "update_subscription" => include_str!("../../schemas/update_subscription.json"),
                "query_temporal" => include_str!("../../schemas/query_temporal.json"),
                "upsert_temporal" => include_str!("../../schemas/upsert_temporal.json"),
                "retrieve_temporal" => include_str!("../../schemas/retrieve_temporal.json"),
                "delete_temporal" => include_str!("../../schemas/delete_temporal.json"),
                "append_attrs_temporal" => include_str!("../../schemas/append_attrs_temporal.json"),
                "delete_attrs_temporal" => include_str!("../../schemas/delete_attrs_temporal.json"),
                "delete_attr_instance_temporal" => {
                    include_str!("../../schemas/delete_attr_instance_temporal.json")
                }
                "update_attrs_temporal" => include_str!("../../schemas/update_attrs_temporal.json"),
                "temporal_query_batch" => include_str!("../../schemas/temporal_query_batch.json"),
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
