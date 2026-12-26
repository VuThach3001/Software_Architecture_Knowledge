---
id: assembly-n-02-reading-disassembly-and-map
title: Reading disassembly and map
kind: recipe
packages: [NeoBswLib]
sources:
  ref:
    - { title: "GNU Binary Utilities", section: "nm; objdump; addr2line", url: "https://sourceware.org/binutils/docs/binutils/" }
    - { title: "Using as (GNU Binutils)", section: "9.4.6 Mapping Symbols", url: "https://sourceware.org/binutils/docs/as/" }
    - { title: "ARMv7-M Architecture Reference Manual (Arm DDI 0403D)", section: "A4.2.2 Use of labels in UAL instruction syntax; B1.5.6 Exception entry behavior; B3.2.18 BFAR", url: "https://developer.arm.com/documentation/ddi0403/latest" }
  code:
    - { package: NeoBswLib, path: "NeoBswLib/neo_TrapLog", symbols: [neo_TrapLog_Handler] }
status: reviewed
---

# Cornell Notes

## Topic: Reading disassembly and map

### Cue Column
- How do you get from a bare address to a function, a line and a variable?
- What are the four columns of a line of `objdump -d`?
- Why do you subtract 1 from a link register before you look it up?
- Which function is missing in a call trace after a tail call?
- Why does one C line appear in several places, or in none?
- What are the `.word` lines behind a function?
- What must match before you trust any of this?

### Notes Section

#### 1. Essence
![Animated figure: a program counter becomes a function, a source line and an instruction; register plus offset gives the bad address](assets/02_reading_disassembly_and_map-address-to-cause.svg)
*The example of part 3 in one picture: three tools for one address, then a small sum.*

```mermaid
flowchart LR
  A["Address from a log<br/>or debugger"] --> F{"What do I need?"}
  F -->|"function"| N["Map file or nm"]
  F -->|"source line"| L["addr2line, needs -g"]
  F -->|"exact instruction"| O["objdump -d"]
  O --> R["Register values<br/>+ instruction = cause"]
  classDef q fill:#fff3b0,stroke:#a89120
  classDef t fill:#e6d9ff,stroke:#7d5fb2
  class F q
  class N,L,O t
```
*Three tools, one address. Only the disassembly together with the registers tells you why it failed.*

What a map file contains is described in [Object, archive, ELF, map, hex](../../../05_Build-System/01_Compilers-GCC/01_learning/04_object_archive_elf_map_hex.md). Here you use it.

| Command | Answer |
|---|---|
| `nm -n -S app.elf` | All symbols by address, with size |
| `addr2line -f -e app.elf 0xE0` | Function and `file:line` |
| `addr2line -i …` | Also the functions that were inlined there |
| `objdump -d app.elf` | Every instruction |
| `objdump -d --disassemble=name app.elf` | One function |
| `objdump -d -S app.elf` | Instructions mixed with the source |

**One line of a disassembly:**

```text
  e0:   f9b0 2008     ldrsh.w  r2, [r0, #8]
  addr  machine code  mnemonic operands
```

A code of one group is a 16-bit instruction, two groups are 32 bits. The next address is `0xE4`. `<name+0x..>` behind a branch target is the function and the distance from its start.

**Lines that confuse at first**

| You see | Meaning |
|---|---|
| `.word 0x20000000` behind the last `bx lr` | Literal pool: constants that did not fit into an instruction, no code |
| `ldr r3, [pc, #12] ; (dc <show+0x44>)` | Load from that pool; the tool has computed the address |
| `bcc` where the source said `blo` | Same condition, other name |
| `nop` before a pool | Filler for alignment |
| No push at the start | Leaf function: LR stays in the register |

The assembler puts invisible marks into the file, `$t` before Thumb code, `$a` before A32 code and `$d` before data. The disassembler needs them; in a raw binary they are missing,
so data is shown as nonsense instructions.

**Optimised code does not look like the source**
- *Inlining.* The function has no own address in the caller. `addr2line -i` shows it.
- *Tail call.* If a call is the last action, the compiler writes `b` instead of `bl`. The caller vanishes from the call trace.
- *Moved and merged lines.* One line gives instructions in several places; two lines may share one instruction.
- *Removed code.* No instruction, no line: a breakpoint there jumps to the next one.

**Return addresses.** An address in LR or on the stack is where the program *continues*, one instruction behind the call. It also has bit 0 set in Thumb code. For the line of the call, look up
the value minus 1 for bit 0 and go a little further back, so that you land inside the `bl`.

> [!WARNING]
> ELF, map and flashed image must come from the same build. With another build the tools still answer, with a wrong function and no warning. Store the ELF of every release.

#### 2. In the Reference Package
The trap log stores the stack pointer, link register, fault status and address registers and a call stack. A developer translates these addresses with the map file
of the same build ([Trap logging](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/12_trap_logging.md) has an example with addresses only).
Its map files and their columns are explained in
[Reading the map file](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/01_learning/10_reading_the_map_file.md).
Disassembly is also used by a tool after the build: it disassembles the functions to find out who reads and writes which variable
([Resource model](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build/01_learning/10_resource_model.md)).

#### 3. Worked Example
A fault of the program [heater.c](../02_example/02_reading_disassembly_and_map/heater.c). **The register values are invented**, the addresses are from the real build:

```text
PC = 0x000000E0   LR = 0x00000107   R0 = 0x2000FFF8   BFAR = 0x20010000
```

1. *Function.* [find_symbol.py](../02_example/02_reading_disassembly_and_map/find_symbol.py) does what you do by hand in the map:

   ```text
   0x000000e0 = heater_check + 0x0 (of 0x12 bytes)
   0x00000106 = main + 0xa (of 0x30 bytes)
   ```

2. *Line.* `addr2line` gives `heater.c:27` for the PC: `return h->temp > h->limit;`.
3. *Instruction.* At `0xE0` stands `ldrsh.w r2, [r0, #8]`: load a signed halfword from `r0 + 8`.
4. *Cause.* `0x2000FFF8 + 8 = 0x20010000`. This is the fault address, and the first byte behind the RAM. So the read of `h->temp` (offset 8) failed, not `h->limit`
   (offset 10), and the pointer `h` is wrong: the structure would be half outside the RAM.
5. *Who called?* LR points into `main`. But `main` never calls `heater_check`; it calls `heater_step`. The disassembly explains it:

   ```text
   000000f2 <heater_step>:
     f2:  ldr   r2, [r0, #4]
     f4:  adds  r2, #1
     f6:  str   r2, [r0, #4]
     f8:  b.w   e0 <heater_check>
   ```

   The last call is a jump. LR still holds the return address of `heater_step`, so this function is missing in the trace. The build with `-Os` did that; the program is correct.

A null pointer would *not* fault on this memory map: flash starts at address 0, so reading address 8 just returns a word of the vector table.

#### 4. Elsewhere

| Tool | Same job |
|---|---|
| GDB | `info symbol 0xE0`, `info line *0xE0`, `disassemble heater_check` |
| LLVM | `llvm-objdump`, `llvm-nm`, `llvm-symbolizer` |
| Compiler Explorer | Source and assembly side by side, for small experiments |
| Compiler option `-S` | Assembly text before the assembler and linker; no final addresses |

**Related**
- [04 Data processing and memory access](04_data_processing_and_memory_access.md) · [06 Calls, stack and AAPCS](06_calls_stack_and_aapcs.md)
- [C: debugging with GCC and GDB](../../01_C/01_learning/23_debugging_with_gcc_and_gdb.md)

### Summary Section
(I write this part myself, from memory, after practising.)
