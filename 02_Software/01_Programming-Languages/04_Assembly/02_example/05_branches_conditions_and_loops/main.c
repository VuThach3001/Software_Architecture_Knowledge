/*
 * Purpose : calls the functions of flow.s.
 * Build   : arm-none-eabi-gcc @../01_reset_and_startup_assembly/build.opt main.c flow.s -o flow.elf
 * Run     : qemu-system-arm -M mps2-an386 -nographic -semihosting -kernel flow.elf
 * Checked : run in QEMU 11.2, machine mps2-an386 (Cortex-M4), not on a real chip.
 * Expected output:
 *   gcd     = 0x0000000c
 *   clamp   = 0xffffffd8
 *   length  = 0x00000005
 *   gear 2  = 0x00000015
 *   gear 9  = 0x00000000
 */
#include "console.h"

uint32_t gcd(uint32_t a, uint32_t b);
int32_t  clamp(int32_t x, int32_t low, int32_t high);
uint32_t text_length(const char *s);
uint32_t gear_ratio(uint32_t gear);

int main(void)
{
    show("gcd    ", gcd(48u, 36u));
    show("clamp  ", (uint32_t)clamp(-55, -40, 125));       /* -40 = 0xffffffd8 */
    show("length ", text_length("motor"));
    show("gear 2 ", gear_ratio(2u));
    show("gear 9 ", gear_ratio(9u));
    return 0;
}
