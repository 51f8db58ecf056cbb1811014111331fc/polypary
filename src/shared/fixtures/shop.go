package shop

import (
	"errors"
	"fmt"
	"strings"
)

const taxRate = 0.2

var coupons = loadCoupons()

type Item struct {
	Sku   string
	Price float64
	Qty   int
}

type Order struct {
	ID     string
	Items  []Item
	Coupon string
	Total  float64
}

type Store interface {
	Count(sku string) int
}

func lineTotal(item Item) float64 {
	return item.Price * float64(item.Qty)
}

type Stock struct {
	store    Store
	reserved map[string]int
}

func (s *Stock) Release() {
	s.reserved = map[string]int{}
}

func (s *Stock) Reserve(items []Item) error {
	for _, item := range items {
		if s.store.Count(item.Sku) < item.Qty {
			s.Release()
			return errors.New(item.Sku + " is sold out")
		}
		s.reserved[item.Sku] = item.Qty
	}
	return nil
}

func loadCoupons() map[string]float64 {
	return map[string]float64{"XMAS": 15}
}

func Checkout(store Store, order Order) (string, error) {
	order = priceOrder(validate(order))
	stock := &Stock{store: store, reserved: map[string]int{}}
	defer stock.Release()
	if err := stock.Reserve(order.Items); err != nil {
		return "", err
	}
	return receipt(order, formatLine), nil
}

func priceOrder(order Order) Order {
	for _, item := range order.Items {
		order.Total += lineTotal(item)
	}
	order.Total *= (1 - coupons[order.Coupon]/100) * (1 + taxRate)
	return order
}

func receipt(order Order, format func(Item) string) string {
	lines := []string{}
	for _, item := range order.Items {
		lines = append(lines, format(item))
	}
	return strings.Join(lines, "\n")
}

func formatLine(item Item) string {
	return fmt.Sprintf("%d x %s %.2f", item.Qty, item.Sku, lineTotal(item))
}

func validate(order Order) Order {
	if len(order.Items) == 0 {
		panic("empty order")
	}
	return order
}
