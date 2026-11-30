use config::{Config, ConfigError};
use database::DatabaseConnectionConfig;
use messaging::RabbitMqConfig;
use serde::Deserialize;
pub use shared::config::{LoggingConfig, ServerConfig};

#[derive(Debug, Clone, Deserialize)]
pub struct ProductAppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConnectionConfig,
    pub rabbitmq: RabbitMqConfig,
    pub logging: LoggingConfig,
}

impl ProductAppConfig {
    pub fn load() -> Result<Self, ConfigError> {
        Config::builder()
            .add_source(config::File::with_name("apps/product-api/cfg/default").required(false))
            .add_source(config::Environment::with_prefix("APP").separator("__"))
            .build()?
            .try_deserialize()
    }
}
