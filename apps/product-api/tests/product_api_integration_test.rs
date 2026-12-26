use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use database::DatabaseConnectionConfig;
use integration_test_support::http::{empty_request, response_json};
use messaging::RabbitMqConfig;
use product_api::adapters::api::{
    AppState, CreateProductDto, ProductResponseDto, UpdateProductDto, create_router,
};
use product_api::application::{
    CreateProductRequest, DeleteProductRequest, FindProductsRequest, GetProductByIdRequest,
    UpdateProductRequest,
};
use product_api::config::{AuthConfig, LoggingConfig, ProductAppConfig, ServerConfig};
use product_api::domain::{OrganizationId, ProductId};
use product_api::infrastructure::{InMemoryProductRepository, InMemorySupplierProductRepository};
use serde_json::{Value, json};
use shared::errors::api_error::ApiError;
use shared::types::PageRequest;
use std::sync::Arc;
use tower::ServiceExt;
use tsid::TSID;

fn test_app_config() -> ProductAppConfig {
    ProductAppConfig {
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
        auth: AuthConfig {
            keycloak_url: "http://127.0.0.1:0/".to_string(),
            realm: "test-realm".to_string(),
            audience: "product-api".to_string(),
        },
    }
}

fn setup_test_state() -> AppState {
    let config = test_app_config();
    let db = database::DatabaseConnection::connect_lazy_with_config(&config.database);
    AppState::new_with_repository(Arc::new(config), db, InMemoryProductRepository::new())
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

fn setup_tenant_test_app() -> (axum::Router, Vec<TSID>) {
    let config = Arc::new(test_app_config());
    let db = database::DatabaseConnection::connect_lazy_with_config(&config.database);
    let organization_ids = vec![TSID::from(7000_u64), TSID::from(7001_u64)];
    let state = AppState::new_with_repositories(
        config.clone(),
        db,
        "test-tenant",
        InMemoryProductRepository::new(),
        InMemorySupplierProductRepository::default(),
    );
    let auth_layer = shared::auth::create_keycloak_layer_with_passthrough(
        &config.auth,
        axum_keycloak_auth::PassthroughMode::Pass,
    )
    .expect("test Keycloak auth layer should be valid");
    (create_router(state, auth_layer), organization_ids)
}

fn map_api_error<E>(error: E) -> ApiError
where
    E: Into<ApiError>,
{
    error.into()
}

async fn simulate_create_product(
    state: &AppState,
    dto: CreateProductDto,
) -> Result<(StatusCode, ProductResponseDto), ApiError> {
    let request: CreateProductRequest = dto.try_into()?;
    let product = state
        .create_product
        .execute(request)
        .await
        .map_err(map_api_error)?;
    Ok((StatusCode::CREATED, ProductResponseDto::from(product)))
}

async fn simulate_update_product(
    state: &AppState,
    product_id: ProductId,
    dto: UpdateProductDto,
) -> Result<(StatusCode, ProductResponseDto), ApiError> {
    let request: UpdateProductRequest = dto.into_request(product_id)?;
    let product = state
        .update_product
        .execute(request)
        .await
        .map_err(map_api_error)?;
    Ok((StatusCode::OK, ProductResponseDto::from(product)))
}

async fn simulate_delete_product(
    state: &AppState,
    product_id: ProductId,
    updated_by: String,
) -> Result<StatusCode, ApiError> {
    state
        .delete_product
        .execute(DeleteProductRequest {
            id: product_id,
            updated_by,
        })
        .await
        .map_err(map_api_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn simulate_get_product(
    state: &AppState,
    product_id: ProductId,
) -> Result<(StatusCode, ProductResponseDto), ApiError> {
    let product = state
        .get_product
        .execute(GetProductByIdRequest { id: product_id })
        .await
        .map_err(map_api_error)?;
    Ok((StatusCode::OK, ProductResponseDto::from(product)))
}

async fn simulate_find_products(
    state: &AppState,
    name: Option<String>,
    organization_id: Option<OrganizationId>,
    page: u32,
    page_size: u32,
) -> Result<(StatusCode, Value), ApiError> {
    let page = state
        .find_products
        .execute(FindProductsRequest {
            name,
            organization_id,
            page_request: PageRequest::new(page, page_size),
        })
        .await
        .map_err(map_api_error)?
        .map(ProductResponseDto::from);
    Ok((StatusCode::OK, serde_json::to_value(page).unwrap()))
}

#[tokio::test]
async fn test_health_check() {
    let response = setup_test_app()
        .oneshot(empty_request(Method::GET, "/health"))
        .await
        .unwrap();

    let (status, body) = response_json(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "UP");
    assert_eq!(body["service"], "product-api");
}

#[tokio::test]
async fn test_health_check_v1() {
    let response = setup_test_app()
        .oneshot(empty_request(Method::GET, "/api/v1/health"))
        .await
        .unwrap();

    let (status, body) = response_json(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "UP");
}

#[tokio::test]
async fn protected_product_routes_reject_requests_without_a_bearer_token() {
    let response = setup_test_app_with_auth(axum_keycloak_auth::PassthroughMode::Block)
        .oneshot(empty_request(Method::GET, "/api/v1/test-tenant/products"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn create_supplier_product_endpoint_accepts_missing_organization() {
    let (app, organization_ids) = setup_tenant_test_app();
    let supplier_id = TSID::from(8000_u64);
    let other_supplier_id = TSID::from(8001_u64);
    let product_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/test-tenant/products")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "organization_id": organization_ids[0].to_string(),
                        "name": "Supplier product",
                        "sku": "SUP-100",
                        "price": 19.95,
                        "created_by": "integration-test"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, product) = response_json(product_response).await;
    assert_eq!(status, StatusCode::CREATED);
    let product_id = product["id"]
        .as_str()
        .expect("created product should have an id")
        .to_owned();

    let initial_supplier_product_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/test-tenant/products/suppliers")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "product_id": product_id,
                        "supplier_id": supplier_id.to_string(),
                        "organization_id": organization_ids[0].to_string(),
                        "sku": "INITIAL-SKU",
                        "price": 12.50
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, initial_supplier_products) =
        response_json(initial_supplier_product_response).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(initial_supplier_products.as_array().unwrap().len(), 1);
    assert_eq!(
        initial_supplier_products[0]["supplier_id"].as_str(),
        Some(supplier_id.to_string().as_str())
    );

    let supplier_product_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/test-tenant/products/suppliers")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "product_id": product_id,
                        "supplier_id": supplier_id.to_string(),
                        "sku": "SUPPLIER-SKU-100",
                        "price": 24.50
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, supplier_products) = response_json(supplier_product_response).await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(supplier_products.as_array().unwrap().len(), 1);
    assert_eq!(
        supplier_products[0]["product_id"].as_str(),
        Some(product_id.as_str())
    );
    assert!(supplier_products[0]["organization_id"].is_null());
    assert_eq!(supplier_products[0]["sku"], "SUPPLIER-SKU-100");
    assert_eq!(supplier_products[0]["price"], 24.50);

    let other_supplier_product_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/test-tenant/products/suppliers")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "product_id": product_id,
                        "supplier_id": other_supplier_id.to_string(),
                        "organization_id": organization_ids[0].to_string(),
                        "sku": "OTHER-SUPPLIER-SKU",
                        "price": 30.00
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, other_supplier_products) = response_json(other_supplier_product_response).await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(other_supplier_products.as_array().unwrap().len(), 1);
    assert_eq!(
        other_supplier_products[0]["supplier_id"].as_str(),
        Some(other_supplier_id.to_string().as_str())
    );
    assert_ne!(
        other_supplier_products[0]["id"],
        initial_supplier_products[0]["id"]
    );
}

#[tokio::test]
async fn create_supplier_product_endpoint_rejects_invalid_product_id() {
    let (app, _) = setup_tenant_test_app();
    let response = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/test-tenant/products/suppliers")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "product_id": "invalid",
                        "supplier_id": TSID::from(8000_u64).to_string()
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn create_supplier_product_endpoint_rejects_invalid_supplier_id() {
    let (app, _) = setup_tenant_test_app();
    let response = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/test-tenant/products/suppliers")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "product_id": TSID::from(8000_u64).to_string(),
                        "supplier_id": "invalid"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn health_checks_remain_public_when_authentication_is_blocking() {
    let app = setup_test_app_with_auth(axum_keycloak_auth::PassthroughMode::Block);

    for path in ["/health", "/api/v1/health"] {
        let response = app
            .clone()
            .oneshot(empty_request(Method::GET, path))
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK, "{path}");
    }
}

#[tokio::test]
async fn test_route_not_found() {
    let response = setup_test_app()
        .oneshot(empty_request(Method::GET, "/api/v1/non_existent_route"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_create_product_invalid_json() {
    let response = setup_test_app()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/test-tenant/products")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from("{ invalid_json }"))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_invalid_tenant_identifier() {
    let response = setup_test_app()
        .oneshot(empty_request(
            Method::GET,
            "/api/v1/Invalid_Tenant/products",
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_create_update_get_and_delete_product_flow() {
    let state = setup_test_state();
    let organization_id = OrganizationId::new(TSID::from(1000u64));
    let create_dto = CreateProductDto {
        organization_id: organization_id.to_string(),
        name: "Teclado Original".to_string(),
        description: Some("Teclado mecanico".to_string()),
        sku: Some("KEY-001".to_string()),
        price: Some(129.9),
        created_by: "criador".to_string(),
    };

    let (status, created) = simulate_create_product(&state, create_dto).await.unwrap();
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created.name, "Teclado Original");
    assert_eq!(created.description.as_deref(), Some("Teclado mecanico"));
    assert_eq!(created.sku.as_deref(), Some("KEY-001"));
    assert_eq!(created.price, Some(129.9));
    assert!(created.audit.is_some());
    let product_id = ProductId::new(TSID::try_from(created.id.as_str()).unwrap());

    let update_dto = UpdateProductDto {
        organization_id: organization_id.to_string(),
        name: "Teclado Atualizado".to_string(),
        description: Some("Versao atualizada".to_string()),
        sku: Some("KEY-002".to_string()),
        price: Some(149.9),
        updated_by: "editor".to_string(),
    };
    let (status, updated) = simulate_update_product(&state, product_id, update_dto)
        .await
        .unwrap();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated.name, "Teclado Atualizado");
    assert_eq!(updated.audit.as_ref().unwrap().updated_by(), "editor");

    let (status, found) = simulate_get_product(&state, product_id).await.unwrap();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(found.id, created.id);
    assert_eq!(found.name, "Teclado Atualizado");

    let status = simulate_delete_product(&state, product_id, "deleter".to_string())
        .await
        .unwrap();
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(simulate_get_product(&state, product_id).await.is_err());
}

#[tokio::test]
async fn test_create_and_find_products_flow() {
    let state = setup_test_state();
    let organization_id = OrganizationId::new(TSID::from(2000u64));

    for index in 1..=3 {
        let dto = CreateProductDto {
            organization_id: organization_id.to_string(),
            name: format!("Produto Teste {index}"),
            description: Some(format!("Descricao {index}")),
            sku: Some(format!("SKU-{index}")),
            price: Some(10.0 * f64::from(index)),
            created_by: "sistema".to_string(),
        };
        let (status, _) = simulate_create_product(&state, dto).await.unwrap();
        assert_eq!(status, StatusCode::CREATED);
    }

    let (status, page) = simulate_find_products(&state, None, None, 1, 20)
        .await
        .unwrap();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["content"].as_array().unwrap().len(), 3);
    assert_eq!(page["total_elements"], 3);
    assert_eq!(page["total_pages"], 1);

    let (status, page) =
        simulate_find_products(&state, Some("Produto Teste 1".to_string()), None, 1, 20)
            .await
            .unwrap();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["content"].as_array().unwrap().len(), 1);
    assert_eq!(page["content"][0]["name"], "Produto Teste 1");
    assert_eq!(page["total_elements"], 1);

    let (status, page) = simulate_find_products(&state, None, Some(organization_id), 1, 2)
        .await
        .unwrap();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["content"].as_array().unwrap().len(), 2);
    assert_eq!(page["total_elements"], 3);
    assert_eq!(page["total_pages"], 2);
}

#[tokio::test]
async fn test_delete_product_not_found() {
    let state = setup_test_state();
    let product_id = ProductId::new(TSID::from(3000u64));

    assert!(
        simulate_delete_product(&state, product_id, "deleter".to_string())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn test_get_product_not_found() {
    let state = setup_test_state();
    let product_id = ProductId::new(TSID::from(4000u64));

    assert!(simulate_get_product(&state, product_id).await.is_err());
}

#[tokio::test]
async fn test_update_product_not_found() {
    let state = setup_test_state();
    let product_id = ProductId::new(TSID::from(5000u64));
    let organization_id = OrganizationId::new(TSID::from(5001u64));
    let dto = UpdateProductDto {
        organization_id: organization_id.to_string(),
        name: "Produto Atualizado".to_string(),
        description: None,
        sku: None,
        price: None,
        updated_by: "editor".to_string(),
    };

    assert!(
        simulate_update_product(&state, product_id, dto)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn test_find_products_empty_list() {
    let state = setup_test_state();

    let (status, page) = simulate_find_products(&state, None, None, 1, 20)
        .await
        .unwrap();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["content"].as_array().unwrap().len(), 0);
    assert_eq!(page["total_elements"], 0);
    assert_eq!(page["total_pages"], 0);
}

#[tokio::test]
async fn test_create_product_dto_parsing_and_invalid_organization_id() {
    let organization_id = TSID::from(6000u64).to_string();
    let payload = json!({
        "organization_id": organization_id,
        "name": "Produto DTO",
        "description": "Produto de teste",
        "sku": "DTO-001",
        "price": 25.5,
        "created_by": "test"
    });
    let dto: CreateProductDto = serde_json::from_value(payload).unwrap();
    assert_eq!(dto.name, "Produto DTO");
    assert_eq!(dto.sku.as_deref(), Some("DTO-001"));
    assert_eq!(dto.created_by, "test");

    let (status, created) = simulate_create_product(&setup_test_state(), dto)
        .await
        .unwrap();
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created.name, "Produto DTO");

    let invalid_dto: CreateProductDto = serde_json::from_value(json!({
        "organization_id": "invalid-id",
        "name": "Produto invalido"
    }))
    .unwrap();
    assert!(
        simulate_create_product(&setup_test_state(), invalid_dto)
            .await
            .is_err()
    );
}
