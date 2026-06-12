use super::handlers::debug::debug::{self, DebugContext};
use super::handlers::v1::commerce::{self, CommerceContext};
use axum::routing::{get, patch, post};
use axum::{middleware, Router};
use commerce_starter_kit::core::commerce as commerce_core;
use commerce_starter_kit::domain::web::middleware::error::{error, ErrorContext};
use commerce_starter_kit::domain::web::middleware::logging::{logging, LoggingContext};
use commerce_starter_kit::lib::logger::logger;
use commerce_starter_kit::lib::server::server::{self, Axum};
use sqlx::{postgres, PgPool};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

pub struct MuxConfig<'a> {
    pub environment: String,
    pub web_address: String,
    pub web_port: u16,
    pub debug_address: String,
    pub debug_port: u16,
    pub logger: &'a logger::Logger,
    pub db: postgres::PgPool,
}

pub fn new_mux(config: MuxConfig) -> Result<(Axum, Axum), axum::Error> {
    let v1_routes = initialise_v1_web_routing(&config).layer(
        ServiceBuilder::new()
            .layer(middleware::from_fn_with_state(
                LoggingContext {
                    log: config.logger.clone(),
                },
                logging,
            ))
            .layer(middleware::from_fn_with_state(ErrorContext, error)),
    );

    let web_mux = server::new(server::Config {
        web_address: config.web_address.clone(),
        port: config.web_port,
        router: Router::new()
            .merge(v1_routes)
            .layer(TraceLayer::new_for_http())
            .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any)),
    });

    let debug_routes = initialise_debug_routing(config.db.clone()).layer(
        ServiceBuilder::new().layer(middleware::from_fn_with_state(
            LoggingContext {
                log: config.logger.clone(),
            },
            logging,
        )),
    );

    let debug_mux = server::new(server::Config {
        web_address: config.debug_address.clone(),
        port: config.debug_port,
        router: Router::new()
            .merge(debug_routes)
            .layer(TraceLayer::new_for_http()),
    });

    config.logger.info_w(
        format!("commerce API started in {} mode", config.environment).as_str(),
        Some("Mux"),
    );

    Ok((web_mux, debug_mux))
}

fn initialise_debug_routing(db: PgPool) -> axum::Router {
    let debug_context = DebugContext { db };

    axum::Router::new()
        .route("/debug/database", get(debug::check_database_status))
        .with_state(Arc::new(debug_context))
}

fn initialise_v1_web_routing(config: &MuxConfig) -> axum::Router {
    let commerce_context = CommerceContext {
        commerce_core: commerce_core::new_core(&config.db),
    };

    axum::Router::new()
        .route("/v1/products", get(commerce::list_products))
        .route("/v1/products/{product_id}", get(commerce::get_product))
        .route("/v1/carts", post(commerce::create_cart))
        .route("/v1/carts/{cart_id}", get(commerce::get_cart))
        .route("/v1/carts/{cart_id}/items", post(commerce::add_cart_item))
        .route(
            "/v1/carts/{cart_id}/items/{item_id}",
            patch(commerce::update_cart_item).delete(commerce::remove_cart_item),
        )
        .route(
            "/v1/carts/{cart_id}/checkout",
            post(commerce::checkout_cart),
        )
        .route("/v1/orders/{order_id}", get(commerce::get_order))
        .route("/v1/orders/{order_id}/pay", post(commerce::pay_order))
        .route("/v1/orders/{order_id}/ship", post(commerce::ship_order))
        .route(
            "/v1/orders/{order_id}/refund",
            post(commerce::refund_order),
        )
        .with_state(Arc::new(commerce_context))
}
