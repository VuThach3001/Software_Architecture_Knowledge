@ Purpose : one source text for both instruction sets of a Cortex-R52.
@ Build   : arm-none-eabi-as -mcpu=cortex-r52 -mthumb abs_diff.s -o diff_t32.o     (T32)
@           arm-none-eabi-as -mcpu=cortex-r52         abs_diff.s -o diff_a32.o     (A32, the default)
@ Checked : both versions run in QEMU 11.2, machine mps3-an536 (Cortex-R52): (3, 10) and (10, 3) give 7.
@ Look    : arm-none-eabi-objdump -d diff_t32.o ; arm-none-eabi-objdump -d diff_a32.o
@           T32: 8 bytes, IT is an instruction. A32: 12 bytes, the condition is in the instruction itself.

        .syntax unified
        .text
        .global abs_diff
        .type   abs_diff, %function
abs_diff:                               @ uint32_t abs_diff(uint32_t a, uint32_t b)
        subs    r0, r0, r1              @ a - b; C = 0 means: a was smaller
        it      lo                      @ T32 needs it, A32 only checks it
        rsblo   r0, r0, #0              @ then 0 - result
        bx      lr
        .size   abs_diff, . - abs_diff
