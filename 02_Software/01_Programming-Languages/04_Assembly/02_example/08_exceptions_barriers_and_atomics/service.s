@ Purpose : an SVC handler that reads the frame stacked by the core, an atomic add, an interrupt lock.
@ Build   : see main.c

        .syntax unified
        .cpu    cortex-m4
        .thumb
        .text

@ Wrapper: finds the stack in use and calls the C part with a pointer to the frame.
        .global SVC_Handler
        .type   SVC_Handler, %function
SVC_Handler:
        tst     lr, #4                  @ EXC_RETURN bit 2: 0 = main stack, 1 = process stack
        ite     eq
        mrseq   r0, msp
        mrsne   r0, psp                 @ r0: address of the stacked r0
        b       service                 @ LR still holds EXC_RETURN: its return ends the exception
        .size   SVC_Handler, . - SVC_Handler

@ uint32_t ask_service(uint32_t a, uint32_t b)
        .global ask_service
        .type   ask_service, %function
ask_service:
        svc     #1                      @ r0 and r1 are stacked, the handler changes the stacked r0
        bx      lr
        .size   ask_service, . - ask_service

@ uint32_t atomic_add(uint32_t *p, uint32_t n), returns the new value
        .global atomic_add
        .type   atomic_add, %function
atomic_add:
        ldrex   r2, [r0]                @ read and mark the address
        add     r2, r2, r1
        strex   r3, r2, [r0]            @ r3 = 0: stored, 1: somebody was faster
        cmp     r3, #0
        bne     atomic_add
        dmb                             @ later accesses stay behind the update
        mov     r0, r2
        bx      lr
        .size   atomic_add, . - atomic_add

@ uint32_t lock_irq(void), returns the old state       void unlock_irq(uint32_t old)
        .global lock_irq
        .type   lock_irq, %function
lock_irq:
        mrs     r0, primask
        cpsid   i
        bx      lr
        .size   lock_irq, . - lock_irq

        .global unlock_irq
        .type   unlock_irq, %function
unlock_irq:
        msr     primask, r0
        bx      lr
        .size   unlock_irq, . - unlock_irq
