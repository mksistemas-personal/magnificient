use crate::config::AuthConfig;
use axum_keycloak_auth::{
    PassthroughMode, Url,
    instance::{KeycloakAuthInstance, KeycloakConfig},
    layer::{KeycloakAuthLayer, UnverifiedJwtHeaderLogging},
    validation::{Algorithm, ValidationPolicy},
};
use std::{error::Error, time::Duration};
use tracing::Level;

pub async fn create_keycloak_layer(
    auth: &AuthConfig,
) -> Result<KeycloakAuthLayer<String>, Box<dyn Error + Send + Sync>> {
    create_keycloak_layer_with_passthrough(auth, PassthroughMode::Block)
}

pub fn create_keycloak_layer_with_passthrough(
    auth: &AuthConfig,
    passthrough_mode: PassthroughMode,
) -> Result<KeycloakAuthLayer<String>, Box<dyn Error + Send + Sync>> {
    let keycloak_config = KeycloakConfig::builder()
        .server(Url::parse(&auth.keycloak_url)?)
        .realm(auth.realm.clone())
        .build();
    let validation_policy = ValidationPolicy::strict()
        .expected_issuers([keycloak_config.issuer()])
        .allowed_algorithms([Algorithm::RS256])
        .build()?;
    let http_client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(10))
        .build()?;
    let instance = KeycloakAuthInstance::builder(keycloak_config)
        .http_client(http_client)
        .build()?;

    Ok(KeycloakAuthLayer::<String>::builder()
        .instance(instance)
        .passthrough_mode(passthrough_mode)
        .expected_audiences(vec![auth.audience.clone()])
        .validation_policy(validation_policy)
        .dangerously_log_authentication_errors(Level::DEBUG)
        .dangerously_log_token_extraction_errors(Level::TRACE)
        .dangerously_log_unverified_jwt_header(UnverifiedJwtHeaderLogging::Metadata(Level::TRACE))
        .build())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Router,
        body::Body,
        http::{Request as HttpRequest, StatusCode, header::AUTHORIZATION},
        routing::get,
    };
    use tower::ServiceExt;

    fn test_auth_config() -> AuthConfig {
        AuthConfig {
            keycloak_url: "http://127.0.0.1:0/".to_string(),
            realm: "test-realm".to_string(),
            audience: "organization-api".to_string(),
        }
    }

    fn app(auth: &AuthConfig, passthrough_mode: PassthroughMode) -> Router {
        let auth_layer = create_keycloak_layer_with_passthrough(auth, passthrough_mode).unwrap();
        Router::new()
            .route("/protected", get(|| async { StatusCode::OK }))
            .route_layer(auth_layer)
    }

    #[tokio::test]
    async fn rejects_requests_without_a_bearer_token() {
        let response = app(&test_auth_config(), PassthroughMode::Block)
            .oneshot(
                HttpRequest::builder()
                    .uri("/protected")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn rejects_malformed_bearer_tokens() {
        let response = app(&test_auth_config(), PassthroughMode::Block)
            .oneshot(
                HttpRequest::builder()
                    .uri("/protected")
                    .header(AUTHORIZATION, "Bearer not-a-jwt")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn passthrough_allows_requests_without_a_bearer_token() {
        let response = app(&test_auth_config(), PassthroughMode::Pass)
            .oneshot(
                HttpRequest::builder()
                    .uri("/protected")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }
}
