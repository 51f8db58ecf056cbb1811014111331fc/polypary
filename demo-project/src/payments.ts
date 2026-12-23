import { type Order, total } from "./orders.ts";

export interface Payment {
  id: string;
  amount: number;
}

const MAX_TRIES = 3;

export async function pay(order: Order): Promise<Payment> {
  const amount = round(total(order));
  const id = await charge(amount);
  return { id, amount };
}

async function charge(amount: number, attempt = 1): Promise<string> {
  try {
    return await callBank(amount, attempt);
  } catch (error) {
    if (attempt >= MAX_TRIES) throw error;
    await wait(attempt * 10);
    return charge(amount, attempt + 1);
  }
}

async function callBank(amount: number, attempt: number) {
  if (attempt === 1) throw new Error("bank is busy");
  return `pay-${amount * 100}`;
}

function wait(ms: number) {
  return new Promise((done) => setTimeout(done, ms));
}

function round(amount: number) {
  return Math.round(amount * 100) / 100;
}
