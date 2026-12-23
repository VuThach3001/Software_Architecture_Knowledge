/*
 * Purpose : the same four values packed with shifts and as bit-fields. The shift version
 *           defines every byte; the layout of the bit-fields belongs to the compiler.
 * Build   : gcc -std=c11 -Wall -Wextra -Wpedantic pack_status.c -o pack_status
 *           On x86, build again with -mno-ms-bitfields and with -mms-bitfields.
 * Expected: shifts    : 4 bytes: 9D 5A 37 01
 *           bit-fields: 4 bytes: 9D 5A 37 01    with -mno-ms-bitfields (Linux default)
 *           bit-fields: 6 bytes: 0D 00 A9 05 37 01    with -mms-bitfields (MinGW default)
 *           unpacked  : valid 1, gear 6, speed 1449, temp 311
 */
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct { uint8_t valid, gear; uint16_t speed, temp; } Status;

typedef struct {                /* same order and widths as Pack() */
    uint8_t  valid : 1;
    uint8_t  gear  : 3;
    uint16_t speed : 12;
    uint16_t temp  : 9;
} StatusBits;

/* Bit 0: valid, 1-3: gear, 4-15: speed, 16-24: temp; low byte first. */
static void Pack(uint8_t out[4], const Status *s)
{
    uint32_t w = (uint32_t)(s->valid & 0x1u)
               | ((uint32_t)(s->gear & 0x7u) << 1)
               | ((uint32_t)(s->speed & 0xFFFu) << 4)
               | ((uint32_t)(s->temp & 0x1FFu) << 16);
    for (unsigned i = 0u; i < 4u; i++) {
        out[i] = (uint8_t)(w >> (8u * i));
    }
}

static Status Unpack(const uint8_t in[4])
{
    uint32_t w = in[0] | ((uint32_t)in[1] << 8)
               | ((uint32_t)in[2] << 16) | ((uint32_t)in[3] << 24);
    return (Status){ .valid = (uint8_t)(w & 0x1u), .gear = (uint8_t)((w >> 1) & 0x7u),
                     .speed = (uint16_t)((w >> 4) & 0xFFFu), .temp = (uint16_t)((w >> 16) & 0x1FFu) };
}

static void Dump(const char *name, const uint8_t *p, size_t n)
{
    printf("%-10s: %u bytes:", name, (unsigned)n);
    for (size_t i = 0u; i < n; i++) { printf(" %02X", p[i]); }
    printf("\n");
}

int main(void)
{
    const Status s = { .valid = 1u, .gear = 6u, .speed = 1449u, .temp = 311u };
    uint8_t frame[4], raw[sizeof(StatusBits)];
    StatusBits b;

    memset(&b, 0, sizeof b);
    b.valid = s.valid & 0x1u;
    b.gear  = s.gear & 0x7u;
    b.speed = s.speed & 0xFFFu;
    b.temp  = s.temp & 0x1FFu;
    memcpy(raw, &b, sizeof b);

    Pack(frame, &s);
    Dump("shifts", frame, sizeof frame);
    Dump("bit-fields", raw, sizeof raw);
    Status u = Unpack(frame);
    printf("%-10s: valid %u, gear %u, speed %u, temp %u\n", "unpacked",
           (unsigned)u.valid, (unsigned)u.gear, (unsigned)u.speed, (unsigned)u.temp);
    return 0;
}
