/*
 * Purpose : calls the functions of access.s and compares with the same work in C.
 * Build   : arm-none-eabi-gcc @../01_reset_and_startup_assembly/build.opt main.c access.s -o access.elf
 * Run     : qemu-system-arm -M mps2-an386 -nographic -semihosting -kernel access.elf
 * Checked : run in QEMU 11.2, machine mps2-an386 (Cortex-M4), not on a real chip.
 * Expected output:
 *   sum     = 0x0001116f
 *   pick    = 0xfffffffe
 *   mode    = 0xffffffef
 *   mask    = 0x9bab9bef
 *   same    = 0x00000001
 */
#include "console.h"

uint32_t sum_u16(const uint16_t *p, uint32_t n);
int32_t  pick(const int16_t *table, uint32_t index);
void     set_mode(uint32_t *reg, uint32_t mode);
uint32_t mask_id(uint32_t x);

static const uint16_t samples[] = { 0x0FFF, 0x0171, 0xFFFF };
static const int16_t  offsets[] = { 100, -2, 300 };

int main(void)
{
    uint32_t reg = 0xFFFFFFFFu;
    uint32_t id = mask_id(0x12345678u);

    show("sum    ", sum_u16(samples, 3u));
    show("pick   ", (uint32_t)pick(offsets, 1u));
    set_mode(&reg, 2u);
    show("mode   ", reg);
    show("mask   ", id);
    show("same   ", id == (((0x12345678u & 0x00FF00FFu) ^ 0x12345678u) ^ 0x89ABCDEFu));
    return 0;
}
