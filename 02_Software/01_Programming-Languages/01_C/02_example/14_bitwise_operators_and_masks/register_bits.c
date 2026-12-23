/*
 * Purpose : the five basic operations on bits and fields, on a simulated register.
 * Build   : gcc -std=c11 -Wall -Wextra -Wpedantic register_bits.c -o register_bits
 * Expected: start            0x00000A41
 *           set bit 4        0x00000A51
 *           clear bit 0      0x00000A50
 *           toggle bit 7     0x00000AD0
 *           mode field       10
 *           mode := 3        0x000003D0
 *           bits set         5
 */
#include <stdint.h>
#include <stdio.h>

#define BIT(n)     (UINT32_C(1) << (n))
#define ENABLE     BIT(0)
#define IRQ_ON     BIT(4)
#define LED        BIT(7)
#define MODE_POS   8u
#define MODE_MASK  (UINT32_C(0xF) << MODE_POS)

static void Show(const char *what, uint32_t v)
{
    printf("%-16s 0x%08X\n", what, (unsigned)v);
}

static unsigned CountOnes(uint32_t v)
{
    unsigned n = 0u;
    while (v != 0u) {
        v &= v - 1u;             /* removes the lowest set bit */
        n++;
    }
    return n;
}

int main(void)
{
    static volatile uint32_t ctrl = 0x0A41u;    /* stands for a register */

    Show("start", ctrl);
    ctrl |= IRQ_ON;
    Show("set bit 4", ctrl);
    ctrl &= ~ENABLE;
    Show("clear bit 0", ctrl);
    ctrl ^= LED;
    Show("toggle bit 7", ctrl);
    printf("%-16s %u\n", "mode field", (unsigned)((ctrl & MODE_MASK) >> MODE_POS));

    uint32_t tmp = ctrl;                        /* one read ...  */
    tmp &= ~MODE_MASK;
    tmp |= (UINT32_C(3) << MODE_POS) & MODE_MASK;
    ctrl = tmp;                                 /* ... one write */
    Show("mode := 3", ctrl);
    printf("%-16s %u\n", "bits set", CountOnes(ctrl));
    return 0;
}
