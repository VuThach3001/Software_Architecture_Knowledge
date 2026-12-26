---
id: assembly-n-01-reset-and-startup-assembly
title: Reset and startup assembly
kind: concept
packages: [NeoBswLib, NeoOs]
sources:
  ref:
    - { title: "ARMv7-M Architecture Reference Manual (Arm DDI 0403D)", section: "B1.5.3 The vector table; B1.5.5 Reset behavior; B3.2.5 VTOR", url: "https://developer.arm.com/documentation/ddi0403/latest" }
    - { title: "Arm Cortex-R52 Processor Technical Reference Manual (r1p2)", section: "3.3.89 RVBAR; 6.1 Initialization; 6.3 Entering EL1", url: "https://developer.arm.com/documentation/100026/latest" }
    - { title: "ARM Cortex-R Series (Armv7-R) Programmer's Guide (DEN0042)", section: "4.1 Registers; 12.2.2 The Vector table; 16.1 Booting a bare-metal system", url: "https://documentation-service.arm.com/static/684be32a3f793d5d7b223563" }
    - { title: "Using as (GNU Binutils)", section: "5.3 Symbol Names (local labels); 7 Assembler Directives; 9.4.4 ARM Machine Directives", url: "https://sourceware.org/binutils/docs/as/" }
    - { title: "Semihosting for AArch32 and AArch64 (Arm ABI)", section: "The semihosting interface; SYS_WRITE0; SYS_EXIT", url: "https://github.com/ARM-software/abi-aa/blob/main/semihosting/semihosting.rst" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_Main", symbols: [NEO_MAIN_STACK_INIT, neo_Main_SwitchToEL1] }
status: reviewed
---

# Cornell Notes

## Topic: Reset and startup assembly

### Cue Column
- What has the core done by itself before the first instruction of the reset handler runs?
- What is in word 0 and word 1 of a Cortex-M vector table?
- Why is bit 0 of every handler address 1?
- How do the copy loop and the zero loop work, instruction by instruction?
- What do `.section`, `.global`, `.type`, `.weak` and `.word` do?
- How does a vector table of the R profile differ from one of the M profile?
- Which registers must software set on a Cortex-R52 before the first C function?

### Notes Section

#### 1. Essence

![Animated figure: the core loads SP and PC from the vector table, then two loops fill .data and .bss](assets/01_reset_and_startup_assembly-from-reset-to-main.svg)
*Steps 1 and 2 are done by the core, steps 3 to 5 by your reset handler. The addresses are from the example below.*

C needs three things before `main`: a stack, start values in RAM, and zeroed variables. Start-up code delivers them. Which memory areas exist
and why is told in [Linker and linker scripts](../../../05_Build-System/01_Compilers-GCC/01_learning/03_linker_and_linker_scripts.md); this note reads the instructions.

**Vector table of the M profile.** It is a list of addresses, not of instructions:

| Word | Content |
|---|---|
| 0 | Start value of the main stack pointer |
| 1 | Address of the reset handler |
| 2, 3, … | Address of the handler for exception 2 (NMI), 3 (HardFault), … |

At reset the core reads word 0 into SP and word 1 into PC. It sets LR to `0xFFFFFFFF`, so a return from the reset handler ends in a fault. R0 to R12 are unknown.
After reset, `VTOR` points to a place the chip defines, often address 0. Software can move the table by writing `VTOR`; the table must be aligned to at least 128 bytes.

**Bit 0.** Every handler address in the table has bit 0 set. The bit is no part of the address: it goes into the T bit and means "Thumb code". The M profile knows nothing
else, so an entry with bit 0 clear causes a fault on the first instruction. The assembler sets the bit for you if the label is marked as a function:

```asm
        .section .vectors, "a"
        .word   __stack_top             @ from the linker script
        .word   Reset_Handler

        .text
        .global Reset_Handler
        .type   Reset_Handler, %function
Reset_Handler:
```

| Directive | Meaning |
|---|---|
| `.section name, "a"` | What follows goes into this section; `a` = takes memory in the image |
| `.word x` | Store a 32-bit value |
| `.global` | The linker may see the name |
| `.type name, %function` | The name is code; with Thumb code its address gets bit 0 |
| `.weak` | Default that a normal definition in another file replaces |

**The copy loop:**

```asm
        ldr     r0, =__data_load        @ source in flash
        ldr     r1, =__data_start       @ target in RAM
        ldr     r2, =__data_end
        b       2f                      @ test first: the area may be empty
1:      ldr     r3, [r0], #4            @ r3 = *r0, then r0 += 4
        str     r3, [r1], #4
2:      cmp     r1, r2
        blo     1b                      @ lower, unsigned
```

`1:` and `2:` are local labels: `1b` is the nearest `1` backwards, `2f` the nearest `2` forwards. The loop uses only registers, because global variables
are not valid yet. The zero loop is the same without the load.

**The R profile is different.** Do not carry a Cortex-M start file over to a Cortex-R:

| | Cortex-M (Armv7-M) | Cortex-R52 (Armv8-R AArch32) |
|---|---|---|
| Vector table | Addresses, first the stack pointer | Eight places for *instructions*, normally branches |
| Stack pointer at reset | Loaded by the core | Unknown; one SP per mode, all set by software |
| First instruction | At the address in word 1 | At the address in `RVBAR`, set by input pins of the core |
| State | Thumb | A32 or T32, chosen by an input pin |
| Privilege at start | Thread mode, privileged | Hyp mode (EL2); software changes to EL1 |

On the Cortex-R52 the manual asks to initialise R0 to R14 for all modes before use, because their reset values are unknown.

> [!WARNING]
> On a Cortex-R the first `push` or call before SP is set writes to a random address. So the first lines cannot be ordinary C. On a Cortex-M they can: the core has loaded SP.

#### 2. In the Reference Package
The code runs on Cortex-R52 cores, so the right column of the table applies. The build assembles a generated file with the reset vectors
([Assemble, compile, archive](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/05_assemble_compile_archive.md)).
The rest of the early code is C with a macro for the stacks: `NEO_MAIN_STACK_INIT(n)` sets one stack per processor mode, and `neo_Main_SwitchToEL1` lowers the privilege level
([Jump table and per-core entry](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/03_jump_table_and_per_core_entry.md)).
There is no single copy loop: generated tables say what to copy and clear after which reset
([RAM initialisation](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/04_ram_initialisation.md)).

#### 3. Worked Example
[startup.s](../02_example/01_reset_and_startup_assembly/startup.s), [link.ld](../02_example/01_reset_and_startup_assembly/link.ld) and
[main.c](../02_example/01_reset_and_startup_assembly/main.c) make a complete image. Its first 16 bytes:

```text
0000 00000120 41000000 6f000000 6f000000
```

1. *Byte order.* The words are little-endian: `00 00 01 20` is `0x20010000`, `41 00 00 00` is `0x00000041`.
2. *Stack.* RAM starts at `0x20000000` and has 64 KiB, so `0x20010000` is its end. The stack grows down from there.
3. *Entry.* `0x41` is address `0x40` with bit 0 set. `objdump` indeed shows `Reset_Handler` at `0x40`.
4. *NMI and HardFault* both contain `0x6F`: the endless loop at `0x6E`. `HardFault_Handler` is weak, so your own handler would change this word.
5. *Copy loop.* The image has 4 bytes of `.data`. `r1` starts at `0x20000000`, `r2` is `0x20000004`: one round.

The output goes through *semihosting*: `bkpt 0xAB` stops the core, and the debugger or emulator prints the text whose address is in `r1`. Without a debugger this instruction ends in a fault,
so it must not stay in a product.

#### 4. Elsewhere

| Way | Remark |
|---|---|
| Start file in C (Cortex-M) | Possible, because SP is valid; the table is a `const` array in its own section |
| Start code of the C library | Copies and clears once, then calls `main` |
| Cortex-R, own code | Assembly until the stacks are set, then C |
| C++ | One more step: call the constructors in `.init_array` |

**Related**
- [02 Reading disassembly and map](02_reading_disassembly_and_map.md) · [06 Calls, stack and AAPCS](06_calls_stack_and_aapcs.md) · [08 Exceptions, barriers and atomics](08_exceptions_barriers_and_atomics.md)
- [Reset vector to boot control](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/01_reset_vector_to_boot_control.md)

### Summary Section
(I write this part myself, from memory, after practising.)
