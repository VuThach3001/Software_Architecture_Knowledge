@ Purpose : vector table and reset code of a Cortex-M4 image, written in GNU assembler syntax.
@           The other examples of this topic use this file too.
@ Build   : see main.c

        .syntax unified
        .cpu    cortex-m4
        .thumb

@ ---- vector table: addresses, not instructions ------------------------------------------
        .section .vectors, "a"
        .align  7                       @ 2^7 = 128 bytes, the smallest alignment allowed
        .global vectors
vectors:
        .word   __stack_top             @  0  start value of the main stack pointer
        .word   Reset_Handler           @  1  bit 0 is set because the label is a Thumb function
        .word   Default_Handler         @  2  NMI
        .word   HardFault_Handler       @  3
        .word   Default_Handler         @  4  MemManage
        .word   Default_Handler         @  5  BusFault
        .word   Default_Handler         @  6  UsageFault
        .word   0, 0, 0, 0              @  7 to 10, reserved
        .word   SVC_Handler             @ 11
        .word   Default_Handler         @ 12  DebugMonitor
        .word   0                       @ 13  reserved
        .word   Default_Handler         @ 14  PendSV
        .word   Default_Handler         @ 15  SysTick

@ ---- reset: SP is already loaded by the core --------------------------------------------
        .text
        .global Reset_Handler
        .type   Reset_Handler, %function
Reset_Handler:
        ldr     r0, =__data_load        @ source: start values in flash
        ldr     r1, =__data_start       @ target: RAM
        ldr     r2, =__data_end
        b       2f
1:      ldr     r3, [r0], #4            @ read a word, then r0 += 4
        str     r3, [r1], #4
2:      cmp     r1, r2
        blo     1b                      @ addresses are unsigned: LO, not LT

        ldr     r1, =__bss_start
        ldr     r2, =__bss_end
        movs    r3, #0
        b       4f
3:      str     r3, [r1], #4
4:      cmp     r1, r2
        blo     3b

        bl      main
        bl      stop                    @ main returned: end the run
5:      b       5b                      @ without a debugger: wait here
        .size   Reset_Handler, . - Reset_Handler

@ ---- one endless loop for every exception that nobody handles ---------------------------
        .type   Default_Handler, %function
Default_Handler:
        b       .
        .size   Default_Handler, . - Default_Handler

        .weak   HardFault_Handler       @ a strong definition elsewhere replaces these
        .thumb_set HardFault_Handler, Default_Handler
        .weak   SVC_Handler
        .thumb_set SVC_Handler, Default_Handler

@ ---- semihosting: the debugger or emulator does the output ------------------------------
        .global put_text
        .type   put_text, %function
put_text:                               @ void put_text(const char *text)
        mov     r1, r0                  @ r1: address of the text
        movs    r0, #0x04               @ r0: operation SYS_WRITE0
        bkpt    0xAB
        bx      lr
        .size   put_text, . - put_text

        .global stop
        .type   stop, %function
stop:                                   @ void stop(void)
        ldr     r1, =0x20026            @ reason: application exit
        movs    r0, #0x18               @ operation SYS_EXIT
        bkpt    0xAB
        bx      lr
        .size   stop, . - stop
