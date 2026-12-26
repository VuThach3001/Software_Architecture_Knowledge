//go:build !linux

package main

func uptime() string { return "not available" }
