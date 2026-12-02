use crate::config::AuthConfig;
use axum_keycloak_auth::{
    PassthroughMode, Url,
    instance::{KeycloakAuthInstance, KeycloakConfig},
    layer::KeycloakAuthLayer,
    validation::{Algorithm, ValidationPolicy},
};
use std::{error::Error, time::Duration};

pub async fn create_keycloak_layer(
    auth: &AuthConfig,
) -> Result<KeycloakAuthLayer<String>, Box<dyn Error + Send + Sync>> {
    create_keycloak_layer_with_passthrough(auth, PassthroughMode::Block)
}

pub fn create_keycloak_layer_with_passthrough(
    auth: &AuthConfig,
    passthrough_mode: PassthroughMode,
) -> Result<KeycloakAuthLayer<String>, Box<dyn Error + Send + Sync>> {
    let keycloak = KeycloakConfig::builder()
        .server(Url::parse(&auth.keycloak_url)?)
        .realm(auth.realm.clone())
        .build();

    let policy = ValidationPolicy::strict()
        .expected_issuers([keycloak.issuer()])
        .allowed_algorithms([Algorithm::RS256])
        .build()?;

    let http_client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(10))
        .build()?;

    let instance = KeycloakAuthInstance::builder(keycloak)
        .http_client(http_client)
        .build()?;

    Ok(KeycloakAuthLayer::<String>::builder()
        .instance(instance)
        .passthrough_mode(passthrough_mode)
        .expected_audiences(vec![auth.audience.clone()])
        .validation_policy(policy)
        .build())
}
