use client_contracts::v1::{
    ClientEvent, EVENT_NAME as CLIENT_EVENT_NAME, EVENT_VERSION as CLIENT_EVENT_VERSION,
};
use database::{
    DatabaseConnection, combine_migrators, migrator_with_table, provision_tenant_schema,
};
use messaging::{MessageConsumerRegistry, RabbitMqPublisher, create_rabbitmq_client};
use organizacao_api::ORGANIZATION_INPUT_QUEUE;
use organizacao_api::adapters::api::{AppState, create_router};
use organizacao_api::adapters::consumer::{
    ClientEventHandler, ProductEventHandler, SupplierEventHandler,
};
use organizacao_api::config::organization_config::OrganizationAppConfig;
use organizacao_api::infrastructure::RabbitmqSeed;
use product_contracts::v1::{
    EVENT_NAME as PRODUCT_EVENT_NAME, EVENT_VERSION as PRODUCT_EVENT_VERSION, ProductEvent,
};
use rabbit_warren::RmqClient;
use std::error::Error;
use std::sync::Arc;
use supplier_contracts::v1::{
    EVENT_NAME as SUPPLIER_EVENT_NAME, EVENT_VERSION as SUPPLIER_EVENT_VERSION, SupplierEvent,
};
use tokio::net::TcpListener;
use tracing::info;

const DEFAULT_LOG_FILTER: &str = "info,organizacao_api=debug,tower_http=debug,database=debug";

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| DEFAULT_LOG_FILTER.into())
                .add_directive(
                    "axum_keycloak_auth=trace"
                        .parse()
                        .expect("valid log directive"),
                ),
        )
        .init();
}

async fn setup_database(
    config: &OrganizationAppConfig,
) -> Result<DatabaseConnection, Box<dyn std::error::Error>> {
    let db =
        DatabaseConnection::connect_with_config(&config.database.to_connection_config()).await?;
    info!("Executing database migrations...");
    let mut migrator = migrator_with_table(
        combine_migrators([shared::database::migrator(), sqlx::migrate!("./migrations")]),
        "organization_api_migrations",
    );

    // The organization-specific migrations were consolidated into one script.
    // Ignore their retired version rows in databases that have not yet been reset.
    migrator.set_ignore_missing(true);
    migrator.run(db.pool()).await?;
    info!("Control schema migrations run successfully.");

    let tenant_slugs: Vec<String> =
        sqlx::query_scalar("SELECT slug FROM public.tenants ORDER BY slug")
            .fetch_all(db.pool())
            .await?;

    for tenant_slug in tenant_slugs {
        info!("Executing migrations for tenant '{}'...", tenant_slug);
        provision_tenant_schema(db.pool(), &tenant_slug, &migrator)
            .await
            .map_err(|err| err as Box<dyn std::error::Error>)?;
    }

    info!("Tenant schema migrations run successfully.");
    Ok(db)
}

async fn setup_messaging(
    config: &OrganizationAppConfig,
    db: DatabaseConnection,
) -> Result<(AppState, MessageConsumerRegistry), Box<dyn std::error::Error>> {
    info!("Initializing RabbitMQ publisher...");
    let publisher_client = create_rabbitmq_client(&config.rabbitmq).await?;
    RabbitmqSeed::new(&publisher_client).create().await?;
    let publisher = Arc::new(RabbitMqPublisher::new(publisher_client));
    let state = AppState::new_with_publisher(Arc::new(config.clone()), db, publisher);
    let consumer_client = create_rabbitmq_client(&config.rabbitmq).await?;

    let registry = register_events(&state, consumer_client)?;

    Ok((state, registry))
}

fn register_events(
    state: &AppState,
    consumer_client: RmqClient,
) -> Result<MessageConsumerRegistry, Box<dyn Error>> {
    let mut registry = MessageConsumerRegistry::new(consumer_client);
    registry.register::<ClientEvent, _>(
        CLIENT_EVENT_NAME,
        CLIENT_EVENT_VERSION,
        ClientEventHandler::new(state.clone()),
    )?;
    registry.register::<SupplierEvent, _>(
        SUPPLIER_EVENT_NAME,
        SUPPLIER_EVENT_VERSION,
        SupplierEventHandler::new(state.clone()),
    )?;
    registry.register::<ProductEvent, _>(
        PRODUCT_EVENT_NAME,
        PRODUCT_EVENT_VERSION,
        ProductEventHandler::new(state.clone()),
    )?;
    registry.start(ORGANIZATION_INPUT_QUEUE);
    Ok(registry)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();

    let config = Arc::new(OrganizationAppConfig::load().expect("Fail to load configurations"));
    let auth_layer = shared::auth::create_keycloak_layer(&config.auth)
        .await
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    let db = setup_database(&config).await?;
    let address = format!("{}:{}", config.server.host, config.server.port);
    let listener = TcpListener::bind(&address).await?;
    let (state, consumer_registry) = setup_messaging(&config, db).await?;

    info!("Organization API listening on http://{address}");
    let server_result = axum::serve(listener, create_router(state, auth_layer)).await;
    consumer_registry.shutdown().await;
    server_result?;
    Ok(())
}
