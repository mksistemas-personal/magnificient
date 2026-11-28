use client_contracts::v1::{
    ClientEvent, EVENT_NAME as CLIENT_EVENT_NAME, EVENT_VERSION as CLIENT_EVENT_VERSION,
};
use integration_test_support::messaging::message_metadata;
use messaging::MessageHandler;
use organizacao_api::adapters::consumer::{
    ClientEventHandler, ProductEventHandler, SupplierEventHandler,
};
use organizacao_api::domain::{Organization, OrganizationEntityType, OrganizationId};
use product_contracts::v1::{
    EVENT_NAME as PRODUCT_EVENT_NAME, EVENT_VERSION as PRODUCT_EVENT_VERSION, ProductEvent,
};
use shared::entities::{Document, DocumentType};
use supplier_contracts::v1::{
    EVENT_NAME as SUPPLIER_EVENT_NAME, EVENT_VERSION as SUPPLIER_EVENT_VERSION, SupplierEvent,
};
use tsid::TSID;

mod common;

#[tokio::test]
async fn test_entity_event_consumers_add_and_remove_links() {
    let tenant = "tenant-integration";
    let (mut state, repository) = common::setup_test_state();
    state.tenant = tenant.to_string();

    let organization_id = TSID::from(1000u64);
    repository.insert_for_test(Organization::new(
        OrganizationId::new(organization_id),
        "Organization",
        Document::new("00.000.000/0001-91", DocumentType::Cnpj),
    ));

    let client_id = TSID::from(1001u64);
    ClientEventHandler::new(state.clone())
        .handle(
            ClientEvent::add(
                client_id.to_string(),
                organization_id.to_string(),
                "Client",
                None,
                None,
            ),
            message_metadata(
                CLIENT_EVENT_NAME,
                CLIENT_EVENT_VERSION,
                Some("client-add"),
                Some("integration-test"),
                Some(tenant),
            ),
        )
        .await
        .unwrap();

    let supplier_id = TSID::from(1002u64);
    SupplierEventHandler::new(state.clone())
        .handle(
            SupplierEvent::add(
                supplier_id.to_string(),
                organization_id.to_string(),
                "Supplier",
                None,
                None,
            ),
            message_metadata(
                SUPPLIER_EVENT_NAME,
                SUPPLIER_EVENT_VERSION,
                Some("supplier-add"),
                Some("integration-test"),
                Some(tenant),
            ),
        )
        .await
        .unwrap();

    let product_id = TSID::from(1003u64);
    ProductEventHandler::new(state.clone())
        .handle(
            ProductEvent::add(
                product_id.to_string(),
                organization_id.to_string(),
                "Product",
                None,
                None,
                Some(12.5),
            ),
            message_metadata(
                PRODUCT_EVENT_NAME,
                PRODUCT_EVENT_VERSION,
                Some("product-add"),
                Some("integration-test"),
                Some(tenant),
            ),
        )
        .await
        .unwrap();

    let links = repository.links();
    assert_eq!(links.len(), 3);
    assert!(links.iter().any(|link| {
        link.entity_id() == client_id && link.entity_type() == OrganizationEntityType::Client
    }));
    assert!(links.iter().any(|link| {
        link.entity_id() == supplier_id && link.entity_type() == OrganizationEntityType::Supplier
    }));
    assert!(links.iter().any(|link| {
        link.entity_id() == product_id && link.entity_type() == OrganizationEntityType::Product
    }));

    ClientEventHandler::new(state.clone())
        .handle(
            ClientEvent::delete(client_id.to_string()),
            message_metadata(
                CLIENT_EVENT_NAME,
                CLIENT_EVENT_VERSION,
                Some("client-delete"),
                Some("integration-test"),
                Some(tenant),
            ),
        )
        .await
        .unwrap();
    SupplierEventHandler::new(state.clone())
        .handle(
            SupplierEvent::delete(supplier_id.to_string()),
            message_metadata(
                SUPPLIER_EVENT_NAME,
                SUPPLIER_EVENT_VERSION,
                Some("supplier-delete"),
                Some("integration-test"),
                Some(tenant),
            ),
        )
        .await
        .unwrap();
    ProductEventHandler::new(state)
        .handle(
            ProductEvent::delete(product_id.to_string()),
            message_metadata(
                PRODUCT_EVENT_NAME,
                PRODUCT_EVENT_VERSION,
                Some("product-delete"),
                Some("integration-test"),
                Some(tenant),
            ),
        )
        .await
        .unwrap();

    assert!(repository.links().is_empty());
}
