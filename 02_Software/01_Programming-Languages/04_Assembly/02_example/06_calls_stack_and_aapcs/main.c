/*
 * Purpose : C calls assembly, assembly calls C.
 * Build   : arm-none-eabi-gcc @../01_reset_and_startup_assembly/build.opt main.c calls.s -o calls.elf
 * Run     : qemu-system-arm -M mps2-an386 -nographic -semihosting -kernel calls.elf
 * Checked : run in QEMU 11.2, machine mps2-an386 (Cortex-M4), not on a real chip.
 * Expected output:
 *   sum6     = 0x00000015
 *   high     = 0x00000002
 *   low      = 0x00000bb7
 *   squares  = 0x0000001e
 *   aligned  = 0x00000001
 */
#include "console.h"

uint32_t sum6(uint32_t a, uint32_t b, uint32_t c, uint32_t d, uint32_t e, uint32_t f);
uint64_t add_scaled(uint32_t factor, uint64_t offset);
uint32_t sum_with(uint32_t (*f)(uint32_t), const uint32_t *p, uint32_t n);

static uint32_t aligned = 1u;

static uint32_t square(uint32_t x)
{
    uintptr_t sp;
    __asm__ volatile ("mov %0, sp" : "=r" (sp));
    aligned &= (sp % 8u == 0u);
    return x * x;
}

int main(void)
{
    static const uint32_t numbers[] = { 1u, 2u, 3u, 4u };
    uint64_t big = add_scaled(3u, 0x1FFFFFFFFu);        /* 3000 + 0x1ffffffff carries */

    show("sum6    ", sum6(1u, 2u, 3u, 4u, 5u, 6u));
    show("high    ", (uint32_t)(big >> 32));
    show("low     ", (uint32_t)big);
    show("squares ", sum_with(square, numbers, 4u));
    show("aligned ", aligned);
    return 0;
}
