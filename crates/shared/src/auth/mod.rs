use crate::config::AuthConfig;
use axum::{
    extract::{Request, State},
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::Route,
};
use axum_keycloak_auth::PassthroughMode;
use reqwest::Url;
use serde::Deserialize;
use std::{convert::Infallible, error::Error, io, sync::Arc, time::Duration};
use tower::{Layer, Service};

#[derive(Clone)]
struct KeycloakIntrospectionState {
    http_client: reqwest::Client,
    endpoint: Url,
    client_id: String,
    client_secret: String,
    expected_issuer: String,
    audience: String,
    allow_missing_token: bool,
}

#[derive(Deserialize)]
struct IntrospectionResponse {
    active: bool,
    #[serde(default)]
    iss: Option<String>,
    #[serde(default)]
    aud: Option<Audience>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Audience {
    Single(String),
    Multiple(Vec<String>),
}

impl Audience {
    fn contains(&self, expected: &str) -> bool {
        match self {
            Self::Single(audience) => audience == expected,
            Self::Multiple(audiences) => audiences.iter().any(|audience| audience == expected),
        }
    }
}

pub async fn create_keycloak_layer(
    auth: &AuthConfig,
) -> Result<
    impl Layer<
        Route,
        Service: Service<
            Request,
            Error: Into<Infallible>,
            Future: Send + 'static,
            Response: IntoResponse,
        > + Clone
                     + Send
                     + Sync
                     + 'static,
    > + Clone
    + Send
    + Sync
    + 'static,
    Box<dyn Error + Send + Sync>,
> {
    create_keycloak_layer_with_passthrough(auth, PassthroughMode::Block)
}

pub fn create_keycloak_layer_with_passthrough(
    auth: &AuthConfig,
    passthrough_mode: PassthroughMode,
) -> Result<
    impl Layer<
        Route,
        Service: Service<
            Request,
            Error: Into<Infallible>,
            Future: Send + 'static,
            Response: IntoResponse,
        > + Clone
                     + Send
                     + Sync
                     + 'static,
    > + Clone
    + Send
    + Sync
    + 'static,
    Box<dyn Error + Send + Sync>,
> {
    let mut realm_url = Url::parse(&auth.keycloak_url)?;
    realm_url.set_query(None);
    realm_url.set_fragment(None);
    if !realm_url.path().ends_with('/') {
        realm_url.set_path(&format!("{}/", realm_url.path()));
    }
    {
        let mut path_segments = realm_url
            .path_segments_mut()
            .map_err(|_| io::Error::other("Keycloak URL cannot be used as a base URL"))?;
        path_segments
            .pop_if_empty()
            .push("realms")
            .push(&auth.realm);
    }
    let expected_issuer = realm_url.as_str().trim_end_matches('/').to_string();
    {
        let mut path_segments = realm_url
            .path_segments_mut()
            .map_err(|_| io::Error::other("Keycloak URL cannot be used as a base URL"))?;
        path_segments
            .push("protocol")
            .push("openid-connect")
            .push("token")
            .push("introspect");
    }

    let http_client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(10))
        .build()?;

    let state = Arc::new(KeycloakIntrospectionState {
        http_client,
        endpoint: realm_url,
        client_id: auth.client_id.clone(),
        client_secret: auth.client_secret.clone(),
        expected_issuer,
        audience: auth.audience.clone(),
        allow_missing_token: matches!(passthrough_mode, PassthroughMode::Pass),
    });

    Ok(middleware::from_fn_with_state(
        state,
        introspect_keycloak_token,
    ))
}

