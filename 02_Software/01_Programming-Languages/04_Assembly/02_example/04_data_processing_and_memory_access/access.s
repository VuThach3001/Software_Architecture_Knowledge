@ Purpose : loads, stores, addressing modes, constants and bit fields.
@ Build   : see main.c

        .syntax unified
        .cpu    cortex-m4
        .thumb
        .text

@ uint32_t sum_u16(const uint16_t *p, uint32_t n)
        .global sum_u16
        .type   sum_u16, %function
sum_u16:
        movs    r2, #0
        cbz     r1, 2f
1:      ldrh    r3, [r0], #2            @ post-indexed: read, then p++
        adds    r2, r2, r3
        subs    r1, r1, #1
        bne     1b
2:      mov     r0, r2
        bx      lr
        .size   sum_u16, . - sum_u16

@ int32_t pick(const int16_t *table, uint32_t index)
        .global pick
        .type   pick, %function
pick:
        ldrsh   r0, [r0, r1, lsl #1]    @ scaled index; SH: sign-extended halfword
        bx      lr
        .size   pick, . - pick

@ void set_mode(uint32_t *reg, uint32_t mode): bits 5..4 = mode, all others stay
        .global set_mode
        .type   set_mode, %function
set_mode:
        ldr     r2, [r0]
        bfi     r2, r1, #4, #2          @ insert 2 bits at position 4
        str     r2, [r0]
        bx      lr
        .size   set_mode, . - set_mode

@ uint32_t mask_id(uint32_t x): three ways to get a constant
        .global mask_id
        .type   mask_id, %function
mask_id:
        and     r0, r0, #0x00FF00FF     @ fits the pattern 00XY00XY: inside the instruction
        movw    r1, #0x5678             @ 16 low bits
        movt    r1, #0x1234             @ 16 high bits
        eors    r0, r0, r1
        ldr     r1, =0x89ABCDEF         @ the assembler puts it into the literal pool
        eors    r0, r0, r1
        bx      lr
        .size   mask_id, . - mask_id
        .ltorg                          @ literal pool: here, behind the return
