import React, { useEffect, useMemo, useState } from 'react';
import { createRoot } from 'react-dom/client';
import './styles.css';

type Product = {
  id: string;
  name: string;
  description: string;
  price_cents: number;
  inventory_count: number;
};

type CartItem = {
  id: string;
  cart_id: string;
  product_id: string;
  product_name: string;
  unit_price_cents: number;
  quantity: number;
  line_total_cents: number;
};

type CartResponse = {
  cart: {
    id: string;
    status: string;
    customer_email: string | null;
    created_at: string;
  };
  items: CartItem[];
  total_cents: number;
};

type OrderItem = {
  id: string;
  product_name: string;
  unit_price_cents: number;
  quantity: number;
  line_total_cents: number;
};

type OrderResponse = {
  order: {
    id: string;
    status: string;
    customer_email: string;
    shipping_name: string;
    shipping_line1: string;
    shipping_city: string;
    shipping_state: string;
    shipping_postal_code: string;
    shipping_country: string;
    total_cents: number;
    created_at: string;
  };
  items: OrderItem[];
  payment: null | {
    id: string;
    status: string;
    amount_cents: number;
  };
  shipment: null | {
    id: string;
    status: string;
    carrier: string;
    tracking_number: string;
  };
  refund: null | {
    id: string;
    status: string;
    amount_cents: number;
    reason: string | null;
  };
};

type CheckoutForm = {
  customer_email: string;
  shipping_name: string;
  shipping_line1: string;
  shipping_city: string;
  shipping_state: string;
  shipping_postal_code: string;
  shipping_country: string;
};

const emptyCheckoutForm: CheckoutForm = {
  customer_email: 'customer@example.com',
  shipping_name: 'Demo Customer',
  shipping_line1: '123 Market Street',
  shipping_city: 'San Francisco',
  shipping_state: 'CA',
  shipping_postal_code: '94105',
  shipping_country: 'US',
};

