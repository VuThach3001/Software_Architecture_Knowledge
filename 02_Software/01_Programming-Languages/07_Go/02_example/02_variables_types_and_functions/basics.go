// Purpose : zero values, wrapping, bytes and runes, an enumeration, defer.
// Checked : Go 1.27; needs Go 1.22 or later.
// Run     : go run basics.go
// Expected output:
//
//	zero values: 0 "" false
//	uint8 200 + 100 = 44
//	"21°C": 5 bytes, 4 runes
//	state Running
//	deferred: 3 2 1
package main

import (
	"fmt"
	"unicode/utf8"
)

type State int

const (
	Off State = iota
	Starting
	Running
)

func (s State) String() string {
	switch s {
	case Off:
		return "Off"
	case Starting:
		return "Starting"
	case Running:
		return "Running"
	}
	return fmt.Sprintf("State(%d)", int(s)) // int(s): otherwise String would call itself
}

func deferred() {
	fmt.Print("deferred:")
	defer fmt.Println()
	for i := 1; i <= 3; i++ {
		defer fmt.Print(" ", i) // i is evaluated here, the call comes later
	}
}

func main() {
	var n int
	var s string
	var ok bool
	fmt.Printf("zero values: %d %q %t\n", n, s, ok)

	var a, b uint8 = 200, 100
	fmt.Println("uint8 200 + 100 =", a+b)

	text := "21°C"
	fmt.Printf("%q: %d bytes, %d runes\n", text, len(text), utf8.RuneCountInString(text))

	fmt.Println("state", Running)
	deferred()
}
