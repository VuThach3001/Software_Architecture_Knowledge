---
id: ecu-bsw-calibration-and-measurement-n-04-overlay-ram-and-data-sets
title: Overlay RAM and data sets
kind: flow
packages: [NeoCalSup, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.1.2, 4.2.9.3.4, 4.2.9.3.5" }
  code:
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_Prv_OvlPrv.h" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_Ovl.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_OvlBlock.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_Dataset.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_SetCalpage.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_Reset.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Eec" }
    - { package: configuration_output, path: "_neoout/neo_Dme_Cfg_Prv.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/prj_linker_cmd.lcf" }
status: reviewed
---

# Cornell Notes

## Topic: Overlay RAM and data sets

### Cue Column
- Why does a change of two bytes cost a whole block of RAM?
- How do you find the RAM address of a redirected cell?
- What exactly happens at a page switch?
- When does a used block become free again?

### Notes Section

#### 1. Essence

![A map cell moves from flash to overlay RAM and the application result changes](assets/04_overlay_ram_and_data_sets-map-cell-to-result.svg)
*One changed cell, step by step. All numbers are invented and match the worked example.*

**Overlay RAM** is RAM that can answer at a flash address. A **redirection entry** in the hardware holds three
things: a flash address, a RAM address and a mask. The mask says which address bits select the block.
The other bits are the offset inside the block and pass through unchanged.

```mermaid
flowchart LR
  A["Address from the core"] --> S["Upper bits<br/>select the block"]
  A --> O["Lower bits<br/>offset in the block"]
  S --> E{"Entry matches<br/>and is enabled?"}
  E -->|"yes"| R["RAM block + offset"]
  E -->|"no"| F["Flash, unchanged address"]
  O --> R
  classDef mcal fill:#ffd6d6,color:#512321
  classDef ecu fill:#d9f2d9,color:#193c2c
  class S,O,E mcal
  class A,R,F ecu
```
*The hardware splits the address. Only the upper bits are compared.*

A **data set** is the full collection of calibration values for one ECU variant. It has its own areas
in flash, apart from the code. That gives two advantages: the data can be replaced without the code,
and the overlay driver knows where a write makes sense.

#### 2. In the Reference Package

##### The areas

The linker file collects calibration data in numbered data-set areas. The configuration of `neo_Dme`
lists them. Each has a start, an end and a **read limit**, the last address with real data.

- The areas tell the driver which addresses hold calibration data.
- Each area must start and end at a multiple of the largest block size. Otherwise the compiler stops.
- A block may reach beyond the read limit. The driver fills this rest with zeros instead of copying it.

The numbers of the areas are not versions of the calibration. Together the areas form one data set. An
invented example: a project has two areas, one of 256 KiB and one of 128 KiB. Its data set then has room for
384 KiB, and one map lies completely in one of the two.

##### Two owners of the RAM

`neo_Eec` prepares the overlay RAM at startup. It checks whether the content is still valid. If not, all
cores initialise their parts together. Some of the RAM is reserved for fixed purposes. The rest is a
pool, and `neo_Dme` takes its blocks from the end of it.

##### The size of a block

The driver does not ask how much you want to change. It calculates one block size for each group of
flash banks:

> block size = largest power of two that is not greater than *free RAM at the start ÷ number of entries*

So all blocks of a group have the same size, and there is normally a RAM block for every entry. The price is
the rounding: almost half of the RAM can stay unused. The size must be a power of two, because a mask can
only cut an address at a bit.

##### The order of actions

1. Take a block from the pool, aligned to its own size.
2. Copy the flash content, 64 bytes per step.
3. Write the entry. If the working page is active, enable it at once. RAM and flash are still equal, so
   nobody sees a jump.
4. Write the new bytes, with interrupts of this core locked for a short time.
5. Invalidate the data cache. Now this core reads the new value. The others follow within one period
   of their cache process (note 03).

The order of 3 and 4 is the clever part. The switch from flash to RAM is invisible, and only the small write
changes the behaviour.

> [!NOTE]
> The lock covers at most 64 bytes. A larger change becomes active in pieces. To change many values
> together, prepare them while the reference page is active, then switch the page. The core that
> switches sees all of them at once. The other cores follow after their next cache invalidation.

##### Page switch and reset

| Action | Effect on the entries | Effect on the RAM blocks |
|---|---|---|
| switch to the reference page | all are disabled | content stays |
| switch to the working page | the used ones are enabled again | content stays |
| reset of all changes | all are cleared | all return to the pool |

A page switch copies nothing. It only writes enable bits and invalidates the cache, so its duration
does not depend on the number of changes. There is no way to give back a single block. Even if you
restore the old value, the block stays in use until all changes are dropped together.

#### 3. Worked Example

Invented hardware: 32 KiB of overlay RAM from 0x7000_0000 to 0x7000_7FFF and 8 redirection entries.

**Block size.** 32,768 / 8 = 4,096 bytes = 0x1000. This is a power of two. The mask is 0xFFFF_F000.

**First change.** The cell of `Demo_trqLim_MAP` is at 0x9004_2A50 (note 02).

| Quantity | Calculation | Result |
|---|---|---|
| start of the flash block | 0x9004_2A50 AND 0xFFFF_F000 | 0x9004_2000 |
| offset | 0x9004_2A50 − 0x9004_2000 | 0xA50 |
| RAM block, taken from the end | 0x7000_8000 − 0x1000 | 0x7000_7000 |
| RAM address of the cell | 0x7000_7000 + 0xA50 | 0x7000_7A50 |

The whole map lies at 0x9004_2A30 to 0x9004_2A59, so it fits into this one block.

**What the application reads.** The code still uses 0x9004_2A50. The hardware answers from
0x7000_7A50 with 2400, which means 240 Nm. At 2,500 rpm and 65 °C the interpolation now gives:

- At 2,000 rpm: 175 Nm, as before.
- At 3,000 rpm: 240 + 0.5 × (210 − 240) = 225 Nm.
- Between them: 175 + 0.5 × (225 − 175) = **200 Nm** instead of 195 Nm.

**Two more changes.** A parameter at 0x9004_2F10 lies in the same block. It costs nothing. A parameter
at 0x9004_3004 lies in the next flash block. It costs a second RAM block, at 0x7000_6000.

So the number of blocks depends on how the changes are spread, not on how many there are. With 8
entries, 2,000 changes in 8 blocks are fine. Nine changes in nine blocks are not.

**After the session.** The new value exists only in RAM. The engineer saves the changed values on
the PC. A later step writes them into a new hex file.

#### 4. Elsewhere

The RTE specification also offers software methods: pointer tables in RAM or a full RAM copy. They work
without overlay hardware but cost RAM or run time in every ECU, also when nobody calibrates. Operating
systems on a PC know a cousin of the overlay: copy-on-write maps a page to new memory at the first
write. The idea is the same, but a memory management unit handles thousands of small pages.

**Related**

- [Emulation interface](03_emulation_interface.md): how the request arrives and when it is finished.
- [Parameters, curves and maps](02_parameters_curves_maps.md): the map and its first result.
- [Calibration data patching](../../../07_Post-Build/01_learning/05_calibration_data_patching.md): new values in the hex file.
- [Compiler and linker](../../../06_Compiler-and-Linker/README.md): the regions behind the names.

### Summary Section

<!-- Written by me, from memory, after practising. -->