function App() {
  const [products, setProducts] = useState<Product[]>([]);
  const [cart, setCart] = useState<CartResponse | null>(null);
  const [order, setOrder] = useState<OrderResponse | null>(null);
  const [checkout, setCheckout] = useState<CheckoutForm>(emptyCheckoutForm);
  const [message, setMessage] = useState('Loading products...');
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    void loadProducts();
    void loadSavedCart();
  }, []);

  const canCheckout = useMemo(() => {
    return cart !== null && cart.cart.status === 'open' && cart.items.length > 0;
  }, [cart]);

  async function loadProducts() {
    try {
      setProducts(await api<Product[]>('/v1/products'));
      setMessage('');
    } catch (error) {
      setMessage(readError(error));
    }
  }

  async function loadSavedCart() {
    const cartId = localStorage.getItem('commerce_cart_id');
    if (!cartId) {
      return;
    }

    try {
      setCart(await api<CartResponse>(`/v1/carts/${cartId}`));
    } catch {
      localStorage.removeItem('commerce_cart_id');
    }
  }

  async function ensureCart() {
    if (cart?.cart.status === 'open') {
      return cart;
    }

    const nextCart = await api<CartResponse>('/v1/carts', { method: 'POST' });
    localStorage.setItem('commerce_cart_id', nextCart.cart.id);
    setCart(nextCart);
    return nextCart;
  }

  async function addToCart(product: Product) {
    await run(async () => {
      const activeCart = await ensureCart();
      const nextCart = await api<CartResponse>(`/v1/carts/${activeCart.cart.id}/items`, {
        method: 'POST',
        body: JSON.stringify({ product_id: product.id, quantity: 1 }),
      });
      setCart(nextCart);
      setMessage(`${product.name} added to cart`);
    });
  }

  async function updateQuantity(item: CartItem, quantity: number) {
    if (!cart || quantity < 1) {
      return;
    }

    await run(async () => {
      const nextCart = await api<CartResponse>(`/v1/carts/${cart.cart.id}/items/${item.id}`, {
        method: 'PATCH',
        body: JSON.stringify({ quantity }),
      });
      setCart(nextCart);
      setMessage('Cart updated');
    });
  }

  async function removeItem(item: CartItem) {
    if (!cart) {
      return;
    }

    await run(async () => {
      const nextCart = await api<CartResponse>(`/v1/carts/${cart.cart.id}/items/${item.id}`, {
        method: 'DELETE',
      });
      setCart(nextCart);
      setMessage('Item removed');
    });
  }

  async function checkoutCart() {
    if (!cart) {
      return;
    }

    await run(async () => {
      const nextOrder = await api<OrderResponse>(`/v1/carts/${cart.cart.id}/checkout`, {
        method: 'POST',
        body: JSON.stringify(checkout),
      });
      setOrder(nextOrder);
      setCart(null);
      localStorage.removeItem('commerce_cart_id');
      await loadProducts();
      setMessage('Order created');
    });
  }

  async function payOrder() {
    if (!order) {
      return;
    }

    await run(async () => {
      setOrder(await api<OrderResponse>(`/v1/orders/${order.order.id}/pay`, { method: 'POST' }));
      setMessage('Payment succeeded');
    });
  }

  async function shipOrder() {
    if (!order) {
      return;
    }

    await run(async () => {
      setOrder(
        await api<OrderResponse>(`/v1/orders/${order.order.id}/ship`, {
          method: 'POST',
          body: JSON.stringify({}),
        }),
      );
      setMessage('Shipment created');
    });
  }

  async function refundOrder() {
    if (!order) {
      return;
    }

    await run(async () => {
      setOrder(
        await api<OrderResponse>(`/v1/orders/${order.order.id}/refund`, {
          method: 'POST',
          body: JSON.stringify({ reason: 'Demo refund' }),
        }),
      );
      setMessage('Refund succeeded');
    });
  }

  async function run(action: () => Promise<void>) {
    setBusy(true);
    try {
      await action();
    } catch (error) {
      setMessage(readError(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className="app-shell">
      <section className="workspace">
        <header className="topbar">
          <div>
            <p className="eyebrow">Commerce Starter Kit</p>
            <h1>Shop flow</h1>
          </div>
          <div className="summary-strip">
            <span>{products.length} products</span>
            <span>{cart?.items.length ?? 0} cart items</span>
            <span>{order ? order.order.status : 'no order'}</span>
          </div>
        </header>

        {message && <p className="notice">{message}</p>}

        <div className="layout-grid">
          <section className="panel product-panel">
            <div className="panel-heading">
              <h2>Products</h2>
              <button type="button" onClick={loadProducts} disabled={busy}>
                Refresh
              </button>
            </div>
            <div className="product-grid">
              {products.map((product) => (
                <article className="product-card" key={product.id}>
                  <div>
                    <h3>{product.name}</h3>
                    <p>{product.description}</p>
                  </div>
                  <div className="product-footer">
                    <div>
                      <strong>{money(product.price_cents)}</strong>
                      <span>{product.inventory_count} in stock</span>
                    </div>
                    <button
                      type="button"
                      onClick={() => void addToCart(product)}
                      disabled={busy || product.inventory_count < 1}
                    >
                      Add
                    </button>
                  </div>
                </article>
              ))}
            </div>
          </section>

          <aside className="panel side-panel">
            <div className="panel-heading">
              <h2>Cart</h2>
              <span>{cart ? cart.cart.status : 'not started'}</span>
            </div>

            {!cart || cart.items.length === 0 ? (
              <p className="empty">Add a product to start a cart.</p>
            ) : (
              <div className="stack">
                {cart.items.map((item) => (
                  <div className="line-item" key={item.id}>
                    <div>
                      <strong>{item.product_name}</strong>
                      <span>{money(item.unit_price_cents)} each</span>
                    </div>
                    <div className="quantity-row">
                      <button
                        type="button"
                        onClick={() => void updateQuantity(item, item.quantity - 1)}
                        disabled={busy || item.quantity === 1}
                      >
                        -
                      </button>
                      <span>{item.quantity}</span>
                      <button
                        type="button"
                        onClick={() => void updateQuantity(item, item.quantity + 1)}
                        disabled={busy}
                      >
                        +
                      </button>
                      <button type="button" onClick={() => void removeItem(item)} disabled={busy}>
                        Remove
                      </button>
                    </div>
                    <span className="line-total">{money(item.line_total_cents)}</span>
                  </div>
                ))}
                <div className="total-row">
                  <span>Total</span>
                  <strong>{money(cart.total_cents)}</strong>
                </div>
              </div>
            )}

            <form
              className="checkout-form"
              onSubmit={(event) => {
                event.preventDefault();
                void checkoutCart();
              }}
            >
              <h2>Checkout</h2>
              <input
                value={checkout.customer_email}
                onChange={(event) =>
                  setCheckout({ ...checkout, customer_email: event.target.value })
                }
                placeholder="Email"
                type="email"
              />
              <input
                value={checkout.shipping_name}
                onChange={(event) =>
                  setCheckout({ ...checkout, shipping_name: event.target.value })
                }
                placeholder="Name"
              />
              <input
                value={checkout.shipping_line1}
                onChange={(event) =>
                  setCheckout({ ...checkout, shipping_line1: event.target.value })
                }
                placeholder="Address"
              />
              <div className="input-grid">
                <input
                  value={checkout.shipping_city}
                  onChange={(event) =>
                    setCheckout({ ...checkout, shipping_city: event.target.value })
                  }
                  placeholder="City"
                />
                <input
                  value={checkout.shipping_state}
                  onChange={(event) =>
                    setCheckout({ ...checkout, shipping_state: event.target.value })
                  }
                  placeholder="State"
                />
              </div>
              <div className="input-grid">
                <input
                  value={checkout.shipping_postal_code}
                  onChange={(event) =>
                    setCheckout({ ...checkout, shipping_postal_code: event.target.value })
                  }
                  placeholder="Postal code"
                />
                <input
                  value={checkout.shipping_country}
                  onChange={(event) =>
                    setCheckout({ ...checkout, shipping_country: event.target.value })
                  }
                  placeholder="Country"
                />
              </div>
              <button type="submit" disabled={!canCheckout || busy}>
                Purchase
              </button>
            </form>
          </aside>
        </div>

        <section className="panel order-panel">
          <div className="panel-heading">
            <h2>Order</h2>
            <span>{order ? order.order.id : 'none'}</span>
          </div>

          {!order ? (
            <p className="empty">Checkout creates an order here.</p>
          ) : (
            <div className="order-grid">
              <div className="stack">
                <div className="status-row">
                  <span>Status</span>
                  <strong>{order.order.status}</strong>
                </div>
                <div className="status-row">
                  <span>Customer</span>
                  <strong>{order.order.customer_email}</strong>
                </div>
                <div className="status-row">
                  <span>Total</span>
                  <strong>{money(order.order.total_cents)}</strong>
                </div>
                <div className="flow-actions">
                  <button type="button" onClick={() => void payOrder()} disabled={busy}>
                    Pay
                  </button>
                  <button type="button" onClick={() => void shipOrder()} disabled={busy}>
                    Ship
                  </button>
                  <button type="button" onClick={() => void refundOrder()} disabled={busy}>
                    Refund
                  </button>
                </div>
              </div>

              <div className="stack">
                <h3>Items</h3>
                {order.items.map((item) => (
                  <div className="status-row" key={item.id}>
                    <span>
                      {item.product_name} x {item.quantity}
                    </span>
                    <strong>{money(item.line_total_cents)}</strong>
                  </div>
                ))}
              </div>

              <div className="stack">
                <h3>Records</h3>
                <div className="status-row">
                  <span>Payment</span>
                  <strong>{order.payment?.status ?? 'none'}</strong>
                </div>
                <div className="status-row">
                  <span>Shipment</span>
                  <strong>{order.shipment?.tracking_number ?? 'none'}</strong>
                </div>
                <div className="status-row">
                  <span>Refund</span>
                  <strong>{order.refund?.status ?? 'none'}</strong>
                </div>
              </div>
            </div>
          )}
        </section>
      </section>
    </main>
  );
}

async function api<T>(path: string, options: RequestInit = {}): Promise<T> {
  const response = await fetch(path, {
    headers: {
      'Content-Type': 'application/json',
      ...options.headers,
    },
    ...options,
  });

  if (!response.ok) {
    const body = (await response.json().catch(() => null)) as { error?: string } | null;
    throw new Error(body?.error ?? `Request failed with ${response.status}`);
  }

  return (await response.json()) as T;
}

function money(cents: number) {
  return new Intl.NumberFormat('en-US', {
    style: 'currency',
    currency: 'USD',
  }).format(cents / 100);
}

function readError(error: unknown) {
  return error instanceof Error ? error.message : 'Something went wrong';
}

createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
