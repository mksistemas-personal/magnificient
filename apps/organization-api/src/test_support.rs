const ORGANIZATION_APP_TEST_CONFIG: &str = r#"
[server]
host = "127.0.0.1"
port = 8080

[database]
host = "localhost"
port = 5432
name = "test_db"
username = "admin"
password = "secret"

[rabbitmq]
rabbitmq_url = "amqp://rabbitmq:rabbitmq@localhost:5672/%2f"
rabbitmq_prefetch_count = 10
rabbitmq_reconnect_max_attempts = 0
rabbitmq_reconnect_initial_ms = 1000
rabbitmq_reconnect_max_ms = 30000
rabbitmq_retry_max_attempts = 3
rabbitmq_retry_initial_ms = 1000
rabbitmq_retry_max_ms = 10000

[logging]
level = "debug"

[auth]
keycloak_url = "http://localhost:8080/"
realm = "magnificient"
audience = "organization-api"
client_id = "organization-api-client"
client_secret = "local-dev-secret"
"#;

pub fn organization_app_config<T>() -> T
where
    T: serde::de::DeserializeOwned,
{
    config::Config::builder()
        .add_source(config::File::from_str(
            ORGANIZATION_APP_TEST_CONFIG,
            config::FileFormat::Toml,
        ))
        .build()
        .and_then(|settings| settings.try_deserialize())
        .expect("test organization configuration should be valid")
}
