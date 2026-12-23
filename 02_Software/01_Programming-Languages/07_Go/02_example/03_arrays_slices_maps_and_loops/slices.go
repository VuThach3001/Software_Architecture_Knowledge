// Purpose : slices share an array until append needs a new one.
// Checked : Go 1.27; needs Go 1.22 or later.
// Run     : go run slices.go
// Expected output:
//
//	s: [20 30] len 2 cap 4
//	after append to s, a: [10 20 30 99 50]
//	after append to t, a: [10 20 30 99 50] t: [20 30 77]
//	after double(s), s: [40 60 198] a: [10 40 60 198 50]
//	uart1=115200 uart2=9600
//	uart9 exists: false, entries: 2
package main

import (
	"fmt"
	"sort"
)

func double(v []int) {
	for i := range v {
		v[i] *= 2 // through the index: the caller sees it
	}
}

func main() {
	a := [5]int{10, 20, 30, 40, 50}

	s := a[1:3]
	fmt.Println("s:", s, "len", len(s), "cap", cap(s))
	s = append(s, 99) // capacity is left, so a[3] is overwritten
	fmt.Println("after append to s, a:", a)

	t := a[1:3:3] // capacity 2: append must take a new array
	t = append(t, 77)
	fmt.Println("after append to t, a:", a, "t:", t)

	double(s)
	fmt.Println("after double(s), s:", s, "a:", a)

	baud := map[string]int{"uart2": 9600, "uart1": 115200}
	names := make([]string, 0, len(baud))
	for name := range baud { // the order is not defined
		names = append(names, name)
	}
	sort.Strings(names)
	for i, name := range names {
		if i > 0 {
			fmt.Print(" ")
		}
		fmt.Printf("%s=%d", name, baud[name])
	}
	_, ok := baud["uart9"] // reading does not create an entry
	fmt.Printf("\nuart9 exists: %t, entries: %d\n", ok, len(baud))
}
