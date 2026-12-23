/*
 * Purpose : system call through SVC, atomic add and a nested interrupt lock on a Cortex-M4.
 * Build   : arm-none-eabi-gcc @../01_reset_and_startup_assembly/build.opt main.c service.s -o service.elf
 * Run     : qemu-system-arm -M mps2-an386 -nographic -semihosting -kernel service.elf
 * Checked : run in QEMU 11.2, machine mps2-an386 (Cortex-M4), not on a real chip.
 * Expected output:
 *   service = 0x0000002a
 *   number  = 0x00000001
 *   counter = 0x00000007
 *   inner   = 0x00000001
 *   outer   = 0x00000000
 */
#include "console.h"

typedef struct { uint32_t r0, r1, r2, r3, r12, lr, pc, xpsr; } frame_t;    /* order set by the core */

uint32_t ask_service(uint32_t a, uint32_t b);
uint32_t atomic_add(uint32_t *p, uint32_t n);
uint32_t lock_irq(void);
void     unlock_irq(uint32_t old);
void     service(frame_t *frame);

static volatile uint32_t number;

void service(frame_t *frame)            /* runs in Handler mode, called from SVC_Handler */
{
    const uint16_t *next = (const uint16_t *)frame->pc;
    number = next[-1] & 0xFFu;          /* the SVC instruction lies before the return address */
    frame->r0 = frame->r0 * frame->r1;  /* becomes r0 of the caller */
}

int main(void)
{
    uint32_t counter = 5u;
    uint32_t outer, inner;

    show("service", ask_service(6u, 7u));
    show("number ", number);
    show("counter", atomic_add(&counter, 2u));
    outer = lock_irq();                 /* 0: interrupts were allowed */
    inner = lock_irq();                 /* 1: already locked          */
    unlock_irq(inner);                  /* stays locked               */
    unlock_irq(outer);
    show("inner  ", inner);
    show("outer  ", outer);
    return 0;
}
