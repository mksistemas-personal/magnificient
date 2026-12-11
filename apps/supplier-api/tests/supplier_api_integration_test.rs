use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use database::DatabaseConnectionConfig;
use integration_test_support::http::{empty_request, response_json};
use messaging::RabbitMqConfig;
use serde_json::Value;
use shared::entities::{Address, InMemoryAddressRepository};
use shared::errors::api_error::ApiError;
use shared::types::PageRequest;
use std::sync::Arc;
use supplier_api::adapters::api::{
    AppState, CreateSupplierDto, SupplierResponseDto, UpdateSupplierDto, create_router,
};
use supplier_api::application::{
    CreateSupplierRequest, DeleteSupplierRequest, FindSuppliersRequest, GetSupplierByIdRequest,
    UpdateSupplierRequest,
};
use supplier_api::config::{LoggingConfig, ServerConfig, SupplierAppConfig};
use supplier_api::domain::{OrganizationId, SupplierId};
use supplier_api::infrastructure::InMemorySupplierRepository;
use tower::ServiceExt;
use tsid::TSID;

fn test_app_config() -> SupplierAppConfig {
    SupplierAppConfig {
        server: ServerConfig {
            host: "127.0.0.1".to_string(),
            port: 8080,
        },
        database: DatabaseConnectionConfig {
            host: "localhost".to_string(),
            port: 5432,
            name: "test_db".to_string(),
            username: "admin".to_string(),
            password: "secret".to_string(),
            max_connections: None,
            min_connections: None,
            acquire_timeout_secs: None,
            max_lifetime_secs: None,
            idle_timeout_secs: None,
        },
        rabbitmq: RabbitMqConfig {
            rabbitmq_url: "amqp://rabbitmq:rabbitmq@localhost:5672/%2f".to_string(),
            rabbitmq_prefetch_count: 10,
            rabbitmq_reconnect_max_attempts: 0,
            rabbitmq_reconnect_initial_ms: 1000,
            rabbitmq_reconnect_max_ms: 30000,
            rabbitmq_retry_max_attempts: 3,
            rabbitmq_retry_initial_ms: 1000,
            rabbitmq_retry_max_ms: 10000,
        },
        logging: LoggingConfig {
            level: "debug".to_string(),
        },
        auth: shared::config::AuthConfig {
            keycloak_url: "http://127.0.0.1:0/".to_string(),
            realm: "test-realm".to_string(),
            audience: "supplier-api".to_string(),
        },
    }
}

fn setup_test_state() -> AppState {
    let config = test_app_config();
    let db = database::DatabaseConnection::connect_lazy_with_config(&config.database);
    AppState::new_with_repositories(
        Arc::new(config),
        db,
        InMemorySupplierRepository::new(),
        InMemoryAddressRepository::new(),
    )
}

fn setup_test_app() -> axum::Router {
    setup_test_app_with_auth(axum_keycloak_auth::PassthroughMode::Pass)
}

fn setup_test_app_with_auth(passthrough_mode: axum_keycloak_auth::PassthroughMode) -> axum::Router {
    let state = setup_test_state();
    let auth_config = test_app_config().auth;
    let auth_layer =
        shared::auth::create_keycloak_layer_with_passthrough(&auth_config, passthrough_mode)
            .expect("test Keycloak auth layer should be valid");
    create_router(state, auth_layer)
}

fn map_api_error<E>(error: E) -> ApiError
where
    E: Into<ApiError>,
{
    error.into()
}

async fn simulate_create_supplier(
    state: &AppState,
    dto: CreateSupplierDto,
) -> Result<(StatusCode, SupplierResponseDto), ApiError> {
    let request: CreateSupplierRequest = dto.try_into()?;
    let supplier = state
        .create_supplier
        .execute(request)
        .await
        .map_err(map_api_error)?;
    Ok((StatusCode::CREATED, SupplierResponseDto::from(supplier)))
}

async fn simulate_update_supplier(
    state: &AppState,
    supplier_id: SupplierId,
    dto: UpdateSupplierDto,
) -> Result<(StatusCode, SupplierResponseDto), ApiError> {
    let request: UpdateSupplierRequest = dto.into_request(supplier_id)?;
    let supplier = state
        .update_supplier
        .execute(request)
        .await
        .map_err(map_api_error)?;
    Ok((StatusCode::OK, SupplierResponseDto::from(supplier)))
}

