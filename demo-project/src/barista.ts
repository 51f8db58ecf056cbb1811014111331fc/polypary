import type { Drink, Item } from "./orders.ts";

export async function brew(items: Item[]) {
  const machine = new Machine();
  machine.warmUp();
  for (const item of items) {
    for (let cup = 0; cup < item.qty; cup++) machine.make(item.drink);
  }
  machine.clean();
}

class Machine {
  private cups = 0;

  make(drink: Drink) {
    this.grind();
    if (drink !== "espresso") this.steamMilk();
    this.pour(drink);
  }

  clean() {
    console.log(`  cleaned after ${this.cups} cups`);
  }

  warmUp() {
    this.cups = 0;
  }

  private pour(drink: Drink) {
    this.cups++;
    console.log(`  poured ${drink}`);
  }

  private steamMilk() {
    console.log("  steamed milk");
  }

  private grind() {
    console.log("  ground beans");
  }
}
