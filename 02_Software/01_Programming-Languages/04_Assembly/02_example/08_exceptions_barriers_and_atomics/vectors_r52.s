@ Purpose : the R-profile counterpart: vector table and IRQ entry of a Cortex-R52 at EL1, in A32.
@           A sketch: the core boots in Hyp mode (EL2), and the switch to EL1 is not shown. Also missing:
@           interrupt controller, nesting, FPU registers.
@ Build   : arm-none-eabi-gcc -mcpu=cortex-r52 -marm -nostdlib -Wl,-Ttext=0,-e,el1_start vectors_r52.s -o vectors_r52.elf
@ Look    : arm-none-eabi-objdump -d vectors_r52.elf
@ Checked : built. IRQ entry and return were run in QEMU 11.2 (Cortex-R52 machine mps3-an536) with a small
@           start file that is not part of this example: it switches to EL1 and raises a virtual IRQ.

        .syntax unified
        .cpu    cortex-r52
        .arm
        .text
        .align  5                       @ 32 bytes: VBAR ignores the low 5 bits

        .global vectors
vectors:                                @ eight instructions, not addresses
        b       hang                    @ 0x00 reset does not come here: it goes to Hyp mode
        b       hang                    @ 0x04 undefined instruction
        b       hang                    @ 0x08 SVC
        b       hang                    @ 0x0C prefetch abort
        b       hang                    @ 0x10 data abort
        nop                             @ 0x14 not used at EL1
        b       irq_entry               @ 0x18 IRQ
        b       hang                    @ 0x1C FIQ

        .global el1_start
el1_start:                              @ one stack per mode, interrupts stay off
        cpsid   if, #0x12               @ IRQ mode
        ldr     sp, =irq_stack_top
        cpsid   if, #0x13               @ Supervisor mode
        ldr     sp, =svc_stack_top
        ldr     r0, =vectors
        mcr     p15, 0, r0, c12, c0, 0  @ VBAR = address of the table
        isb
        cpsie   i
hang:   b       hang

irq_entry:
        sub     lr, lr, #4              @ return address of an IRQ
        srsdb   sp!, #0x13              @ LR_irq and SPSR_irq onto the Supervisor stack
        cps     #0x13                   @ change to Supervisor mode
        push    {r0-r3, r12, lr}        @ what the M profile saves in hardware
        and     r1, sp, #4              @ bring SP to a multiple of 8 for the call
        sub     sp, sp, r1
        push    {r1, r2}                @ remember the correction, keep the alignment
        bl      irq_work
        pop     {r1, r2}
        add     sp, sp, r1
        pop     {r0-r3, r12, lr}
        rfeia   sp!                     @ restore PC and CPSR together

irq_work:                               @ place of the C handler
        bx      lr

        .bss
        .align  3
        .space  256
irq_stack_top:
        .space  256
svc_stack_top:
