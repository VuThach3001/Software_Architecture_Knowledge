// Purpose : what a function can change through a value, a pointer and a slice.
// Checked : Go 1.27; needs Go 1.22 or later.
// Run     : go run values.go
// Expected output:
//
//	start        : {85 [a b]}
//	by value     : {85 [X b]}
//	by pointer   : {0 [X b]}
//	append inside: {0 [X b]}
//	two configs  : 85 and 90
package main

import "fmt"

type Config struct {
	Limit int
	Names []string
}

func byValue(c Config) {
	c.Limit = 99     // only in the copy
	c.Names[0] = "X" // same array behind both headers
}

func byPointer(c *Config) { c.Limit = 0 }

func appendInside(names []string) int {
	names = append(names, "new") // only this header gets longer
	return len(names)
}

// NewConfig returns the address of a local variable; this is safe in Go.
func NewConfig(limit int) *Config {
	c := Config{Limit: limit}
	return &c
}

func main() {
	c := Config{Limit: 85, Names: []string{"a", "b"}}
	fmt.Println("start        :", c)

	byValue(c)
	fmt.Println("by value     :", c)

	byPointer(&c)
	fmt.Println("by pointer   :", c)

	appendInside(c.Names)
	fmt.Println("append inside:", c)

	a, b := NewConfig(85), NewConfig(90)
	fmt.Println("two configs  :", a.Limit, "and", b.Limit)
}
