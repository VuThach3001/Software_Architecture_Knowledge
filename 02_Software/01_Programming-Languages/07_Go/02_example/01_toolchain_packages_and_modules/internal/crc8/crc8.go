// Package crc8 calculates a CRC-8 with the polynomial 0x07 and the start value 0.
package crc8

const poly = 0x07 // small letter: only this package sees it

// Sum returns the check value of data.
func Sum(data []byte) byte {
	var crc byte
	for _, b := range data {
		crc ^= b
		for i := 0; i < 8; i++ {
			if crc&0x80 != 0 {
				crc = crc<<1 ^ poly
			} else {
				crc <<= 1
			}
		}
	}
	return crc
}
