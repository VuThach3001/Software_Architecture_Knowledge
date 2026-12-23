// Purpose : collect from goroutines, a mutex, a time limit, a clean stop.
// Checked : Go 1.27; needs Go 1.22 or later.
// Run     : go run collect.go        (with -race: also checks for data races)
// Expected output:
//
//	3 readings, sum 66
//	counter with mutex: 10000
//	no answer: context deadline exceeded
//	worker stopped: context canceled
package main

import (
	"context"
	"fmt"
	"sync"
	"time"
)

type Reading struct{ ID, Value int }

func collect() (n, sum int) {
	readings := make(chan Reading)
	var wg sync.WaitGroup
	for id := 1; id <= 3; id++ {
		wg.Add(1)
		go func() { // since Go 1.22 each round has its own id
			defer wg.Done()
			readings <- Reading{ID: id, Value: 20 + id}
		}()
	}
	go func() {
		wg.Wait()
		close(readings) // all senders have finished
	}()
	for r := range readings {
		n++
		sum += r.Value
	}
	return n, sum
}

type Counter struct {
	mu sync.Mutex
	n  int
}

func (c *Counter) Add() {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.n++
}

func count() int {
	var c Counter
	var wg sync.WaitGroup
	for i := 0; i < 100; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for j := 0; j < 100; j++ {
				c.Add()
			}
		}()
	}
	wg.Wait() // after this, nobody else uses c
	return c.n
}

func ask(ctx context.Context, answers <-chan Reading) (Reading, error) {
	select {
	case r := <-answers:
		return r, nil
	case <-ctx.Done():
		return Reading{}, ctx.Err()
	}
}

func worker(ctx context.Context, done chan<- struct{}) {
	defer close(done)
	ticker := time.NewTicker(5 * time.Millisecond)
	defer ticker.Stop()
	for {
		select {
		case <-ticker.C: // periodic work would stand here
		case <-ctx.Done():
			fmt.Println("worker stopped:", ctx.Err())
			return
		}
	}
}

func main() {
	n, sum := collect()
	fmt.Printf("%d readings, sum %d\n", n, sum)
	fmt.Println("counter with mutex:", count())

	limited, cancelLimit := context.WithTimeout(context.Background(), 50*time.Millisecond)
	defer cancelLimit()
	if _, err := ask(limited, make(chan Reading)); err != nil {
		fmt.Println("no answer:", err)
	}

	ctx, cancel := context.WithCancel(context.Background())
	done := make(chan struct{})
	go worker(ctx, done)
	time.Sleep(20 * time.Millisecond)
	cancel()
	<-done // wait until the worker has really ended
}
