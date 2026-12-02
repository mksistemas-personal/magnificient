use organizacao_api::adapters::api::AppState;
use organizacao_api::config::organization_config::OrganizationAppConfig;
use organizacao_api::infrastructure::InMemoryOrganizationRepository;
use std::sync::Arc;

#[path = "../../src/test_support.rs"]
mod test_support;

pub fn setup_test_state() -> (AppState, InMemoryOrganizationRepository) {
    let config: OrganizationAppConfig = test_support::organization_app_config();
    let db = database::DatabaseConnection::connect_lazy_with_config(
        &config.database.to_connection_config(),
    );
    let repository = InMemoryOrganizationRepository::new();
    let address_repository = shared::entities::InMemoryAddressRepository::new();
    let state = AppState::new_with_repositories(
        Arc::new(config),
        db,
        repository.clone(),
        address_repository,
    );
    (state, repository)
}

#[allow(dead_code)]
pub fn create_test_router(state: AppState) -> axum::Router {
    let config: OrganizationAppConfig = test_support::organization_app_config();
    let auth_layer = shared::auth::create_keycloak_layer_with_passthrough(
        &config.auth,
        axum_keycloak_auth::PassthroughMode::Pass,
    )
    .expect("test Keycloak auth layer should be valid");
    organizacao_api::adapters::api::create_router(state, auth_layer)
}
