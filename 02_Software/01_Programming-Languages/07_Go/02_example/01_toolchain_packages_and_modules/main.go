// Purpose : a program that uses an internal package of its own module.
// Checked : Go 1.27; needs Go 1.22 or later.
// Run     : go run . 123456789        (in this folder)
// Expected output:
//
//	F4
package main

import (
	"fmt"
	"os"

	"example.com/crctool/internal/crc8"
)

func main() {
	if len(os.Args) != 2 {
		fmt.Fprintln(os.Stderr, "usage: crctool TEXT")
		os.Exit(2)
	}
	fmt.Printf("%02X\n", crc8.Sum([]byte(os.Args[1])))
}
