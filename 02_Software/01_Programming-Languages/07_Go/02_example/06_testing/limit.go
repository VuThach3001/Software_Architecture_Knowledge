// Package limit holds three small functions that are easy to test.
//
// Checked : Go 1.27; needs Go 1.22 or later.
// Run the tests in this folder with: go test -v
package limit

import (
	"fmt"
	"math/rand/v2"
	"os"
)

// Clamp returns v, but never less than lo or more than hi.
func Clamp(v, lo, hi int) int {
	if v < lo {
		return lo
	}
	if v > hi {
		return hi
	}
	return v
}

// Shuffle changes the order of v. The caller chooses the random source.
func Shuffle(r *rand.Rand, v []int) {
	r.Shuffle(len(v), func(i, j int) { v[i], v[j] = v[j], v[i] })
}

// Save writes one value per line.
func Save(name string, v []int) error {
	var text []byte
	for _, x := range v {
		text = fmt.Appendf(text, "%d\n", x)
	}
	return os.WriteFile(name, text, 0o644)
}