async fn introspect_keycloak_token(
    State(state): State<Arc<KeycloakIntrospectionState>>,
    request: Request,
    next: Next,
) -> Response {
    let token = match bearer_token(request.headers()) {
        Some(token) => token,
        None if state.allow_missing_token && !request.headers().contains_key(AUTHORIZATION) => {
            return next.run(request).await;
        }
        None => return StatusCode::UNAUTHORIZED.into_response(),
    };

    let response = match state
        .http_client
        .post(state.endpoint.clone())
        .basic_auth(&state.client_id, Some(&state.client_secret))
        .form(&[("token", token)])
        .send()
        .await
    {
        Ok(response) if response.status().is_success() => response,
        Ok(_) => return StatusCode::BAD_GATEWAY.into_response(),
        Err(_) => return StatusCode::SERVICE_UNAVAILABLE.into_response(),
    };

    let introspection = match response.json::<IntrospectionResponse>().await {
        Ok(introspection) => introspection,
        Err(_) => return StatusCode::BAD_GATEWAY.into_response(),
    };

    let valid = introspection.active
        && introspection.iss.as_deref() == Some(state.expected_issuer.as_str())
        && introspection
            .aud
            .as_ref()
            .is_some_and(|audience| audience.contains(&state.audience));
    if !valid {
        return StatusCode::UNAUTHORIZED.into_response();
    }

    next.run(request).await
}

fn bearer_token(headers: &HeaderMap) -> Option<String> {
    let value = headers.get(AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer") || token.is_empty() || token.contains(' ') {
        return None;
    }
    Some(token.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Json, Router,
        body::Body,
        extract::State,
        http::{Request as HttpRequest, header::HeaderMap},
        routing::{get, post},
    };
    use serde_json::{Value, json};
    use tokio::{net::TcpListener, task::JoinHandle};
    use tower::ServiceExt;

    #[derive(Clone)]
    struct MockKeycloakState {
        issuer: String,
        active: bool,
        expected_auth: String,
    }

    async fn introspection_endpoint(
        State(state): State<MockKeycloakState>,
        headers: HeaderMap,
        body: axum::body::Bytes,
    ) -> Json<Value> {
        let authorized = headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            == Some(state.expected_auth.as_str());
        let token_present = body.as_ref() == b"token=test-token";

        Json(json!({
            "active": state.active && authorized && token_present,
            "iss": state.issuer,
            "aud": ["organization-api"]
        }))
    }

    async fn start_mock_keycloak(active: bool) -> (String, JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let issuer = format!("http://{address}/realms/test-realm");
        let state = MockKeycloakState {
            issuer: issuer.clone(),
            active,
            expected_auth: "Basic b3JnYW5pemF0aW9uLWFwaS1jbGllbnQ6bG9jYWwtZGV2LXNlY3JldA=="
                .to_string(),
        };
        let app = Router::new()
            .route(
                "/realms/test-realm/protocol/openid-connect/token/introspect",
                post(introspection_endpoint),
            )
            .with_state(state);
        let server = tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        (format!("http://{address}/"), server)
    }

    fn test_auth_config(keycloak_url: String) -> AuthConfig {
        AuthConfig {
            keycloak_url,
            realm: "test-realm".to_string(),
            audience: "organization-api".to_string(),
            client_id: "organization-api-client".to_string(),
            client_secret: "local-dev-secret".to_string(),
        }
    }

    fn app(auth: &AuthConfig, passthrough_mode: PassthroughMode) -> Router {
        let auth_layer = create_keycloak_layer_with_passthrough(auth, passthrough_mode).unwrap();
        Router::new()
            .route("/protected", get(|| async { StatusCode::OK }))
            .route_layer(auth_layer)
    }

    #[tokio::test]
    async fn introspects_tokens_using_client_credentials() {
        let (keycloak_url, server) = start_mock_keycloak(true).await;
        let response = app(&test_auth_config(keycloak_url), PassthroughMode::Block)
            .oneshot(
                HttpRequest::builder()
                    .uri("/protected")
                    .header(AUTHORIZATION, "Bearer test-token")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        server.abort();
    }

    #[tokio::test]
    async fn rejects_inactive_tokens() {
        let (keycloak_url, server) = start_mock_keycloak(false).await;
        let response = app(&test_auth_config(keycloak_url), PassthroughMode::Block)
            .oneshot(
                HttpRequest::builder()
                    .uri("/protected")
                    .header(AUTHORIZATION, "Bearer test-token")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        server.abort();
    }

    #[tokio::test]
    async fn passthrough_allows_requests_without_a_bearer_token() {
        let response = app(
            &test_auth_config("http://127.0.0.1:0/".to_string()),
            PassthroughMode::Pass,
        )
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
