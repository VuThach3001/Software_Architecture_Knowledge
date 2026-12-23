/*
 * Purpose: read the bit pattern of a float in the two legal ways (memcpy and
 *          a union), split it into its fields, and use a tagged union safely.
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic -O2 float_bits.c -o float_bits
 * Expected output (little-endian CPU, IEEE 754 float):
 *   memcpy: 0xC0D00000
 *   union:  0xC0D00000
 *   sign 1, exponent 129 - 127 = 2, fraction 0x500000
 *   lowest address holds 0x00: little-endian
 *   sizeof(Value) = 8
 *   int -42
 *   float 12.50
 */
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

_Static_assert(sizeof(float) == sizeof(uint32_t), "float must have 32 bits");

typedef union {
    float    f;
    uint32_t u;
    uint8_t  byte[4];
} FloatBits;

typedef enum { VALUE_INT, VALUE_FLOAT } ValueKind;

typedef struct {
    ValueKind kind;          /* says which member is valid */
    union {
        int32_t i;
        float   f;
    };                       /* anonymous union: C11 */
} Value;

static uint32_t bits_of(float f)
{
    uint32_t u;
    memcpy(&u, &f, sizeof u);   /* no call is left at -O2 */
    return u;
}

static void value_print(const Value *v)
{
    switch (v->kind) {
    case VALUE_INT:   printf("int %" PRId32 "\n", v->i); break;
    case VALUE_FLOAT: printf("float %.2f\n", (double)v->f); break;
    default:          printf("unknown kind\n"); break;
    }
}

int main(void)
{
    const float x = -6.5f;
    FloatBits fb = { .f = x };
    uint32_t u = bits_of(x);

    printf("memcpy: 0x%08" PRIX32 "\n", u);
    printf("union:  0x%08" PRIX32 "\n", fb.u);
    printf("sign %u, exponent %u - 127 = %d, fraction 0x%06" PRIX32 "\n",
           (unsigned)(u >> 31), (unsigned)((u >> 23) & 0xFFu),
           (int)((u >> 23) & 0xFFu) - 127, u & UINT32_C(0x7FFFFF));
    printf("lowest address holds 0x%02X: %s-endian\n",
           (unsigned)fb.byte[0], (fb.byte[0] == 0u) ? "little" : "big");

    Value a = { .kind = VALUE_INT, .i = -42 };
    Value b = { .kind = VALUE_FLOAT, .f = 12.5f };
    printf("sizeof(Value) = %u\n", (unsigned)sizeof(Value));
    value_print(&a);
    value_print(&b);
    return 0;
}
