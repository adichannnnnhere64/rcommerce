use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use commerce_starter_kit::{
    core::commerce::{
        AddCartItemRequest, CheckoutRequest, CommerceCore, RefundOrderRequest, ShipOrderRequest,
        UpdateCartItemRequest,
    },
    domain::system::error::error::SystemError,
};
use std::sync::Arc;
use uuid::Uuid;
use validator::Validate;

#[derive(Clone)]
pub struct CommerceContext {
    pub commerce_core: CommerceCore,
}

pub async fn list_products(
    State(context): State<Arc<CommerceContext>>,
) -> Result<impl IntoResponse, SystemError> {
    Ok(Json(context.commerce_core.list_products().await?))
}

pub async fn get_product(
    State(context): State<Arc<CommerceContext>>,
    Path(product_id): Path<Uuid>,
) -> Result<impl IntoResponse, SystemError> {
    Ok(Json(context.commerce_core.get_product(product_id).await?))
}

pub async fn create_cart(
    State(context): State<Arc<CommerceContext>>,
) -> Result<impl IntoResponse, SystemError> {
    let cart = context.commerce_core.create_cart().await?;
    Ok((StatusCode::CREATED, Json(cart)))
}

pub async fn get_cart(
    State(context): State<Arc<CommerceContext>>,
    Path(cart_id): Path<Uuid>,
) -> Result<impl IntoResponse, SystemError> {
    Ok(Json(context.commerce_core.get_cart(cart_id).await?))
}

pub async fn add_cart_item(
    State(context): State<Arc<CommerceContext>>,
    Path(cart_id): Path<Uuid>,
    Json(request): Json<AddCartItemRequest>,
) -> Result<impl IntoResponse, SystemError> {
    validate(&request)?;
    Ok(Json(
        context
            .commerce_core
            .add_cart_item(cart_id, request)
            .await?,
    ))
}

pub async fn update_cart_item(
    State(context): State<Arc<CommerceContext>>,
    Path((cart_id, item_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<UpdateCartItemRequest>,
) -> Result<impl IntoResponse, SystemError> {
    validate(&request)?;
    Ok(Json(
        context
            .commerce_core
            .update_cart_item(cart_id, item_id, request)
            .await?,
    ))
}

pub async fn remove_cart_item(
    State(context): State<Arc<CommerceContext>>,
    Path((cart_id, item_id)): Path<(Uuid, Uuid)>,
) -> Result<impl IntoResponse, SystemError> {
    Ok(Json(
        context
            .commerce_core
            .remove_cart_item(cart_id, item_id)
            .await?,
    ))
}

pub async fn checkout_cart(
    State(context): State<Arc<CommerceContext>>,
    Path(cart_id): Path<Uuid>,
    Json(request): Json<CheckoutRequest>,
) -> Result<impl IntoResponse, SystemError> {
    validate(&request)?;
    let order = context
        .commerce_core
        .checkout_cart(cart_id, request)
        .await?;
    Ok((StatusCode::CREATED, Json(order)))
}

pub async fn get_order(
    State(context): State<Arc<CommerceContext>>,
    Path(order_id): Path<Uuid>,
) -> Result<impl IntoResponse, SystemError> {
    Ok(Json(context.commerce_core.get_order(order_id).await?))
}

pub async fn pay_order(
    State(context): State<Arc<CommerceContext>>,
    Path(order_id): Path<Uuid>,
) -> Result<impl IntoResponse, SystemError> {
    Ok(Json(context.commerce_core.pay_order(order_id).await?))
}

pub async fn ship_order(
    State(context): State<Arc<CommerceContext>>,
    Path(order_id): Path<Uuid>,
    Json(request): Json<ShipOrderRequest>,
) -> Result<impl IntoResponse, SystemError> {
    Ok(Json(
        context
            .commerce_core
            .ship_order(order_id, request)
            .await?,
    ))
}

pub async fn refund_order(
    State(context): State<Arc<CommerceContext>>,
    Path(order_id): Path<Uuid>,
    Json(request): Json<RefundOrderRequest>,
) -> Result<impl IntoResponse, SystemError> {
    Ok(Json(
        context
            .commerce_core
            .refund_order(order_id, request)
            .await?,
    ))
}

fn validate<T: Validate>(value: &T) -> Result<(), SystemError> {
    value.validate().map_err(|error| {
        SystemError::new(axum::http::StatusCode::BAD_REQUEST, error.to_string())
    })
}
