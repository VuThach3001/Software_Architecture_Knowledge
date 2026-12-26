// Purpose : embedding, JSON tags, a frame with a defined byte order, padding.
// Checked : Go 1.27; needs Go 1.22 or later.
// Run     : go run frame.go
// Expected output (sizes: on a 32-bit or 64-bit target):
//
//	{Device:{Name:ntc1 Port:0} Unit:°C offset:3}
//	label: ntc1@0
//	json : {"name":"ntc1","unit":"°C"}
//	frame: 03 01 08 00 00 03 E8
//	sizes: 12 and 8 bytes
package main

import (
	"encoding/binary"
	"encoding/json"
	"fmt"
	"log"
	"unsafe"
)

type Device struct {
	Name string `json:"name"`
	Port int    `json:"port,omitempty"`
}

func (d Device) Label() string { return fmt.Sprintf("%s@%d", d.Name, d.Port) }

type Sensor struct {
	Device        // embedded: Name, Port and Label can be used directly
	Unit   string `json:"unit"`
	offset int    // private: not in the JSON text
}

type Header struct {
	ID     uint16
	Length uint8
	Time   uint32
}

// Append writes the fields one by one, highest byte first.
func (h Header) Append(buf []byte) []byte {
	buf = binary.BigEndian.AppendUint16(buf, h.ID)
	buf = append(buf, h.Length)
	return binary.BigEndian.AppendUint32(buf, h.Time)
}

type mixed struct {
	a uint8
	b uint32
	c uint8
}

type ordered struct {
	b uint32
	a uint8
	c uint8
}

func main() {
	s := Sensor{Device: Device{Name: "ntc1"}, Unit: "°C", offset: 3}
	fmt.Printf("%+v\n", s)
	fmt.Println("label:", s.Label())

	text, err := json.Marshal(s)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Printf("json : %s\n", text)

	h := Header{ID: 0x0301, Length: 8, Time: 1000}
	fmt.Printf("frame: % X\n", h.Append(nil))

	fmt.Printf("sizes: %d and %d bytes\n", unsafe.Sizeof(mixed{}), unsafe.Sizeof(ordered{}))
}
