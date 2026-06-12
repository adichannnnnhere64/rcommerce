CREATE EXTENSION IF NOT EXISTS "pgcrypto";

CREATE TABLE products (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name varchar NOT NULL,
    description text NOT NULL,
    price_cents integer NOT NULL CHECK (price_cents >= 0),
    inventory_count integer NOT NULL CHECK (inventory_count >= 0),
    created_at timestamp NOT NULL DEFAULT now()
);

CREATE TABLE carts (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    status varchar NOT NULL DEFAULT 'open',
    customer_email varchar NULL,
    created_at timestamp NOT NULL DEFAULT now()
);

CREATE TABLE cart_items (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    cart_id uuid NOT NULL REFERENCES carts(id) ON DELETE CASCADE,
    product_id uuid NOT NULL REFERENCES products(id),
    quantity integer NOT NULL CHECK (quantity > 0),
    created_at timestamp NOT NULL DEFAULT now(),
    UNIQUE (cart_id, product_id)
);

CREATE TABLE orders (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    cart_id uuid NOT NULL REFERENCES carts(id),
    customer_email varchar NOT NULL,
    shipping_name varchar NOT NULL,
    shipping_line1 varchar NOT NULL,
    shipping_city varchar NOT NULL,
    shipping_state varchar NOT NULL,
    shipping_postal_code varchar NOT NULL,
    shipping_country varchar NOT NULL,
    status varchar NOT NULL,
    total_cents integer NOT NULL CHECK (total_cents >= 0),
    created_at timestamp NOT NULL DEFAULT now()
);

CREATE TABLE order_items (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id uuid NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    product_id uuid NOT NULL REFERENCES products(id),
    product_name varchar NOT NULL,
    unit_price_cents integer NOT NULL CHECK (unit_price_cents >= 0),
    quantity integer NOT NULL CHECK (quantity > 0),
    line_total_cents integer NOT NULL CHECK (line_total_cents >= 0)
);

CREATE TABLE payments (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id uuid NOT NULL REFERENCES orders(id),
    status varchar NOT NULL,
    amount_cents integer NOT NULL CHECK (amount_cents >= 0),
    created_at timestamp NOT NULL DEFAULT now()
);

CREATE TABLE shipments (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id uuid NOT NULL REFERENCES orders(id),
    status varchar NOT NULL,
    carrier varchar NOT NULL,
    tracking_number varchar NOT NULL,
    created_at timestamp NOT NULL DEFAULT now()
);

CREATE TABLE refunds (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id uuid NOT NULL REFERENCES orders(id),
    payment_id uuid NOT NULL REFERENCES payments(id),
    status varchar NOT NULL,
    amount_cents integer NOT NULL CHECK (amount_cents >= 0),
    reason text NULL,
    created_at timestamp NOT NULL DEFAULT now()
);

INSERT INTO products (name, description, price_cents, inventory_count) VALUES
('Canvas Tote', 'A durable everyday tote bag for starter-kit shoppers.', 2499, 25),
('Desk Lamp', 'A compact lamp with warm light for focused work.', 4599, 12),
('Notebook Pack', 'Three lay-flat notebooks for planning orders and ideas.', 1899, 40),
('Travel Mug', 'A stainless steel mug that keeps drinks hot or cold.', 3299, 18);
