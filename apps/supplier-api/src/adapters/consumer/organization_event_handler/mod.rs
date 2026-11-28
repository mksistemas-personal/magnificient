pub mod data;
pub mod states;
pub mod steps;

use crate::adapters::api::AppState;
use crate::adapters::consumer::organization_event_handler::states::Initial;
use messaging::{MessageHandler, MessageHandlerError, MessageMetadata};
use organization_contracts::v1::OrganizationEvent;
use shared::entities::Context;

pub struct OrganizationEventHandler {
    state: AppState,
}

impl OrganizationEventHandler {
    pub fn new(state: AppState) -> Self {
        Self { state }
    }

    async fn handler_delete_supplier_organization(
        &self,
        event: OrganizationEvent,
        metadata: MessageMetadata,
    ) -> Result<(), MessageHandlerError> {
        use steps::{
            DeleteOrganizationSuppliers, ParseOrganizationId, ResolveTenant, ValidateEvent,
        };

        Context::<Initial, _>::new(data::InitialContextData { event, metadata })
            .validate_event()?
            .resolve_tenant(&self.state)
            .await?
            .parse_organization_id()?
            .delete_organization_suppliers()
            .await
    }
}

#[async_trait::async_trait]
impl MessageHandler<OrganizationEvent> for OrganizationEventHandler {
    async fn handle(
        &self,
        event: OrganizationEvent,
        metadata: MessageMetadata,
    ) -> Result<(), MessageHandlerError> {
        use organization_contracts::v1::OrganizationEventType;

        if event.event_type == OrganizationEventType::DeleteOrganization {
            self.handler_delete_supplier_organization(event, metadata)
                .await?;
        }
        Ok(())
    }
}
