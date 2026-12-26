/*
 * Purpose : shows that the reset code in startup.s did its work before main() began.
 * Build   : arm-none-eabi-gcc @../01_reset_and_startup_assembly/build.opt main.c -o startup.elf
 * Look    : arm-none-eabi-objdump -s -j .text --stop-address=0x10 startup.elf   (first vectors)
 *           arm-none-eabi-objdump -d --disassemble=Reset_Handler startup.elf
 * Run     : qemu-system-arm -M mps2-an386 -nographic -semihosting -kernel startup.elf
 * Checked : run in QEMU 11.2, machine mps2-an386 (Cortex-M4), not on a real chip.
 * Expected output:
 *   copied  = 0x12345678
 *   cleared = 0x00000000
 *   stack   = 0x00000001
 */
#include "console.h"

uint32_t copied = 0x12345678u;          /* .data: start value lies in flash */
uint32_t cleared;                       /* .bss : must be zeroed            */
extern uint32_t __stack_top[];          /* from link.ld: an address, no variable */

int main(void)
{
    uint32_t local = 1u;
    uintptr_t here = (uintptr_t)&local;
    uintptr_t top = (uintptr_t)__stack_top;

    show("copied ", copied);
    show("cleared", cleared);
    show("stack  ", here < top && top - here < 256u);   /* the stack grows down from the top */
    return 0;
}
