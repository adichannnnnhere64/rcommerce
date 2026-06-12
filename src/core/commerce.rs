use crate::domain::system::error::error::SystemError;
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool, Postgres, Row, Transaction};
use uuid::Uuid;
use validator::Validate;

#[derive(Clone)]
pub struct CommerceCore {
    db: PgPool,
}

pub fn new_core(db: &PgPool) -> CommerceCore {
    CommerceCore { db: db.clone() }
}

#[derive(Debug, Serialize, FromRow)]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub price_cents: i32,
    pub inventory_count: i32,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Cart {
    pub id: Uuid,
    pub status: String,
    pub customer_email: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CartItem {
    pub id: Uuid,
    pub cart_id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub unit_price_cents: i32,
    pub quantity: i32,
    pub line_total_cents: i32,
}

#[derive(Debug, Serialize)]
pub struct CartResponse {
    pub cart: Cart,
    pub items: Vec<CartItem>,
    pub total_cents: i32,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Order {
    pub id: Uuid,
    pub cart_id: Uuid,
    pub customer_email: String,
    pub shipping_name: String,
    pub shipping_line1: String,
    pub shipping_city: String,
    pub shipping_state: String,
    pub shipping_postal_code: String,
    pub shipping_country: String,
    pub status: String,
    pub total_cents: i32,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Serialize, FromRow)]
pub struct OrderItem {
    pub id: Uuid,
    pub order_id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub unit_price_cents: i32,
    pub quantity: i32,
    pub line_total_cents: i32,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Payment {
    pub id: Uuid,
    pub order_id: Uuid,
    pub status: String,
    pub amount_cents: i32,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Shipment {
    pub id: Uuid,
    pub order_id: Uuid,
    pub status: String,
    pub carrier: String,
    pub tracking_number: String,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Refund {
    pub id: Uuid,
    pub order_id: Uuid,
    pub payment_id: Uuid,
    pub status: String,
    pub amount_cents: i32,
    pub reason: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Serialize)]
pub struct OrderResponse {
    pub order: Order,
    pub items: Vec<OrderItem>,
    pub payment: Option<Payment>,
    pub shipment: Option<Shipment>,
    pub refund: Option<Refund>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct AddCartItemRequest {
    pub product_id: Uuid,
    #[validate(range(min = 1, max = 99))]
    pub quantity: i32,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateCartItemRequest {
    #[validate(range(min = 1, max = 99))]
    pub quantity: i32,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CheckoutRequest {
    #[validate(email)]
    pub customer_email: String,
    #[validate(length(min = 1))]
    pub shipping_name: String,
    #[validate(length(min = 1))]
    pub shipping_line1: String,
    #[validate(length(min = 1))]
    pub shipping_city: String,
    #[validate(length(min = 1))]
    pub shipping_state: String,
    #[validate(length(min = 1))]
    pub shipping_postal_code: String,
    #[validate(length(min = 2))]
    pub shipping_country: String,
}

#[derive(Debug, Deserialize)]
pub struct ShipOrderRequest {
    pub carrier: Option<String>,
    pub tracking_number: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RefundOrderRequest {
    pub reason: Option<String>,
}

impl CommerceCore {
    pub async fn list_products(&self) -> Result<Vec<Product>, SystemError> {
        sqlx::query_as::<_, Product>(
            "
            SELECT id, name, description, price_cents, inventory_count
            FROM products
            ORDER BY name
            ",
        )
        .fetch_all(&self.db)
        .await
        .map_err(internal_error)
    }

    pub async fn get_product(&self, id: Uuid) -> Result<Product, SystemError> {
        sqlx::query_as::<_, Product>(
            "
            SELECT id, name, description, price_cents, inventory_count
            FROM products
            WHERE id = $1
            ",
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await
        .map_err(internal_error)?
        .ok_or_else(|| not_found("product not found"))
    }

    pub async fn create_cart(&self) -> Result<CartResponse, SystemError> {
        let cart = sqlx::query_as::<_, Cart>(
            "
            INSERT INTO carts DEFAULT VALUES
            RETURNING id, status, customer_email, created_at
            ",
        )
        .fetch_one(&self.db)
        .await
        .map_err(internal_error)?;

        Ok(CartResponse {
            cart,
            items: Vec::new(),
            total_cents: 0,
        })
    }

    pub async fn get_cart(&self, cart_id: Uuid) -> Result<CartResponse, SystemError> {
        fetch_cart_response(&self.db, cart_id).await
    }

    pub async fn add_cart_item(
        &self,
        cart_id: Uuid,
        request: AddCartItemRequest,
    ) -> Result<CartResponse, SystemError> {
        let mut tx = self.db.begin().await.map_err(internal_error)?;
        ensure_open_cart(&mut tx, cart_id).await?;

        let product = fetch_product_for_update(&mut tx, request.product_id).await?;
        if product.inventory_count < request.quantity {
            return Err(bad_request("not enough inventory for this product"));
        }

        sqlx::query(
            "
            INSERT INTO cart_items (cart_id, product_id, quantity)
            VALUES ($1, $2, $3)
            ON CONFLICT (cart_id, product_id)
            DO UPDATE SET quantity = cart_items.quantity + EXCLUDED.quantity
            ",
        )
        .bind(cart_id)
        .bind(request.product_id)
        .bind(request.quantity)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;

        tx.commit().await.map_err(internal_error)?;
        self.get_cart(cart_id).await
    }

    pub async fn update_cart_item(
        &self,
        cart_id: Uuid,
        item_id: Uuid,
        request: UpdateCartItemRequest,
    ) -> Result<CartResponse, SystemError> {
        let mut tx = self.db.begin().await.map_err(internal_error)?;
        ensure_open_cart(&mut tx, cart_id).await?;

        let row = sqlx::query(
            "
            SELECT p.inventory_count
            FROM cart_items ci
            JOIN products p ON p.id = ci.product_id
            WHERE ci.id = $1 AND ci.cart_id = $2
            FOR UPDATE OF p
            ",
        )
        .bind(item_id)
        .bind(cart_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(internal_error)?
        .ok_or_else(|| not_found("cart item not found"))?;

        let inventory_count: i32 = row.get("inventory_count");
        if inventory_count < request.quantity {
            return Err(bad_request("not enough inventory for this product"));
        }

        sqlx::query(
            "
            UPDATE cart_items
            SET quantity = $1
            WHERE id = $2 AND cart_id = $3
            ",
        )
        .bind(request.quantity)
        .bind(item_id)
        .bind(cart_id)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;

        tx.commit().await.map_err(internal_error)?;
        self.get_cart(cart_id).await
    }

    pub async fn remove_cart_item(
        &self,
        cart_id: Uuid,
        item_id: Uuid,
    ) -> Result<CartResponse, SystemError> {
        let mut tx = self.db.begin().await.map_err(internal_error)?;
        ensure_open_cart(&mut tx, cart_id).await?;

        let result = sqlx::query(
            "
            DELETE FROM cart_items
            WHERE id = $1 AND cart_id = $2
            ",
        )
        .bind(item_id)
        .bind(cart_id)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;

        if result.rows_affected() == 0 {
            return Err(not_found("cart item not found"));
        }

        tx.commit().await.map_err(internal_error)?;
        self.get_cart(cart_id).await
    }

    pub async fn checkout_cart(
        &self,
        cart_id: Uuid,
        request: CheckoutRequest,
    ) -> Result<OrderResponse, SystemError> {
        let mut tx = self.db.begin().await.map_err(internal_error)?;
        ensure_open_cart(&mut tx, cart_id).await?;

        let items = fetch_cart_items(&mut tx, cart_id).await?;
        if items.is_empty() {
            return Err(bad_request("cart is empty"));
        }

        for item in &items {
            let product = fetch_product_for_update(&mut tx, item.product_id).await?;
            if product.inventory_count < item.quantity {
                return Err(bad_request(format!(
                    "{} does not have enough inventory",
                    item.product_name
                )));
            }
        }

        for item in &items {
            sqlx::query(
                "
                UPDATE products
                SET inventory_count = inventory_count - $1
                WHERE id = $2
                ",
            )
            .bind(item.quantity)
            .bind(item.product_id)
            .execute(&mut *tx)
            .await
            .map_err(internal_error)?;
        }

        let total_cents = calculate_total(&items);
        let order = sqlx::query_as::<_, Order>(
            "
            INSERT INTO orders (
                cart_id, customer_email, shipping_name, shipping_line1,
                shipping_city, shipping_state, shipping_postal_code,
                shipping_country, status, total_cents
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'pending_payment', $9)
            RETURNING id, cart_id, customer_email, shipping_name, shipping_line1,
                shipping_city, shipping_state, shipping_postal_code,
                shipping_country, status, total_cents, created_at
            ",
        )
        .bind(cart_id)
        .bind(&request.customer_email)
        .bind(&request.shipping_name)
        .bind(&request.shipping_line1)
        .bind(&request.shipping_city)
        .bind(&request.shipping_state)
        .bind(&request.shipping_postal_code)
        .bind(&request.shipping_country)
        .bind(total_cents)
        .fetch_one(&mut *tx)
        .await
        .map_err(internal_error)?;

        for item in &items {
            sqlx::query(
                "
                INSERT INTO order_items (
                    order_id, product_id, product_name, unit_price_cents,
                    quantity, line_total_cents
                )
                VALUES ($1, $2, $3, $4, $5, $6)
                ",
            )
            .bind(order.id)
            .bind(item.product_id)
            .bind(&item.product_name)
            .bind(item.unit_price_cents)
            .bind(item.quantity)
            .bind(item.line_total_cents)
            .execute(&mut *tx)
            .await
            .map_err(internal_error)?;
        }

        sqlx::query(
            "
            UPDATE carts
            SET status = 'checked_out', customer_email = $1
            WHERE id = $2
            ",
        )
        .bind(&request.customer_email)
        .bind(cart_id)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;

        tx.commit().await.map_err(internal_error)?;
        self.get_order(order.id).await
    }

    pub async fn get_order(&self, order_id: Uuid) -> Result<OrderResponse, SystemError> {
        fetch_order_response(&self.db, order_id).await
    }

    pub async fn pay_order(&self, order_id: Uuid) -> Result<OrderResponse, SystemError> {
        let mut tx = self.db.begin().await.map_err(internal_error)?;
        let order = fetch_order_for_update(&mut tx, order_id).await?;

        if !can_pay(&order.status) {
            return Err(bad_request("only pending orders can be paid"));
        }

        sqlx::query(
            "
            INSERT INTO payments (order_id, status, amount_cents)
            VALUES ($1, 'succeeded', $2)
            ",
        )
        .bind(order.id)
        .bind(order.total_cents)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;

        sqlx::query(
            "
            UPDATE orders
            SET status = 'paid'
            WHERE id = $1
            ",
        )
        .bind(order.id)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;

        tx.commit().await.map_err(internal_error)?;
        self.get_order(order_id).await
    }

    pub async fn ship_order(
        &self,
        order_id: Uuid,
        request: ShipOrderRequest,
    ) -> Result<OrderResponse, SystemError> {
        let mut tx = self.db.begin().await.map_err(internal_error)?;
        let order = fetch_order_for_update(&mut tx, order_id).await?;

        if !can_ship(&order.status) {
            return Err(bad_request("only paid orders can be shipped"));
        }

        let carrier = request.carrier.unwrap_or_else(|| "Starter Ship".to_string());
        let tracking_number = request
            .tracking_number
            .unwrap_or_else(|| format!("DEMO-{}", Uuid::new_v4().simple()));

        sqlx::query(
            "
            INSERT INTO shipments (order_id, status, carrier, tracking_number)
            VALUES ($1, 'shipped', $2, $3)
            ",
        )
        .bind(order.id)
        .bind(carrier)
        .bind(tracking_number)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;

        sqlx::query(
            "
            UPDATE orders
            SET status = 'shipped'
            WHERE id = $1
            ",
        )
        .bind(order.id)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;

        tx.commit().await.map_err(internal_error)?;
        self.get_order(order_id).await
    }

    pub async fn refund_order(
        &self,
        order_id: Uuid,
        request: RefundOrderRequest,
    ) -> Result<OrderResponse, SystemError> {
        let mut tx = self.db.begin().await.map_err(internal_error)?;
        let order = fetch_order_for_update(&mut tx, order_id).await?;

        if !can_refund(&order.status) {
            return Err(bad_request("only paid or shipped orders can be refunded"));
        }

        let payment = sqlx::query_as::<_, Payment>(
            "
            SELECT id, order_id, status, amount_cents, created_at
            FROM payments
            WHERE order_id = $1 AND status = 'succeeded'
            ORDER BY created_at DESC
            LIMIT 1
            ",
        )
        .bind(order.id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(internal_error)?
        .ok_or_else(|| bad_request("order has no successful payment to refund"))?;

        sqlx::query(
            "
            INSERT INTO refunds (order_id, payment_id, status, amount_cents, reason)
            VALUES ($1, $2, 'succeeded', $3, $4)
            ",
        )
        .bind(order.id)
        .bind(payment.id)
        .bind(payment.amount_cents)
        .bind(request.reason)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;

        sqlx::query(
            "
            UPDATE payments
            SET status = 'refunded'
            WHERE id = $1
            ",
        )
        .bind(payment.id)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;

        sqlx::query(
            "
            UPDATE orders
            SET status = 'refunded'
            WHERE id = $1
            ",
        )
        .bind(order.id)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;

        tx.commit().await.map_err(internal_error)?;
        self.get_order(order_id).await
    }
}

pub fn calculate_total(items: &[CartItem]) -> i32 {
    items.iter().map(|item| item.line_total_cents).sum()
}

fn can_pay(status: &str) -> bool {
    status == "pending_payment"
}

fn can_ship(status: &str) -> bool {
    status == "paid"
}

fn can_refund(status: &str) -> bool {
    status == "paid" || status == "shipped"
}

async fn fetch_cart_response(db: &PgPool, cart_id: Uuid) -> Result<CartResponse, SystemError> {
    let cart = sqlx::query_as::<_, Cart>(
        "
        SELECT id, status, customer_email, created_at
        FROM carts
        WHERE id = $1
        ",
    )
    .bind(cart_id)
    .fetch_optional(db)
    .await
    .map_err(internal_error)?
    .ok_or_else(|| not_found("cart not found"))?;

    let items = fetch_cart_items_from_pool(db, cart_id).await?;
    let total_cents = calculate_total(&items);

    Ok(CartResponse {
        cart,
        items,
        total_cents,
    })
}

async fn fetch_cart_items_from_pool(
    db: &PgPool,
    cart_id: Uuid,
) -> Result<Vec<CartItem>, SystemError> {
    sqlx::query_as::<_, CartItem>(
        "
        SELECT ci.id, ci.cart_id, ci.product_id, p.name AS product_name,
            p.price_cents AS unit_price_cents, ci.quantity,
            p.price_cents * ci.quantity AS line_total_cents
        FROM cart_items ci
        JOIN products p ON p.id = ci.product_id
        WHERE ci.cart_id = $1
        ORDER BY ci.created_at
        ",
    )
    .bind(cart_id)
    .fetch_all(db)
    .await
    .map_err(internal_error)
}

async fn fetch_cart_items(
    tx: &mut Transaction<'_, Postgres>,
    cart_id: Uuid,
) -> Result<Vec<CartItem>, SystemError> {
    sqlx::query_as::<_, CartItem>(
        "
        SELECT ci.id, ci.cart_id, ci.product_id, p.name AS product_name,
            p.price_cents AS unit_price_cents, ci.quantity,
            p.price_cents * ci.quantity AS line_total_cents
        FROM cart_items ci
        JOIN products p ON p.id = ci.product_id
        WHERE ci.cart_id = $1
        ORDER BY ci.created_at
        ",
    )
    .bind(cart_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(internal_error)
}

async fn fetch_order_response(db: &PgPool, order_id: Uuid) -> Result<OrderResponse, SystemError> {
    let order = sqlx::query_as::<_, Order>(
        "
        SELECT id, cart_id, customer_email, shipping_name, shipping_line1,
            shipping_city, shipping_state, shipping_postal_code,
            shipping_country, status, total_cents, created_at
        FROM orders
        WHERE id = $1
        ",
    )
    .bind(order_id)
    .fetch_optional(db)
    .await
    .map_err(internal_error)?
    .ok_or_else(|| not_found("order not found"))?;

    let items = sqlx::query_as::<_, OrderItem>(
        "
        SELECT id, order_id, product_id, product_name, unit_price_cents,
            quantity, line_total_cents
        FROM order_items
        WHERE order_id = $1
        ORDER BY id
        ",
    )
    .bind(order_id)
    .fetch_all(db)
    .await
    .map_err(internal_error)?;

    let payment = sqlx::query_as::<_, Payment>(
        "
        SELECT id, order_id, status, amount_cents, created_at
        FROM payments
        WHERE order_id = $1
        ORDER BY created_at DESC
        LIMIT 1
        ",
    )
    .bind(order_id)
    .fetch_optional(db)
    .await
    .map_err(internal_error)?;

    let shipment = sqlx::query_as::<_, Shipment>(
        "
        SELECT id, order_id, status, carrier, tracking_number, created_at
        FROM shipments
        WHERE order_id = $1
        ORDER BY created_at DESC
        LIMIT 1
        ",
    )
    .bind(order_id)
    .fetch_optional(db)
    .await
    .map_err(internal_error)?;

    let refund = sqlx::query_as::<_, Refund>(
        "
        SELECT id, order_id, payment_id, status, amount_cents, reason, created_at
        FROM refunds
        WHERE order_id = $1
        ORDER BY created_at DESC
        LIMIT 1
        ",
    )
    .bind(order_id)
    .fetch_optional(db)
    .await
    .map_err(internal_error)?;

    Ok(OrderResponse {
        order,
        items,
        payment,
        shipment,
        refund,
    })
}

async fn ensure_open_cart(
    tx: &mut Transaction<'_, Postgres>,
    cart_id: Uuid,
) -> Result<(), SystemError> {
    let status = sqlx::query("SELECT status FROM carts WHERE id = $1 FOR UPDATE")
        .bind(cart_id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(internal_error)?
        .ok_or_else(|| not_found("cart not found"))?
        .get::<String, _>("status");

    if status != "open" {
        return Err(bad_request("cart is no longer open"));
    }

    Ok(())
}

async fn fetch_product_for_update(
    tx: &mut Transaction<'_, Postgres>,
    product_id: Uuid,
) -> Result<Product, SystemError> {
    sqlx::query_as::<_, Product>(
        "
        SELECT id, name, description, price_cents, inventory_count
        FROM products
        WHERE id = $1
        FOR UPDATE
        ",
    )
    .bind(product_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(internal_error)?
    .ok_or_else(|| not_found("product not found"))
}

async fn fetch_order_for_update(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
) -> Result<Order, SystemError> {
    sqlx::query_as::<_, Order>(
        "
        SELECT id, cart_id, customer_email, shipping_name, shipping_line1,
            shipping_city, shipping_state, shipping_postal_code,
            shipping_country, status, total_cents, created_at
        FROM orders
        WHERE id = $1
        FOR UPDATE
        ",
    )
    .bind(order_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(internal_error)?
    .ok_or_else(|| not_found("order not found"))
}

fn bad_request(message: impl Into<String>) -> SystemError {
    SystemError::new(axum::http::StatusCode::BAD_REQUEST, message)
}

fn not_found(message: impl Into<String>) -> SystemError {
    SystemError::new(axum::http::StatusCode::NOT_FOUND, message)
}

fn internal_error(error: sqlx::Error) -> SystemError {
    SystemError::new(
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        error.to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(quantity: i32, unit_price_cents: i32) -> CartItem {
        CartItem {
            id: Uuid::new_v4(),
            cart_id: Uuid::new_v4(),
            product_id: Uuid::new_v4(),
            product_name: "Demo".to_string(),
            unit_price_cents,
            quantity,
            line_total_cents: quantity * unit_price_cents,
        }
    }

    #[test]
    fn calculate_total_sums_cart_lines() {
        let items = vec![item(2, 1299), item(1, 500)];
        assert_eq!(calculate_total(&items), 3098);
    }

    #[test]
    fn payment_only_allows_pending_orders() {
        assert!(can_pay("pending_payment"));
        assert!(!can_pay("paid"));
        assert!(!can_pay("shipped"));
    }

    #[test]
    fn shipping_only_allows_paid_orders() {
        assert!(can_ship("paid"));
        assert!(!can_ship("pending_payment"));
        assert!(!can_ship("refunded"));
    }

    #[test]
    fn refund_allows_paid_or_shipped_orders() {
        assert!(can_refund("paid"));
        assert!(can_refund("shipped"));
        assert!(!can_refund("pending_payment"));
        assert!(!can_refund("refunded"));
    }
}
