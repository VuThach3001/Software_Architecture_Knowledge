package limit

import (
	"math/rand/v2"
	"os"
	"path/filepath"
	"slices"
	"testing"
)

func TestClamp(t *testing.T) {
	tests := []struct {
		name            string
		v, lo, hi, want int
	}{
		{"inside", 80, 0, 150, 80},
		{"above", 300, 0, 150, 150},
		{"below", -5, 0, 150, 0},
		{"at limit", 150, 0, 150, 150},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			if got := Clamp(tt.v, tt.lo, tt.hi); got != tt.want {
				t.Errorf("Clamp(%d, %d, %d) = %d, want %d", tt.v, tt.lo, tt.hi, got, tt.want)
			}
		})
	}
}

func TestShuffle(t *testing.T) {
	r := rand.New(rand.NewPCG(1, 2)) // fixed start value: the same run every time
	v := []int{1, 2, 3, 4, 5}
	Shuffle(r, v)
	sorted := slices.Clone(v)
	slices.Sort(sorted)
	if !slices.Equal(sorted, []int{1, 2, 3, 4, 5}) {
		t.Errorf("elements changed: %v", v)
	}
	Shuffle(r, []int{7}) // must not panic
}

func TestSave(t *testing.T) {
	name := filepath.Join(t.TempDir(), "values.txt")
	if err := Save(name, []int{85, 90}); err != nil {
		t.Fatalf("Save: %v", err)
	}
	got, err := os.ReadFile(name)
	if err != nil {
		t.Fatalf("read back: %v", err)
	}
	if want := "85\n90\n"; string(got) != want {
		t.Errorf("file contains %q, want %q", got, want)
	}
}

func BenchmarkClamp(b *testing.B) {
	for i := 0; i < b.N; i++ {
		Clamp(i, 0, 150)
	}
}
