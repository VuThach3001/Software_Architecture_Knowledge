---
id: ecu-bsw-memory-stack-n-06-flash-driver-variants
title: Flash driver variants
kind: concept
packages: [Mem, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_FlashDriver, section: "7.1, 7.3, 8.3.2, 8.3.3, 8.5.1" }
  code:
    - { package: Mem, path: "Mem/Fls/Fls_Write.c" }
    - { package: Mem, path: "Mem/Fls/Fls_Erase.c" }
    - { package: Mem, path: "Mem/Fls" }
    - { package: configuration_output, path: "_neoout/Fls_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Fls_Cfg.c" }
status: draft
---

# Cornell Notes

## Topic: Flash driver variants

### Cue Column
- How does one Fls module support several device families?
- What selects the driver: a run-time check or the build?
- What does "erase" mean when a memory needs no erase before a write?
- How many device commands does a 1,000-byte write need?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    FEE["Fee file system"] --> CORE["Fls core<br/>checks, splits, counts time slices"]
    CORE --> TAB["Function table<br/>prog · erase · read · compare"]
    TAB -->|"ECU build"| SEL["Driver of the selected family"]
    TAB -->|"virtual ECU build"| SIM["Simulated flash"]
    TAB -.->|"other products"| OTH["Family A · family B · external flash"]
    SEL --> LIB["Service library<br/>register access"]
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef mcal fill:#ffd6d6,color:#512321
    classDef os fill:#e0e0e0,color:#222222
    class FEE ecu
    class CORE,TAB,SEL,LIB mcal
    class SIM,OTH os
```
*The core never names a device. It calls through a table that the generator fills for one driver.*

`Fls` is the driver for flash memory. AUTOSAR defines its services, not the hardware access. The
general note [flash driver](../../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/05_flash_driver.md)
covers jobs, sectors, pages and polling. This note shows how variants are organized.

#### 2. In the Reference Package

##### Core and device drivers

`Mem/Fls` contains everything that is equal for all devices: parameter checks, the job state and the
split of a job into pieces. Each device family has a folder `neo_Fls<Device>` (`<Device>` stands for
the microcontroller family name) with the hardware sequences.

| Folder | Lines in C files | In the image? |
|---|---|---|
| Driver, family A | 6,268 | No |
| Driver, family B | 2,166 | No |
| Driver for external flash | 3,397 | No |
| Selected driver | 2,348 | Yes, partly |
| Service library of the selected family | 4,599 | Yes, partly |

The build selects the driver. Every driver file is wrapped in a preprocessor condition with its own
define, and `_neoout/Fls_Cfg.h` sets only one of them. The other files compile to empty objects.
There is no run-time detection of the family.

##### The function table

`_neoout/Fls_Cfg.c` contains a table with one function pointer per operation. Its content is worth
reading, because it shows what this ECU can do:

| Slot | Content |
|---|---|
| Program | Program function of the driver |
| Erase | **The same function as "program"** |
| Read, compare | Functions of the driver |
| Blank check | Empty |
| Optional device functions | Main function and initialization are filled, six others are empty |

The service switches agree with the table: cancel, set mode, blank check, suspend, interrupts and
timeout supervision are all off. The driver works by polling only.

The virtual-ECU build uses the same core but fills the table from a separate simulated-flash driver.
Fee and NvM do not notice the difference.

##### Erase without erase

Classic flash must be erased sector by sector before it can be programmed again. Fls therefore has
`Fls_Erase`, which works on whole sectors (`SWS_Fls_00218`). The selected memory can overwrite a page
directly. Its driver has no erase file. For an erase job it programs the erased value into the pages.

This explains three things from the earlier notes:

- Both sections of the file system can be used again and again without a sector erase.
- `neo_FeeFs3` never requests an Fls erase job. Where it must clear an area, it overwrites it with a
  pattern.
- The configured sectors exist for the interface and the address checks. They say nothing about the
  smallest area the hardware can change.

The drivers for families A, B and external flash do have erase files. A file system for them must plan
erase times. That is one reason why driver and file system are chosen together.

##### Splitting a write

Work is split at two levels:

1. **The core** divides the length into whole pages of 16 bytes and a rest. The rest goes into a small
   buffer that is filled up with the erased value. In one main-function call the core continues with
   the next piece as long as each piece finishes immediately and the limit of 1,024 bytes is not
   reached.
2. **The driver** chooses the largest command that fits:

| Remaining length | Address aligned to | Command |
|---|---|---|
| ≥ 128 bytes | 128 | Burst of 128 bytes |
| ≥ 32 bytes | 32 | 32 bytes |
| otherwise | 16 | One page of 16 bytes |

After it starts a command, the driver polls once. If the hardware is still busy, the main function
returns and a later call polls again. Read and compare finish inside the call.

#### 3. Worked Example

The file system writes 1,000 bytes to an address that is aligned to 128. How many commands are
needed?

1. The core splits: $1{,}000 = 62 \times 16 + 8$. So 992 bytes are whole pages and 8 bytes are left.
2. The driver takes 7 bursts: $7 \times 128 = 896$ bytes. 96 bytes remain.
3. The next address is still aligned to 128, but 96 is less than 128. It takes 3 commands of 32
   bytes.
4. The last 8 bytes are filled up to one page of 16 bytes: 1 command.

Total: $7 + 3 + 1 = 11$ commands for 63 pages. With single pages only, it would be 63 commands.

How long does it take? If every command needs one later poll, each main-function call ends one command
and starts the next. The job then needs 12 calls: one to start and 11 to finish. These calls come from
the background task of core 1 (note 01), so the time depends on the load of that core. The
configured limit of 1,024 bytes per call is not what slows the job down.

Now move the start address by 16 bytes. The driver must begin with small commands until it reaches an
aligned address. The same data then needs more commands: 1 page, 3 commands of 32 bytes, 6 bursts
(768 bytes), 3 commands of 32 bytes, 1 page and the filled page. That is 15.

#### 4. Elsewhere

A silicon vendor usually delivers the MCAL with exactly one Fls for one device family, without a
function table. For external serial flash, the standard describes an Fls that reaches the chip through
SPI and must check the hardware id at initialization (`SWS_Fls_00144`). In both cases, look up first
whether the memory needs an erase and how large the smallest erase unit is.

**Related**
- [05 · Flash emulation and file system layers](05_flash_emulation_and_file_system_layers.md)
- [01 · Memory package tour](01_memory_package_tour.md)
- [Anatomy of a package](../../../01_Architecture-Overview/01_learning/05_anatomy_of_a_package.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
