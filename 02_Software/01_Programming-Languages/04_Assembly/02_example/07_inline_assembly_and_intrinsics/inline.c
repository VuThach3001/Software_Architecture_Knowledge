/*
 * Purpose : the same jobs with extended asm, with intrinsics and in plain C.
 * Build   : arm-none-eabi-gcc @../01_reset_and_startup_assembly/build.opt inline.c -o inline.elf
 * Look    : arm-none-eabi-objdump -d --disassemble=high_c inline.elf      (UMULL without any asm)
 * Run     : qemu-system-arm -M mps2-an386 -nographic -semihosting -kernel inline.elf
 * Checked : run in QEMU 11.2, machine mps2-an386 (Cortex-M4), not on a real chip.
 * Expected output:
 *   high asm = 0x00000001
 *   high C   = 0x00000001
 *   add ten  = 0x00000014
 *   ssat     = 0x00007fff
 *   clz      = 0x0000000f
 *   rev      = 0x78563412
 * Note    : newer compilers offer __clz() and __rev() in arm_acle.h; GCC 10.3 does not, but has built-ins.
 */
#include <arm_acle.h>
#include "console.h"

#define NOINLINE __attribute__((noinline))

/* Upper half of a 32 x 32 bit product. */
NOINLINE uint32_t high_asm(uint32_t a, uint32_t b)
{
    uint32_t low, high;
    __asm__ ("umull %[lo], %[hi], %[a], %[b]"
             : [lo] "=r" (low), [hi] "=r" (high)        /* outputs */
             : [a] "r" (a), [b] "r" (b));               /* inputs  */
    (void)low;
    return high;
}

NOINLINE uint32_t high_c(uint32_t a, uint32_t b)
{
    return (uint32_t)(((uint64_t)a * b) >> 32);
}

/* 10 + a + b. The output is written before the inputs are read, so it needs "&". */
NOINLINE uint32_t add_ten(uint32_t a, uint32_t b)
{
    uint32_t r;
    __asm__ ("mov %[r], #10\n\t"
             "add %[r], %[r], %[a]\n\t"
             "add %[r], %[r], %[b]"
             : [r] "=&r" (r)
             : [a] "r" (a), [b] "r" (b));
    return r;
}

int main(void)
{
    show("high asm", high_asm(0x80000000u, 3u));
    show("high C  ", high_c(0x80000000u, 3u));
    show("add ten ", add_ten(7u, 3u));
    show("ssat    ", (uint32_t)__ssat(40000, 16));      /* largest int16_t */
    show("clz     ", (uint32_t)__builtin_clz(0x00010000u));
    show("rev     ", __builtin_bswap32(0x12345678u));
    return 0;
}
