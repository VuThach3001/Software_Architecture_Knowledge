---
id: ecu-bsw-calibration-and-measurement-n-03-emulation-interface
title: Emulation interface
kind: concept
packages: [NeoCalSup, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.3.3, 4.2.9.3.4" }
  code:
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_Write.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_WriteSub.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_Background.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_Prv_BackgroundPrv.h" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_GetState.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_InvalidateDCache.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Distab" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Cfg.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C1_C1_neo_Dme_Bg.c" }
status: draft
---

# Cornell Notes

## Topic: Emulation interface

### Cue Column
- Who decides which flash block moves to RAM: the ECU or the tool?
- Why does a write request often end as "busy"?
- How does a changed value reach the caches of all cores?
- Why does the measurement copy start with the largest data type?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Application<br/>reads a constant"] --> F["Flash address"]
  F --> Q{"Redirected?"}
  Q -->|"no"| R["Flash content"]
  Q -->|"yes"| W["RAM content<br/>changed by the tool"]
  classDef app fill:#cfe8ff,color:#17324d
  classDef mcal fill:#ffd6d6,color:#512321
  classDef ecu fill:#d9f2d9,color:#193c2c
  class A app
  class Q mcal
  class F,R,W ecu
```
*Emulation means: RAM plays the role of flash. The application does not notice it.*

Flash cannot change one cell quickly. So the ECU emulates it: a RAM block answers instead of the
flash block. The RTE specification calls this **data emulation** and separates methods with and
without software support. If the hardware redirects the access, the RTE has nothing to do.

The **emulation interface** is the contract between two sides. One side wants a new value. The other
side owns RAM and redirection hardware. The contract must answer three questions: who picks the block,
who writes the bytes, and how does the writer learn that the value is active?

#### 2. In the Reference Package

The package has two answers, because two kinds of tool access exist.

| Question | Request path (`neo_Dme`) | Probe path (probe driver) |
|---|---|---|
| Who asks? | ECU software, for example the XCP module | external hardware on the debug interface |
| Who picks the RAM block? | the ECU | the tool |
| Who writes the bytes? | the ECU | the tool |
| What does the ECU software do? | everything | it only cooperates |

Only one of them can own the overlay hardware at a time. Two owners would overwrite each other's entries.
The rest of this note follows the request path.

##### The request path

```mermaid
flowchart TB
  A["Write request"] --> Q{"Block already<br/>in RAM?"}
  Q -->|"yes"| W["Write the bytes"]
  W --> F["Finished"]
  Q -->|"no"| C{"Compare with flash:<br/>all bytes equal?"}
  C -->|"yes"| F
  C -->|"no"| K["Copy the block,<br/>64 bytes per step"]
  K -->|"block redirected"| Q
  K -->|"no RAM or entry free"| X["Out of RAM"]
  classDef drv fill:#fff3b0,color:#4a4010
  classDef os fill:#e0e0e0,color:#222222
  class C,Q,K,W drv
  class A,F,X os
```
*Simplified path of one request in `neo_Dme`. The word "busy" covers compare, copy and write.*

A request names an address, a page, a number of bytes and a buffer. The work has two parts:

1. **Direct.** The call itself makes the first step. A request of up to 64 bytes finishes here if its
   bytes are equal or its block is already in RAM. A second change in the same block is therefore quick.
2. **Background.** If a flash block must be copied first, the call returns "busy". The task
   `NeoTask_C1_C1_neo_Dme_Bg` does the rest. It works in small steps, checks the clock after each
   step and stops when its short time budget is used up. Then it activates itself again.

The client polls the state. This poll has a second duty: before it reports "finished", it invalidates
the data cache of its own core. So "finished" means more than "the bytes are written". The core that
polls reads the new value from now on.

The other cores have caches of their own, and this step clears only the cache of the calling core. For them a
small `neo_Dme` process runs in a 10 ms task on each of the six cores and invalidates the local data
cache. A changed constant reaches every core within one 10 ms cycle, apart from scheduling delay. For a
short time two cores can therefore read different values.

The background task serves one client until its request is complete. It cannot alternate between
clients, because there is only one copy job at a time.

##### Measuring over the probe

The probe path also needs measured values. The tool writes a **display table**: a list of addresses
for one raster. A **raster** is a fixed rhythm, such as 10 ms or one engine segment. `neo_Distab` copies the
values into an output table and triggers the probe.

| Raster | Where the copy runs |
|---|---|
| time raster | end hook of a task with this period |
| engine segment | a process in the engine-synchronous tasks |

The end hook is a good place: all processes of the task are done, so the
values belong together. The XCP events for 10 and 100 ms sit in the same end hooks.

The copy routine takes 64-bit values first, then 32, 16 and 8 bits. It packs small values into full
32-bit words, because the output memory accepts only 32-bit writes.

#### 3. Worked Example

**A write request.** Invented addresses from note 02. The client wants 240 Nm in the cell at
0x9004_2A50. The conversion is 0.1 Nm per bit, so the new raw value is 2400 instead of 2200. The
request is two bytes long. Assume that the redirected block has 4,096 bytes.

| Step | Where | Result |
|---|---|---|
| compare 2 bytes | in the call | different, the client gets "busy" |
| reserve a RAM block | background | block reserved |
| copy 4,096 bytes in steps of 64 | background | 4,096 / 64 = 64 steps |
| check again | background | the block is in RAM now |
| write 2 bytes | background | finished |

That is 1 + 64 + 1 + 1 = 67 background steps for two bytes. A second cell in the same block needs
none of them: the call finds the block in RAM, writes and finishes.

**A measurement table.** Invented: one 64-bit value, three 32-bit, three 16-bit and five 8-bit values.

- 64 bit: 2 words. 32 bit: 3 words.
- 16 bit: two values fill 1 word. The third value shares 1 word with two of the 8-bit values.
- 8 bit: three values are left. They need 1 word.

Together 2 + 3 + 1 + 1 + 1 = 8 words = 32 bytes. The pure data is 8 + 12 + 6 + 5 = 31 bytes. A small
header in front of the table is not counted here.

#### 4. Elsewhere

A debugger also changes memory in a running controller. It can set a RAM variable directly, but it
usually stops the core to work with flash. For an engine this is no option. Simulated ECUs on a PC take
the easiest way: the constants are ordinary variables there, and nobody needs emulation.

**Related**

- [Overlay RAM and data sets](04_overlay_ram_and_data_sets.md): how the block is found and redirected.
- [Transport and measurement protocols](../../05_Transport-and-Measurement-Protocols/README.md): the XCP module as a client.
- [OS and scheduling](../../../09_OS-and-Scheduling/README.md): background tasks and end hooks.
- [XCP protocol](../../../../../03_Interfaces-and-Protocols/05_Automotive/06_XCP/README.md): the commands of the tool.

### Summary Section

<!-- Written by me, from memory, after practising. -->
