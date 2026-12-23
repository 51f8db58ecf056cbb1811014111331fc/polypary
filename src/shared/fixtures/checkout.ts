import { db, mailer } from "./services";

type Item = { sku: string; price: number; qty: number };
type Coupon = "XMAS" | "FRIENDS";

enum Status {
  Draft = "draft",
  Priced = "priced",
  Paid = "paid",
}

interface Entity {
  id: string;
}

interface Order extends Entity {
  items: Item[];
  coupon?: Coupon;
  status: Status;
  total: number;
}

interface Receipt {
  paymentId: string;
  order: Order;
}

const TAX = 0.2;
const COUPONS = loadCoupons();

function round(n: number) {
  return Math.round(n * 100) / 100;
}

const lineTotal = (item: Item) => round(item.price * item.qty);

async function charge(order: Order, attempt = 1): Promise<string> {
  try {
    return await db.payments.create(order.id, order.total);
  } catch (err) {
    if (attempt < 3) return charge(order, attempt + 1);
    throw err;
  }
}

function applyCoupon(total: number, code?: Coupon) {
  if (!code) return total;
  const percentOff = COUPONS.get(code) ?? 0;
  return total * (1 - percentOff / 100);
}

function loadCoupons() {
  return new Map<Coupon, number>([["XMAS", 15], ["FRIENDS", 30]]);
}

class Stock {
  private reserved = new Map<string, number>();

  constructor(private orderId: string) {}

  async reserve(items: Item[]) {
    for (const item of items) {
      const left = await db.stock.count(item.sku);
      if (left < item.qty) {
        this.release();
        throw new Error(`${item.sku} is sold out`);
      }
      this.reserved.set(item.sku, item.qty);
    }
  }

  release() {
    this.reserved.clear();
  }
}

function priceOrder(order: Order): Order {
  let subtotal = 0;
  for (const item of order.items) subtotal += lineTotal(item);
  const total = applyCoupon(subtotal, order.coupon);
  return { ...order, status: Status.Priced, total: round(total * (1 + TAX)) };
}

export async function checkout(input: unknown) {
  const order = priceOrder(parseOrder(input));

  const stock = new Stock(order.id);
  await stock.reserve(order.items);

  const paymentId = await charge(order);
  const receipt: Receipt = { paymentId, order: { ...order, status: Status.Paid } };
  await sendReceipt(receipt);
  return receipt;
}

async function sendReceipt({ order, paymentId }: Receipt) {
  const lines = order.items.map(formatLine);
  await mailer.send(paymentId, lines.join("\n"));
}

function parseOrder(input: unknown): Order {
  const order = input as Order;
  if (!order?.items?.length) throw new Error("Empty order");
  return order;
}

function formatLine(item: Item) {
  return `${item.qty} x ${item.sku}  ${lineTotal(item)}`;
}
