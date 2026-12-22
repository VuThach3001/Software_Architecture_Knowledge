---
id: open-toolchain-ecu-platform-n-07-minimal-skeleton
title: Minimal skeleton
kind: recipe
packages: [NeoBswLib, NeoConf, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.9.4" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.2.6, 5.3.3" }
  code:
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_Main/neo_Main_Cfg_<Device>.c", symbols: [neo_Main_JumpTable_cau32] }
    - { package: NeoBswLib, path: "NeoBswLib/neo_Main" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: draft
---

# Cornell Notes

## Topic: Minimal skeleton

### Cue Column
- What is the smallest program that still has all layers?
- Which file changes when the schedule changes? Which one when the chip changes?
- Why does the lamp switch on at 65 ms and not at 50 ms?
- What does the skeleton leave out on purpose?
- What is the next step, and how do you know that the last one works?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  C["app/ · SpdMon<br/>one component"] --> R["rte/ · header, buffers,<br/>task bodies"]
  G["gen/ · signal header<br/>from cfg/"] --> R
  R --> M["mcal/ · Io_Mini.h<br/>hardware boundary"]
  O["os/ · task table,<br/>dispatcher"] -->|"calls the task bodies"| R
  M --> H["host/ now,<br/>target/ later"]
  classDef app fill:#cfe8ff,color:#102a43
  classDef rte fill:#ffe4b3,color:#4a3000
  classDef os fill:#e0e0e0,color:#222222
  classDef mcal fill:#ffd6d6,color:#512321
  class C app
  class R,G rte
  class O os
  class M,H mcal
```
*One folder per layer. Each folder can be replaced without touching the others, and that is the only purpose of this program.*

A first version should be small enough to understand in an hour, and complete enough to have every seam of the
large system. This one reads a speed from a received frame, filters it, and switches a lamp on above a limit.
It has one component, three tasks, one frame and one calibration value. It has no safety function and is not a
product.

The complete code is in [02_example/minimal_skeleton](../02_example/minimal_skeleton/README.md). It is
self-written, and all names, addresses and values are invented.

#### 2. In the Reference Package

| Seam | Reference package | Skeleton |
|---|---|---|
| Component | 1,168 component headers | `app/SpdMon.c` |
| RTE | 99 generated C files | `rte/Rte.c`, by hand |
| Task table | 97 tasks, generated kernel | 3 rows in `os/Os_Cfg.c` |
| Configuration to code | About 750 actions | `cfg/gen_signals.py`, 38 lines |
| Memory layout | Two inventories, 47 regions | `ld/skeleton.ld`, 3 regions |
| Start | Boot stage, jump table with one entry per core, state manager, `StartOS` | `main()` on the PC |

The last row is the largest simplification. On a multicore chip every core needs a stack and initialised RAM
before C code may run, and the master core releases the others (SWS_OS 7.9.4, [Jump table and per core entry](../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/03_jump_table_and_per_core_entry.md)).
Start with one core.

##### The component and its header

The component includes only its own header, as in AUTOSAR (SWS_RTE 5.3.3):

```c
void SpdMon_Run_10ms(void)
{
    uint16 raw;
    if (Rte_Read_Speed_raw(&raw) == RTE_E_OK) {
        SpdMon_filt = (uint16)((3u * SpdMon_filt + raw + 2u) / 4u);
    }
    (void)Rte_Write_Lamp_on((boolean)(SpdMon_filt > Rte_Prm_Limit_value()));
}
```

##### The task table and a small RTE

The table is the only place that knows periods and offsets. Its order is the priority:

```c
const Os_TaskCfg Os_TaskTable[] = {
    { Task_10ms,   10u, 0u },   /* body, period, offset in ms */
    { Task_20ms,   20u, 5u },
    { Task_100ms, 100u, 7u },
};
```

`Os_Tick` runs once per millisecond and calls each task that is due. A task runs to its end, and nothing
interrupts it. This is a dispatcher, not an OSEK kernel. The RTE file holds two buffers, the calibration value
and the task bodies, as a generated RTE would (SWS_RTE 4.2.2.6):

```c
void Task_10ms(void)
{
    Rte_Buf_Speed_raw = (uint16)SIG_GET(Io_RxFrame(), SpeedRaw);
    SpdMon_Run_10ms();
}
void Task_20ms(void) { Io_SetLamp(Rte_Buf_Lamp_on); }
```

##### The linker fragment

```text
.text    : { KEEP(*(.vectors)) *(.text .text.* .rodata .rodata.*) } > FLASH
.caldata : { __cal_start = .; KEEP(*(.caldata .caldata.*)) __cal_end = .; } > CAL
.data    : { __data_start = .; *(.data .data.*) __data_end = .; } > RAM AT > FLASH
```

`AT > FLASH` gives `.data` two addresses: it runs in RAM, and its start values lie in flash. The start-up code
must copy them, and must clear `.bss`. The calibration value has its own region, so that a tool can exchange it
alone.

#### 3. Worked Example

**What was built.** GCC 15.2.0 (MSYS2, x86-64) compiled the C files on a PC with
`-std=c11 -Wall -Wextra -Werror`, without a warning. The program was **not** compiled for an Arm target, because no
free Arm C compiler was installed. So the skeleton itself was **never linked** with `ld/skeleton.ld`. Only the script
was tried, with lld 23.1.5 and a small Armv8-R assembly object: `.caldata` was placed at `0x00040000`, and `.data` got
its address in RAM and a load address in flash, right behind `.text`.

**What it prints for 100 ms:**

```text
t=  7 ms alive
t= 50 ms Lamp_on in the RTE buffer -> 1
t= 65 ms lamp pin -> 1
task 0: 10 activations
task 1: 5 activations
task 2: 1 activations
```

**Check it by hand.** The frame holds raw speed 1000 (100.0 km/h), and the limit is 800. Integer division drops the
remainder, so the filter computes `(3 × old + 1000 + 2) / 4`:

| t in ms | 0 | 10 | 20 | 30 | 40 | 50 |
|---|---|---|---|---|---|---|
| Filter | 250 | 438 | 579 | 684 | 763 | **822** |

At 50 ms, 822 is the first value above 800. The 20 ms task runs at 5, 25, 45 and then 65 ms, so the pin follows
15 ms later. The task count is 10 + 5 + 1 = 16 activations.

**Memory of the table.** On a 32-bit target one row needs 4 + 2 + 2 = 8 bytes, so the table has 3 × 8 = **24 bytes**.
On the PC a pointer has 8 bytes. With padding, one row has 16 and the table 48, as the program reports. The
size of a structure is a property of the target, not of the source.

#### 4. Elsewhere

Instead of growing this dispatcher, replace it. The order below changes one thing at a time, and each step has a
test:

| Step | Replace | Done when |
|---|---|---|
| 1 | `host/` by a start-up file and drivers for one core | The alive signal appears on the board or in an emulator |
| 2 | `os/` by Trampoline or FreeRTOS ([note 03](03_os_alternatives.md)) | The same 16 activations in 100 ms |
| 3 | `rte/` by a generator ([note 04](04_rte_alternatives.md)) | The generated files behave like the hand-written ones |
| 4 | the constant frame by a CAN driver | Speed changes on the bus reach the lamp |
| 5 | the fixed limit by an A2L and a patched hex ([note 06](06_calibration_toolchain_alternatives.md)) | The lamp switches at the new limit |

If you want drivers and boards more than AUTOSAR interfaces, start from a Zephyr or OpenBSW example instead.

**Related**
- [01 · What is tool independent](01_what_is_tool_independent.md)
- [02 · Compiler and linker port](02_compiler_and_linker_port.md)
- [05 · BSW configuration alternatives](05_bsw_configuration_alternatives.md)
- [From sources to a flashable image](../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/01_from_sources_to_a_flashable_image.md)
- [Generated task bodies](../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/10_generated_task_bodies.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
