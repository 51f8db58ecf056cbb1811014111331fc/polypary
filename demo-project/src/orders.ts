export type Drink = "espresso" | "latte" | "mocha";

export interface Item {
  drink: Drink;
  qty: number;
}

export interface Order {
  customer: string;
  items: Item[];
}

const PRICES: Record<Drink, number> = { espresso: 2, latte: 3.5, mocha: 4 };

export function total(order: Order) {
  const sum = order.items.map(priceOf).reduce(add, 0);
  if (isBigOrder(order)) return discount(sum);
  return sum;
}

export function parseOrder(ticket: string): Order {
  const [customer, list] = ticket.split(": ");
  const items: Item[] = [];
  for (const text of list.split(", ")) {
    const item = parseItem(text);
    if (item) items.push(item);
  }
  return { customer, items };
}

function parseItem(text: string): Item | undefined {
  const [qty, drink] = text.split(" ");
  if (!isDrink(drink)) return undefined;
  return { drink, qty: Number(qty) };
}

function isDrink(name: string | undefined): name is Drink {
  return name !== undefined && name in PRICES;
}

function isBigOrder(order: Order) {
  return order.items.length > 1;
}

function discount(sum: number) {
  return sum * 0.9;
}

function priceOf(item: Item) {
  return PRICES[item.drink] * item.qty;
}

function add(a: number, b: number) {
  return a + b;
}
