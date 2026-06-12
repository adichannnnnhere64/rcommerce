# Commerce Starter Kit

A small e-commerce starter kit with a Rust Axum API, Postgres, and a Vite React frontend.

The app demonstrates the basic commerce lifecycle:

1. Browse products.
2. Add products to a cart.
3. Purchase with guest checkout.
4. Simulate payment.
5. Ship the order.
6. Refund the order.

Payments and refunds are simulated records in Postgres. No Stripe account or external service is required.

## Prerequisites

- Rust and Cargo
- Node.js 22+
- Docker, if you want the bundled Postgres setup

## Quick Start

The checked-in defaults work for local development. If you want local overrides, copy the example environment file:

```sh
cp .env.example .env
```

Start Postgres:

```sh
make db
```

In another terminal, start the API:

```sh
make api
```

In another terminal, install and run the frontend:

```sh
cd web
npm install
npm run dev
```

Open `http://localhost:5173`.

You can also run everything with Docker:

```sh
make docker-up
```

## API Routes

- `GET /v1/products`
- `GET /v1/products/{product_id}`
- `POST /v1/carts`
- `GET /v1/carts/{cart_id}`
- `POST /v1/carts/{cart_id}/items`
- `PATCH /v1/carts/{cart_id}/items/{item_id}`
- `DELETE /v1/carts/{cart_id}/items/{item_id}`
- `POST /v1/carts/{cart_id}/checkout`
- `GET /v1/orders/{order_id}`
- `POST /v1/orders/{order_id}/pay`
- `POST /v1/orders/{order_id}/ship`
- `POST /v1/orders/{order_id}/refund`

## Project Structure

- `src/app/services/external-api`: API startup and HTTP routes.
- `src/core/commerce.rs`: Commerce models, request types, and business flow.
- `src/domain`: Shared API error and middleware code.
- `src/lib`: Database, logger, and server helpers.
- `scaffold/migrations`: Postgres schema and seed products.
- `web`: Vite React frontend.

## Development Commands

```sh
make api          # Run the Rust API
make web          # Run the Vite frontend
make check        # Check backend and build frontend
make db           # Run only Postgres in Docker
make docker-up    # Run Postgres, API, and frontend in Docker
make docker-down  # Stop Docker services
make db-reset     # Remove Docker database volume/data
```

## Notes

- Money is stored as integer cents.
- Checkout is guest-only.
- Refunds are full-order refunds.
- Inventory is reduced at checkout and is not restored on refund.
