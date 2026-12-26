@ Purpose : add and subtract two numbers and return the four condition flags.
@ Build   : see main.c

        .syntax unified
        .cpu    cortex-m4
        .thumb
        .text

@ uint32_t flags_add(uint32_t a, uint32_t b): bit 3..0 of the result = N Z C V
        .global flags_add
        .type   flags_add, %function
flags_add:
        adds    r0, r0, r1              @ S: the result also updates N, Z, C and V
        mrs     r0, apsr                @ copy the status register
        lsrs    r0, r0, #28             @ N Z C V are the bits 31 to 28
        bx      lr
        .size   flags_add, . - flags_add

@ uint32_t flags_sub(uint32_t a, uint32_t b)
        .global flags_sub
        .type   flags_sub, %function
flags_sub:
        cmp     r0, r1                  @ a SUBS that throws the difference away
        mrs     r0, apsr
        lsrs    r0, r0, #28
        bx      lr
        .size   flags_sub, . - flags_sub
