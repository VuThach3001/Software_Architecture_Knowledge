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
status: reviewed
---

# Cornell Notes

## Topic: Flash driver variants

### Cue Column
- How does one Fls module support several device families?
- What selects the driver: a run-time check or the build?
- What does "erase" mean when a memory needs no erase before a write?
- How many device commands does a 1,500-byte write need?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    FEE["Fee file system"] --> CORE["Fls core<br/>checks, splits, counts time slices"]
    CORE --> TAB["Function table<br/>prog · erase · read · compare"]
    TAB -->|"ECU build"| SEL["Driver of one family"]
    TAB -->|"virtual ECU build"| SIM["Simulated flash"]
    TAB -.->|"other projects"| OTH["Other families<br/>external flash"]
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

| Part | Contains | Who needs it |
|---|---|---|
| `Mem/Fls` | Checks, job state, splitting | Every project |
| One `neo_Fls<Device>` folder per family | Hardware sequences: program, read, compare, and erase if the memory needs it | Projects with this family |
| Driver for external flash | The same operations for a separate flash chip | Projects with such a chip |
| Service library | Register access, below a driver | The driver of its family |

The build selects the driver. Every driver file is wrapped in a preprocessor condition with its own
define, and `_neoout/Fls_Cfg.h` sets only one of them. The other files compile to empty objects.
There is no run-time detection of the family. Note 01 shows how the map file proves the choice.

##### The function table

`_neoout/Fls_Cfg.c` contains a table with one function pointer per operation. Read it early, because it
shows what a driver can do in a given project:

| Slot | What to look for |
|---|---|
| Program, read, compare | The entry points of the driver |
| Erase | A real sector erase, or a function that programs the erased value |
| Blank check | Filled only if the memory can tell "erased" from "programmed" |
| Optional device functions | Initialization or a main function that only some devices need |

An empty slot is normal. It says that the device or the project does not use the operation. The service
switches in `_neoout/Fls_Cfg.h` must agree with the table. The standard makes several services
optional too, for example cancel, compare and blank check.

The virtual-ECU build uses the same core but fills the table from a separate simulated-flash driver.
Fee and NvM do not notice the difference.

##### Erase without erase

Classic flash must be erased sector by sector before it can be programmed again. Fls therefore has
`Fls_Erase`, which works on whole sectors (`SWS_Fls_00218`). Some newer non-volatile memories can
overwrite a page directly. A driver for such a memory still has to offer the AUTOSAR service. It can then
fill the erase slot with a function that programs the erased value into the pages.

The kind of memory reaches up into the layers above:

| Question | Memory with sector erase | Memory with direct overwrite |
|---|---|---|
| How does the file system get free space? | It copies the living blocks and erases a sector | It overwrites old areas |
| What does a sector mean? | The smallest unit that can be erased | Only a number for the interface and the address checks |
| What must be planned? | Time for the erase, also near the shutdown | Only the wear of the pages |

`neo_FeeFs3` belongs to the second column. It never requests an Fls erase job. Where it must clear an area, it
overwrites it with a pattern. So driver and file system are chosen together.

##### Splitting a write

Work is split at two levels:

1. **The core** divides the length into whole pages and a rest. The rest goes into a small buffer that is
   filled up with the erased value. In one main-function call the core continues with the next piece as
   long as each piece finishes immediately and a configured limit of bytes per call is not reached.
2. **The driver** chooses the largest command that fits. The sizes depend on the device. Here is an
   **invented** device with pages of 8 bytes:

| Remaining length | Address aligned to | Command |
|---|---|---|
| ≥ 256 bytes | 256 | Burst of 256 bytes |
| ≥ 64 bytes | 64 | 64 bytes |
| otherwise | 8 | One page of 8 bytes |

After it starts a command, the driver polls once. If the hardware is still busy, the main function
returns and a later call polls again. Read and compare finish inside the call.

#### 3. Worked Example

The file system writes 1,500 bytes to the invented device. The address is aligned to 256. How many commands
are needed?

1. The core splits: $1{,}500 = 187 \times 8 + 4$. So 1,496 bytes are whole pages and 4 bytes are left.
2. The driver takes 5 bursts: $5 \times 256 = 1{,}280$ bytes. 216 bytes remain.
3. The next address is still aligned to 256, but 216 is less than 256. It takes 3 commands of 64
   bytes. 24 bytes remain, which need 3 single pages.
4. The last 4 bytes are filled up to one page of 8 bytes: 1 command.

Total: $5 + 3 + 3 + 1 = 12$ commands for 188 pages. With single pages only, it would be 188 commands.

How long does it take? If every command needs one later poll, each main-function call ends one command
and starts the next. The job then needs 13 calls: one to start and 12 to finish. These calls come from
a background task (note 01), so the time depends on the load of that core. The configured limit of
bytes per call is then not what slows the job down.

Now move the start address by one page. The driver must begin with small commands until it reaches an
aligned address. The same data then needs more commands:

| Part | Commands |
|---|---|
| Up to the next 64-byte border | 7 single pages |
| Up to the next 256-byte border | 3 of 64 bytes |
| Main part | 4 bursts of 256 bytes |
| Rest of the whole pages, 224 bytes | 3 of 64 bytes and 4 single pages |
| The filled page | 1 |

That is 22 commands instead of 12. Good alignment is worth more than a higher limit.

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
