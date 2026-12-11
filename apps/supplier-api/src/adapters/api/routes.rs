use crate::adapters::api::handlers;
use crate::adapters::api::state::AppState;
use axum::{
    Router,
    extract::Request,
    response::IntoResponse,
    routing::Route,
    routing::{get, post},
};
use std::convert::Infallible;
use tower::{Layer, Service};
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};

pub fn create_router<L>(state: AppState, auth_layer: L) -> Router
where
    L: Layer<Route> + Clone + Send + Sync + 'static,
    L::Service: Service<Request> + Clone + Send + Sync + 'static,
    <L::Service as Service<Request>>::Error: Into<Infallible>,
    <L::Service as Service<Request>>::Future: Send + 'static,
    <L::Service as Service<Request>>::Response: IntoResponse,
{
    let public_routes = Router::new()
        .route("/health", get(handlers::health_check))
        .route("/api/v1/health", get(handlers::health_check));

    let protected_routes = Router::new()
        .route(
            "/api/v1/{tenant}/suppliers",
            post(handlers::create_supplier).get(handlers::find_suppliers),
        )
        .route(
            "/api/v1/{tenant}/suppliers/{id}",
            get(handlers::get_supplier)
                .put(handlers::update_supplier)
                .delete(handlers::delete_supplier),
        )
        .route_layer(auth_layer);

    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .layer(TraceLayer::new_for_http())
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(state)
}
