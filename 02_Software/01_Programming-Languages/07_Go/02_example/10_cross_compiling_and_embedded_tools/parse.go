package main

import (
	"fmt"
	"strconv"
	"strings"
)

// parseUptime takes the first number of a line such as "5321.47 20012.33".
func parseUptime(text string) string {
	fields := strings.Fields(text)
	if len(fields) == 0 {
		return "not available"
	}
	seconds, err := strconv.ParseFloat(fields[0], 64)
	if err != nil {
		return "not available"
	}
	return fmt.Sprintf("%.0f s", seconds)
}
