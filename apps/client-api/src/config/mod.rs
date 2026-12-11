use config::{Config, ConfigError};
use database::DatabaseConnectionConfig;
use messaging::RabbitMqConfig;
use serde::Deserialize;
pub use shared::config::{AuthConfig, LoggingConfig, ServerConfig};

#[derive(Debug, Clone, Deserialize)]
pub struct ClientAppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConnectionConfig,
    pub rabbitmq: RabbitMqConfig,
    pub logging: LoggingConfig,
    pub auth: AuthConfig,
}

impl ClientAppConfig {
    pub fn load() -> Result<Self, ConfigError> {
        Config::builder()
            .add_source(
                config::File::from(
                    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("cfg/default.toml"),
                )
                .required(false),
            )
            .add_source(config::Environment::with_prefix("APP").separator("__"))
            .build()?
            .try_deserialize()
    }
}
