// Purpose : one program for several systems, with a version set by the linker.
// Checked : Go 1.27; needs Go 1.22 or later.
// Run     : go run .
// Target  : GOOS=linux GOARCH=arm64 go build -ldflags="-X main.version=1.2.0"
// Expected output on Windows:
//
//	devinfo dev, windows/amd64, uptime: not available
package main

import (
	"fmt"
	"runtime"
)

var version = "dev" // replaced by -ldflags="-X main.version=..."

func main() {
	fmt.Printf("devinfo %s, %s/%s, uptime: %s\n", version, runtime.GOOS, runtime.GOARCH, uptime())
}