async fn simulate_delete_supplier(
    state: &AppState,
    supplier_id: SupplierId,
    updated_by: String,
) -> Result<StatusCode, ApiError> {
    state
        .delete_supplier
        .execute(DeleteSupplierRequest {
            id: supplier_id,
            updated_by,
        })
        .await
        .map_err(map_api_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn simulate_get_supplier(
    state: &AppState,
    supplier_id: SupplierId,
) -> Result<(StatusCode, SupplierResponseDto), ApiError> {
    let supplier = state
        .get_supplier
        .execute(GetSupplierByIdRequest { id: supplier_id })
        .await
        .map_err(map_api_error)?;
    Ok((StatusCode::OK, SupplierResponseDto::from(supplier)))
}

async fn simulate_find_suppliers(
    state: &AppState,
    name: Option<String>,
    organization_id: Option<OrganizationId>,
    page: u32,
    page_size: u32,
) -> Result<(StatusCode, Value), ApiError> {
    let page = state
        .find_suppliers
        .execute(FindSuppliersRequest {
            name,
            organization_id,
            page_request: PageRequest::new(page, page_size),
        })
        .await
        .map_err(map_api_error)?
        .map(SupplierResponseDto::from);
    Ok((StatusCode::OK, serde_json::to_value(page).unwrap()))
}

#[tokio::test]
async fn health_check_returns_service_status() {
    let response = setup_test_app()
        .oneshot(empty_request(Method::GET, "/health"))
        .await
        .unwrap();

    let (status, body) = response_json(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "UP");
    assert_eq!(body["service"], "supplier-api");
}

#[tokio::test]
async fn versioned_health_check_returns_service_status() {
    let response = setup_test_app()
        .oneshot(empty_request(Method::GET, "/api/v1/health"))
        .await
        .unwrap();

    let (status, body) = response_json(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "UP");
}

#[tokio::test]
async fn protected_supplier_routes_reject_requests_without_a_bearer_token() {
    let response = setup_test_app_with_auth(axum_keycloak_auth::PassthroughMode::Block)
        .oneshot(empty_request(Method::GET, "/api/v1/test-tenant/suppliers"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn health_check_remains_public_when_authentication_is_blocking() {
    let response = setup_test_app_with_auth(axum_keycloak_auth::PassthroughMode::Block)
        .oneshot(empty_request(Method::GET, "/health"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn unknown_route_returns_not_found() {
    let response = setup_test_app()
        .oneshot(empty_request(Method::GET, "/api/v1/non_existent_route"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn create_supplier_with_invalid_json_returns_bad_request() {
    let response = setup_test_app()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/test-tenant/suppliers")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from("{ invalid_json }"))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn invalid_tenant_identifier_returns_bad_request() {
    let response = setup_test_app()
        .oneshot(empty_request(
            Method::GET,
            "/api/v1/Invalid_Tenant/suppliers",
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn create_update_get_and_delete_supplier_flow() {
    let state = setup_test_state();
    let organization_id = OrganizationId::new(TSID::from(1000u64));
    let (status, created) = simulate_create_supplier(
        &state,
        CreateSupplierDto {
            organization_id: organization_id.to_string(),
            name: "Integration Supplier".to_string(),
            nickname: Some("  Supply Co  ".to_string()),
            second_address: Some(Address::new(
                "Av. Paulista",
                "1000",
                "Suite 101",
                "Bela Vista",
                "Sao Paulo",
                "Sao Paulo",
                "SP",
                "01310-100",
                "Brazil",
                "BR",
                "Near the park",
            )),
            created_by: "integration-test".to_string(),
        },
    )
    .await
    .unwrap();

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created.organization_id, organization_id.to_string());
    assert_eq!(created.nickname.as_deref(), Some("Supply Co"));
    assert_eq!(
        created.second_address.as_ref().unwrap().street,
        "Av. Paulista"
    );
    assert!(created.audit.is_some());

    let supplier_id = SupplierId::new(TSID::try_from(created.id.as_str()).unwrap());
    let (status, updated) = simulate_update_supplier(
        &state,
        supplier_id,
        UpdateSupplierDto {
            organization_id: organization_id.to_string(),
            name: "Updated Integration Supplier".to_string(),
            nickname: Some("Updated Supply".to_string()),
            second_address: None,
            updated_by: "integration-editor".to_string(),
        },
    )
    .await
    .unwrap();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated.name, "Updated Integration Supplier");
    assert_eq!(updated.nickname.as_deref(), Some("Updated Supply"));
    assert!(updated.second_address.is_none());
    assert_eq!(
        updated.audit.as_ref().unwrap().updated_by(),
        "integration-editor"
    );

    let (status, fetched) = simulate_get_supplier(&state, supplier_id).await.unwrap();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched.id, created.id);
    assert_eq!(fetched.name, "Updated Integration Supplier");

    let status = simulate_delete_supplier(&state, supplier_id, "integration-deleter".to_string())
        .await
        .unwrap();
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(matches!(
        simulate_get_supplier(&state, supplier_id).await,
        Err(ApiError::NotFound(_))
    ));
}

#[tokio::test]
async fn find_suppliers_filters_by_name_and_organization_and_paginates() {
    let state = setup_test_state();
    let organization_id = OrganizationId::new(TSID::from(2000u64));
    let other_organization_id = OrganizationId::new(TSID::from(2001u64));

    for (name, organization) in [
        ("Supplier One", organization_id),
        ("Supplier Two", organization_id),
        ("Supplier Three", organization_id),
        ("Another Supplier", other_organization_id),
    ] {
        simulate_create_supplier(
            &state,
            CreateSupplierDto {
                organization_id: organization.to_string(),
                name: name.to_string(),
                nickname: None,
                second_address: None,
                created_by: "integration-test".to_string(),
            },
        )
        .await
        .unwrap();
    }

    let (status, page) = simulate_find_suppliers(&state, None, None, 1, 20)
        .await
        .unwrap();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["content"].as_array().unwrap().len(), 4);
    assert_eq!(page["total_elements"], 4);

    let (status, page) =
        simulate_find_suppliers(&state, Some("Supplier Two".to_string()), None, 1, 20)
            .await
            .unwrap();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["content"].as_array().unwrap().len(), 1);
    assert_eq!(page["content"][0]["name"], "Supplier Two");
    assert_eq!(page["total_elements"], 1);

    let (status, page) = simulate_find_suppliers(&state, None, Some(organization_id), 1, 2)
        .await
        .unwrap();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["content"].as_array().unwrap().len(), 2);
    assert_eq!(page["total_elements"], 3);
    assert_eq!(page["total_pages"], 2);
}

#[tokio::test]
async fn get_missing_supplier_returns_not_found() {
    let state = setup_test_state();
    let missing_id = SupplierId::new(TSID::from(3000u64));

    assert!(matches!(
        simulate_get_supplier(&state, missing_id).await,
        Err(ApiError::NotFound(_))
    ));
}

#[tokio::test]
async fn update_missing_supplier_returns_not_found() {
    let state = setup_test_state();
    let missing_id = SupplierId::new(TSID::from(4000u64));

    assert!(matches!(
        simulate_update_supplier(
            &state,
            missing_id,
            UpdateSupplierDto {
                organization_id: TSID::from(1000u64).to_string(),
                name: "Missing Supplier".to_string(),
                nickname: None,
                second_address: None,
                updated_by: "integration-test".to_string(),
            },
        )
        .await,
        Err(ApiError::NotFound(_))
    ));
}

#[tokio::test]
async fn delete_missing_supplier_returns_not_found() {
    let state = setup_test_state();
    let missing_id = SupplierId::new(TSID::from(5000u64));

    assert!(matches!(
        simulate_delete_supplier(&state, missing_id, "integration-test".to_string()).await,
        Err(ApiError::NotFound(_))
    ));
}

#[tokio::test]
async fn find_suppliers_returns_empty_page_when_repository_is_empty() {
    let state = setup_test_state();

    let (status, page) = simulate_find_suppliers(&state, None, None, 1, 20)
        .await
        .unwrap();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["content"].as_array().unwrap().len(), 0);
    assert_eq!(page["total_elements"], 0);
    assert_eq!(page["total_pages"], 0);
}

#[tokio::test]
async fn create_supplier_with_invalid_organization_id_returns_bad_request() {
    let state = setup_test_state();

    assert!(matches!(
        simulate_create_supplier(
            &state,
            CreateSupplierDto {
                organization_id: "not-a-tsid".to_string(),
                name: "Invalid Supplier".to_string(),
                nickname: None,
                second_address: None,
                created_by: "integration-test".to_string(),
            },
        )
        .await,
        Err(ApiError::BadRequest(_))
    ));
}

#[tokio::test]
async fn create_supplier_http_request_rejects_malformed_tenant_before_database_access() {
    let response = setup_test_app()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/invalid--tenant/suppliers")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"organization_id":"6000","name":"Supplier","created_by":"test"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn supplier_response_dto_serializes_optional_fields() {
    let state = setup_test_state();
    let (status, supplier) = simulate_create_supplier(
        &state,
        CreateSupplierDto {
            organization_id: TSID::from(6000u64).to_string(),
            name: "Supplier without optional data".to_string(),
            nickname: None,
            second_address: None,
            created_by: "integration-test".to_string(),
        },
    )
    .await
    .unwrap();

    assert_eq!(status, StatusCode::CREATED);
    let serialized = serde_json::to_value(supplier).unwrap();
    assert_eq!(serialized["nickname"], Value::Null);
    assert_eq!(serialized["second_address"], Value::Null);
    assert!(serialized.get("id").is_some());
}
