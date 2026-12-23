import type { Item, Order } from "./orders.ts";
import type { Payment } from "./payments.ts";

export function printReceipt(order: Order, payment: Payment) {
  const lines = order.items.map(formatItem);
  console.log(header(order.customer));
  console.log(lines.join("\n"));
  console.log(footer(payment));
}

function footer(payment: Payment) {
  return `  total ${money(payment.amount)} (${payment.id})`;
}

function formatItem(item: Item) {
  return `  ${item.qty} x ${item.drink}`;
}

function header(customer: string) {
  return `Receipt for ${customer}`;
}

function money(amount: number) {
  return `$${amount.toFixed(2)}`;
}
