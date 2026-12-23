package main

import (
	"fmt"
	"sync"

	"coffee/pantry"
)

type Ticket struct {
	Dish  string
	Spicy bool
}

func main() {
	defer closeKitchen()
	tickets := loadTickets()

	var wait sync.WaitGroup
	for _, ticket := range tickets {
		wait.Add(1)
		go cook(ticket, &wait)
	}
	wait.Wait()
	each(tickets, serve)
}

func closeKitchen() {
	fmt.Println("kitchen closed")
}

func serve(ticket Ticket) {
	fmt.Println("served", ticket.Dish)
}

func each(tickets []Ticket, do func(Ticket)) {
	for _, ticket := range tickets {
		do(ticket)
	}
}

func cook(ticket Ticket, wait *sync.WaitGroup) {
	defer wait.Done()
	pantry.Take(ticket.Dish)
	chop(ticket)
	if ticket.Spicy {
		addChili(ticket)
	}
}

func chop(ticket Ticket) {
	fmt.Println("chopped for", ticket.Dish)
}

func addChili(ticket Ticket) {
	fmt.Println("added chili to", ticket.Dish)
}

func loadTickets() []Ticket {
	return []Ticket{{"soup", false}, {"curry", true}}
}
