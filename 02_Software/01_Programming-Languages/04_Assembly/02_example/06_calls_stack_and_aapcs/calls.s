@ Purpose : functions that follow the AAPCS: arguments on the stack, 64-bit values, calls to C.
@ Build   : see main.c

        .syntax unified
        .cpu    cortex-m4
        .thumb
        .text

@ uint32_t sum6(uint32_t a, uint32_t b, uint32_t c, uint32_t d, uint32_t e, uint32_t f)
@ A leaf function: it calls nobody and needs no stack frame.
        .global sum6
        .type   sum6, %function
sum6:
        add     r0, r0, r1
        add     r0, r0, r2
        add     r0, r0, r3
        ldr     r1, [sp]                @ e: the caller put it on top of the stack
        ldr     r2, [sp, #4]            @ f
        add     r0, r0, r1
        add     r0, r0, r2
        bx      lr
        .size   sum6, . - sum6

@ uint64_t add_scaled(uint32_t factor, uint64_t offset): offset is in r2:r3, r1 stays unused
        .global add_scaled
        .type   add_scaled, %function
add_scaled:
        movw    r1, #1000
        umull   r0, r1, r0, r1          @ r1:r0 = factor * 1000
        adds    r0, r0, r2              @ low words, sets the carry
        adc     r1, r1, r3              @ high words plus carry
        bx      lr                      @ 64-bit result in r0 (low) and r1 (high)
        .size   add_scaled, . - add_scaled

@ uint32_t sum_with(uint32_t (*f)(uint32_t), const uint32_t *p, uint32_t n)
@ Calls f for every element. What must survive a call lives in r4 to r7.
        .global sum_with
        .type   sum_with, %function
sum_with:
        push    {r4-r7, lr}             @ 5 registers = 20 bytes
        sub     sp, sp, #4              @ 24 bytes: SP is a multiple of 8 at each call
        mov     r4, r0
        mov     r5, r1
        mov     r6, r2
        movs    r7, #0
        cbz     r6, 2f
1:      ldr     r0, [r5], #4
        blx     r4                      @ destroys r0-r3, r12, LR and the flags
        adds    r7, r7, r0
        subs    r6, r6, #1
        bne     1b
2:      mov     r0, r7
        add     sp, sp, #4
        pop     {r4-r7, pc}             @ the saved LR goes straight into PC
        .size   sum_with, . - sum_with
