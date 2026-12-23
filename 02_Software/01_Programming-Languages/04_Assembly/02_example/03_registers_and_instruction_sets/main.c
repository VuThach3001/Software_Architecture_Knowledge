/*
 * Purpose : shows the flags N Z C V after additions and subtractions.
 * Build   : arm-none-eabi-gcc @../01_reset_and_startup_assembly/build.opt main.c flags.s -o flags.elf
 * Run     : qemu-system-arm -M mps2-an386 -nographic -semihosting -kernel flags.elf
 * Checked : run in QEMU 11.2, machine mps2-an386 (Cortex-M4), not on a real chip.
 * Expected output (N = 8, Z = 4, C = 2, V = 1):
 *   0xffffffff + 1 = 0x00000006
 *   0x7fffffff + 1 = 0x00000009
 *   5 - 5          = 0x00000006
 *   3 - 5          = 0x00000008
 *   0x80000000 - 1 = 0x00000003
 */
#include "console.h"

uint32_t flags_add(uint32_t a, uint32_t b);
uint32_t flags_sub(uint32_t a, uint32_t b);

int main(void)
{
    show("0xffffffff + 1", flags_add(0xFFFFFFFFu, 1u));     /* zero, with carry            */
    show("0x7fffffff + 1", flags_add(0x7FFFFFFFu, 1u));     /* negative: signed overflow   */
    show("5 - 5         ", flags_sub(5u, 5u));              /* C = 1: no borrow            */
    show("3 - 5         ", flags_sub(3u, 5u));              /* C = 0: borrow, 3 is smaller */
    show("0x80000000 - 1", flags_sub(0x80000000u, 1u));     /* signed overflow, no borrow  */
    return 0;
}
