import { brew } from "./barista.ts";
import { type Order, parseOrder } from "./orders.ts";
import { pay } from "./payments.ts";
import { printReceipt } from "./receipt.ts";

const TICKETS = ["Ana: 2 latte, 1 espresso", "Ben: 1 mocha", "Cleo: nothing"];

await openShop();

function closeShop(served: number) {
  console.log(`Closed after ${served} orders`);
}

async function serve(ticket: string) {
  const order = parseOrder(ticket);
  if (order.items.length === 0) {
    turnAway(order);
    return false;
  }

  const payment = await pay(order);
  await brew(order.items);
  printReceipt(order, payment);
  return true;
}

function turnAway(order: Order) {
  console.log(`${order.customer} did not order anything`);
}

async function openShop() {
  let served = 0;
  for (const ticket of TICKETS) {
    if (await serve(ticket)) served++;
  }
  closeShop(served);
}
