use messaging::RabbitMqConfig;
use organizacao_api::adapters::api::AppState;
use organizacao_api::config::organization_config::{
    DatabaseConfig, LoggingConfig, OrganizationAppConfig, ServerConfig,
};
use organizacao_api::infrastructure::InMemoryOrganizationRepository;
use std::sync::Arc;

pub fn setup_test_state() -> (AppState, InMemoryOrganizationRepository) {
    let config = OrganizationAppConfig {
        server: ServerConfig {
            host: "127.0.0.1".to_string(),
            port: 8080,
        },
        database: DatabaseConfig {
            host: "localhost".to_string(),
            port: 5432,
            name: "test_db".to_string(),
            username: "admin".to_string(),
            password: "secret".to_string(),
            max_connections: None,
            min_connections: None,
            acquire_timeout_secs: None,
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
    };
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
