// Purpose : write and read a small file; wrap errors and ask for their cause.
// Checked : Go 1.27; needs Go 1.22 or later.
// Run     : go run limits.go
// Expected output:
//
//	sum of 85, 90, 95: 270
//	bad line: load limits: parse "9O": invalid syntax
//	missing file: use defaults
package main

import (
	"bufio"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"log"
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

func sum(r io.Reader) (int, error) { // any reader: file, network, strings.NewReader
	total := 0
	sc := bufio.NewScanner(r)
	for sc.Scan() {
		line := strings.TrimSpace(sc.Text())
		v, err := strconv.Atoi(line)
		if err != nil {
			var ne *strconv.NumError
			if errors.As(err, &ne) {
				err = ne.Err // the reason without the name of the function
			}
			return 0, fmt.Errorf("parse %q: %w", line, err)
		}
		total += v
	}
	return total, sc.Err()
}

func loadLimits(name string) (int, error) {
	f, err := os.Open(name)
	if err != nil {
		return 0, fmt.Errorf("load limits: %w", err)
	}
	defer f.Close()
	total, err := sum(f)
	if err != nil {
		return 0, fmt.Errorf("load limits: %w", err)
	}
	return total, nil
}

func run() error {
	dir, err := os.MkdirTemp("", "limits")
	if err != nil {
		return err
	}
	defer os.RemoveAll(dir)

	good := filepath.Join(dir, "good.txt")
	if err := os.WriteFile(good, []byte("85\n90\n95\n"), 0o644); err != nil {
		return err
	}
	total, err := loadLimits(good)
	if err != nil {
		return err
	}
	fmt.Println("sum of 85, 90, 95:", total)

	bad := filepath.Join(dir, "bad.txt")
	if err := os.WriteFile(bad, []byte("85\n9O\n"), 0o644); err != nil {
		return err
	}
	if _, err := loadLimits(bad); err != nil {
		fmt.Println("bad line:", err)
	}

	if _, err := loadLimits(filepath.Join(dir, "none.txt")); errors.Is(err, fs.ErrNotExist) {
		fmt.Println("missing file: use defaults")
	}
	return nil
}

func main() {
	if err := run(); err != nil { // log.Fatal only here: it skips deferred calls
		log.Fatal(err)
	}
}
