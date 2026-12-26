/*
 * Purpose : a small program to practise on: which function and which line belongs to an address?
 * Build   : arm-none-eabi-gcc @../01_reset_and_startup_assembly/build.opt -Wl,-Map=heater.map heater.c -o heater.elf
 * Look    : arm-none-eabi-nm -n -S heater.elf > heater.nm
 *           python find_symbol.py heater.nm 0xE0 0x107
 *           arm-none-eabi-addr2line -f -s -e heater.elf 0xE0 0x105
 *           arm-none-eabi-objdump -d -l --disassemble=heater_check heater.elf
 * Run     : qemu-system-arm -M mps2-an386 -nographic -semihosting -kernel heater.elf
 * Checked : run in QEMU 11.2, machine mps2-an386 (Cortex-M4), not on a real chip.
 * Expected output:
 *   hot   = 0x00000001
 *   steps = 0x00000002
 */
#include "console.h"

typedef struct {
    uint32_t id;
    uint32_t steps;
    int16_t  temp;          /* offset 8, in 0.1 degrees */
    int16_t  limit;         /* offset 10 */
} heater_t;

static heater_t heater = { .id = 7u, .temp = 853, .limit = 800 };

__attribute__((noinline)) uint32_t heater_check(const heater_t *h)
{
    return h->temp > h->limit;          /* two reads: offsets 8 and 10 of *h */
}

__attribute__((noinline)) uint32_t heater_step(heater_t *h)
{
    h->steps++;
    return heater_check(h);
}

int main(void)
{
    (void)heater_step(&heater);
    show("hot  ", heater_step(&heater));
    show("steps", heater.steps);
    return 0;
}
