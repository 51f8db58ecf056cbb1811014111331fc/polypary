package pantry

import "fmt"

func Take(dish string) {
	for _, item := range shopping(dish) {
		fmt.Println("took", item)
	}
}

func shopping(dish string) []string {
	if dish == "curry" {
		return []string{"rice", "chili"}
	}
	return []string{"carrots"}
}
