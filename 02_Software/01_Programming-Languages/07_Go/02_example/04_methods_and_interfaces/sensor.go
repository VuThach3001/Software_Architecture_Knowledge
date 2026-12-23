// Purpose : one function for every sensor; a function type as a small fake.
// Checked : Go 1.27; needs Go 1.22 or later.
// Run     : go run sensor.go
// Expected output:
//
//	average of adc: 21.5°C
//	average of broken: read 1: no signal
//	max of [3 9 4] is 9
package main

import (
	"errors"
	"fmt"
)

type Sensor interface {
	Read() (int, error)
}

type Celsius float64

func (c Celsius) String() string { return fmt.Sprintf("%.1f°C", float64(c)) }

// Adc repeats a fixed list of raw values.
type Adc struct {
	raw  []int
	next int
}

func (a *Adc) Read() (int, error) { // pointer receiver: next must change
	v := a.raw[a.next%len(a.raw)]
	a.next++
	return v, nil
}

// ReadFunc turns a function into a Sensor.
type ReadFunc func() (int, error)

func (f ReadFunc) Read() (int, error) { return f() }

const stepsPerDegree = 40

func average(s Sensor, n int) (Celsius, error) {
	sum := 0
	for i := 1; i <= n; i++ {
		v, err := s.Read()
		if err != nil {
			return 0, fmt.Errorf("read %d: %w", i, err)
		}
		sum += v
	}
	return Celsius(float64(sum) / float64(n) / stepsPerDegree), nil
}

type Samples []int

func (s Samples) Max() int {
	m := s[0]
	for _, v := range s {
		if v > m {
			m = v
		}
	}
	return m
}

func report(name string, s Sensor) {
	t, err := average(s, 4)
	if err != nil {
		fmt.Printf("average of %s: %v\n", name, err)
		return
	}
	fmt.Printf("average of %s: %v\n", name, t)
}

func main() {
	report("adc", &Adc{raw: []int{860, 861, 859, 860}}) // Adc without & would not fit
	report("broken", ReadFunc(func() (int, error) { return 0, errors.New("no signal") }))

	data := Samples{3, 9, 4}
	fmt.Println("max of", data, "is", data.Max())
}
