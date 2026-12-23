@ Purpose : comparisons, IT blocks, loops and a jump table.
@ Build   : see main.c

        .syntax unified
        .cpu    cortex-m4
        .thumb
        .text

@ uint32_t gcd(uint32_t a, uint32_t b), both not 0: subtract the smaller from the larger
        .global gcd
        .type   gcd, %function
gcd:
        cmp     r0, r1
        beq     2f
1:      ite     hi                      @ one "then", one "else"; HI: unsigned a > b
        subhi   r0, r0, r1
        subls   r1, r1, r0
        cmp     r0, r1
        bne     1b
2:      bx      lr
        .size   gcd, . - gcd

@ int32_t clamp(int32_t x, int32_t low, int32_t high)
        .global clamp
        .type   clamp, %function
clamp:
        cmp     r0, r1
        it      lt                      @ LT: signed x < low
        movlt   r0, r1
        cmp     r0, r2
        it      gt
        movgt   r0, r2
        bx      lr
        .size   clamp, . - clamp

@ uint32_t text_length(const char *s)
        .global text_length
        .type   text_length, %function
text_length:
        mov     r1, r0
1:      ldrb    r2, [r1], #1
        cmp     r2, #0
        bne     1b
        subs    r0, r1, r0              @ r1 is one behind the zero byte
        subs    r0, r0, #1
        bx      lr
        .size   text_length, . - text_length

@ uint32_t gear_ratio(uint32_t gear): switch with cases 0 to 3, default 0
        .global gear_ratio
        .type   gear_ratio, %function
gear_ratio:
        cmp     r0, #3
        bhi     9f                      @ unsigned: catches negative numbers too
        tbb     [pc, r0]                @ jump forward by 2 * table[r0]
0:      .byte   (1f - 0b) / 2, (2f - 0b) / 2, (3f - 0b) / 2, (4f - 0b) / 2
1:      movs    r0, #0                  @ neutral
        bx      lr
2:      movs    r0, #36
        bx      lr
3:      movs    r0, #21
        bx      lr
4:      movs    r0, #14
        bx      lr
9:      movs    r0, #0
        bx      lr
        .size   gear_ratio, . - gear_ratio
