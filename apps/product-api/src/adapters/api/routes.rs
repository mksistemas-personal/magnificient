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
            "/api/v1/{tenant}/products",
            post(handlers::create_product).get(handlers::find_products),
        )
        .route(
            "/api/v1/{tenant}/products/suppliers",
            post(handlers::create_supplier_product),
        )
        .route(
            "/api/v1/{tenant}/products/{id}",
            get(handlers::get_product)
                .put(handlers::update_product)
                .delete(handlers::delete_product),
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
