package main

import "os"

// The file name ends in _linux.go, so it is compiled for Linux only.
func uptime() string {
	text, err := os.ReadFile("/proc/uptime")
	if err != nil {
		return "not available"
	}
	return parseUptime(string(text))
}
