use std::collections::HashMap;

const TAX: f64 = 0.2;

#[derive(Clone)]
pub struct Item {
    pub sku: String,
    pub price: f64,
    pub qty: u32,
}

pub enum Status {
    Draft,
    Paid { total: f64 },
}

pub trait Store {
    fn count(&self, sku: &str) -> u32;
}

pub struct Stock<'a> {
    store: &'a dyn Store,
    reserved: HashMap<String, u32>,
}

fn line_total(item: &Item) -> f64 {
    item.price * item.qty as f64
}

impl<'a> Stock<'a> {
    fn release(&mut self) {
        self.reserved.clear();
    }

    pub fn new(store: &'a dyn Store) -> Self {
        Stock { store, reserved: HashMap::new() }
    }

    pub fn reserve(&mut self, items: &[Item]) -> Result<(), String> {
        for item in items {
            if self.store.count(&item.sku) < item.qty {
                self.release();
                return Err(format!("{} is sold out", item.sku));
            }
            self.reserved.insert(item.sku.clone(), item.qty);
        }
        Ok(())
    }
}

pub fn checkout(store: &dyn Store, items: Vec<Item>) -> Result<Status, String> {
    let total = with_tax(subtotal(&items));
    let mut stock = Stock::new(store);
    stock.reserve(&items)?;
    let lines: Vec<String> = items.iter().map(format_line).collect();
    println!("{}\n{}", lines.join("\n"), money(total));
    Ok(match total > 0.0 {
        true => Status::Paid { total },
        false => draft(),
    })
}

fn draft() -> Status {
    Status::Draft
}

fn subtotal(items: &[Item]) -> f64 {
    let mut sum = 0.0;
    for item in items {
        sum += line_total(item);
    }
    sum
}

fn with_tax(amount: f64) -> f64 {
    amount * (1.0 + TAX)
}

fn money(amount: f64) -> String {
    format!("{amount:.2}")
}

fn format_line(item: &Item) -> String {
    format!("{} x {} {}", item.qty, item.sku, money(line_total(item)))
}
