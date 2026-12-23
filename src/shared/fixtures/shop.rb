require "json"

TAX = 0.2

Item = Struct.new(:sku, :price, :qty)

def round_money(amount)
  (amount * 100).round / 100.0
end

class Stock
  LIMIT = 100

  attr_reader :reserved

  def initialize(store)
    @store = store
    @reserved = {}
  end

  def reserve(items)
    items.each do |item|
      if @store.fetch(item.sku, 0) < item.qty
        release
        raise "#{item.sku} is sold out"
      end
      hold(item)
    end
  end

  def release
    @reserved.clear
  end

  private

  def hold(item)
    @reserved[item.sku] = [item.qty, LIMIT].min
  end
end

class Checkout
  def self.run(store, items)
    new(store).call(items)
  end

  def initialize(store)
    @stock = Stock.new(store)
  end

  def call(items)
    items = validate(items)
    @stock.reserve(items)
    puts receipt(items)
    round_money(subtotal(items) * (1 + TAX))
  end

  private

  def subtotal(items)
    items.sum { |item| line_total(item) }
  end

  def line_total(item)
    item.price * item.qty
  end

  def receipt(items)
    items.map(&method(:format_line)).join("\n")
  end

  def format_line(item)
    "#{item.qty} x #{item.sku} #{line_total(item)}"
  end

  def validate(items)
    raise "empty order" if items.empty?
    items
  end
end

if __FILE__ == $PROGRAM_NAME
  puts Checkout.run({ "tea" => 5 }, [Item.new("tea", 4.5, 2)])
end
