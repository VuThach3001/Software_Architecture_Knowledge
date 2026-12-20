---
id: ecu-startup-and-shutdown-n-02-boot-control-blocks
title: Boot control blocks
kind: concept
packages: [NeoBootCtrl, NeoBswLib, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.11.1" }
  code:
    - { package: NeoBootCtrl, path: "NeoBootCtrl/neo_NeoBootCtrl" }
    - { package: NeoConf, path: "NeoConf/NeoBootCtrl/neo_NeoBootCtrl" }
    - { package: NeoBswLib, path: "NeoBswLib/neo_Reset", symbols: [NeoResetHWResets, NeoResetSBResets] }
status: reviewed
---

# Cornell Notes

## Topic: Boot control blocks

### Cue Column
- Why does the boot control package contain Java and hex templates, but no C files?
- Which seven hex files does boot control generation write, and which one depends on the project's configuration?
- What are the start and end patterns in the configuration hex for?
- Why is the configuration split into three parts with different error reactions?
- How does boot control share the reset numbering with the application?
- How much room is left in the configuration hex?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  B["Boot code: same binary for all projects"] --> R{"Config block valid? start and end pattern"}
  C["Config block: generated per project"] --> R
  R -->|"yes"| U["Use project settings"]
  R -->|"no"| S["Safe default reaction"]
  classDef boot fill:#fff3b0
  class B,C,R,U,S boot
```
*Separate a fixed, tested binary from a small, framed settings block; the frame decides whether the settings are trusted.*

A boot stage that every ECU of a platform runs must be the same, tested binary; only its
settings differ per project. The usual way to get there is to ship the boot code **as a
binary** and to generate a small **configuration block** that the binary reads at a fixed
place. The block is framed by known patterns so the boot code can tell a valid block from
erased or corrupt flash, and it is placed apart from the code so either can be replaced.

AUTOSAR leaves this stage out entirely: it only describes how the application selects a
boot target before a reset (SWS_ECUStateManager 7.11.1). The general picture of boot
stages is in note 01 and in `02_Software/03_Microcontrollers/10_Bootloader-DFU`.

#### 2. In the Reference Package

```mermaid
flowchart TB
  subgraph Pkg["NeoBootCtrl/neo_NeoBootCtrl (package)"]
    J["Java generators"]
    T["hxt templates per device"]
    D["device JSON: memory, resets"]
  end
  subgraph Cfg["NeoConf/NeoBootCtrl/neo_NeoBootCtrl"]
    V["EcucValues of the project"]
  end
  subgraph Out["_neoout"]
    H1["BootMgr.hex"]
    H2["HwBase.hex"]
    H3["Secu.hex"]
    H4["SysChip.hex"]
    H5["Tsw.hex"]
    H6["Cfg.hex"]
    H7["Epilogue.hex"]
    R["Report.txt"]
    RJ["ResetsHw / Sb / Traps .json"]
  end
  V --> J
  T --> J
  D --> J
  J --> H1 & H2 & H3 & H4 & H5 & H6 & H7 & R & RJ
  RJ --> RR["neo_Reset generator"]
  classDef boot fill:#fff3b0
  class J,T,D,V,H1,H2,H3,H4,H5,H6,H7,R,RJ boot
```
*The package turns device templates plus project values into seven hex parts; only `Cfg.hex` really holds project settings, and the reset lists flow on to `neo_Reset`.*

##### Purpose
`NeoBootCtrl` (one module, `neo_NeoBootCtrl`, 137 files) builds the first software stage of
the ECU. It contains no C source at all: 44 Java classes (configuration
readers, a hex generator, a linker for the parts, a memory manager, a report writer), a
set of `*.hxt` hex templates per supported device, device description JSON files and
five FreeMarker templates (three headers, the report and a hex copy script).

##### The seven hex parts
Generation writes these files to `_neoout` (sizes are the hex text sizes in this build):

| File | Role | Size (text) |
|---|---|---|
| `neo_NeoBootCtrl_HwBase.hex` | Hardware base code: clocks, cores, RAM | ~76 KB |
| `neo_NeoBootCtrl_Tsw.hex` | Plant (end-of-line) software support | ~37 KB |
| `neo_NeoBootCtrl_Secu.hex` | Security part (secure-boot handshake) | ~26 KB |
| `neo_NeoBootCtrl_BootMgr.hex` | Boot manager: chooses the next block | ~9 KB |
| `neo_NeoBootCtrl_SysChip.hex` | Set-up of the system basis chip | ~4 KB |
| `neo_NeoBootCtrl_Epilogue.hex` | Block end record for the memory layout | ~3 KB |
| `neo_NeoBootCtrl_Cfg.hex` | Project configuration block | ~3 KB |

Each code part is copied from the template for the selected device; the configuration
hex is computed from the project's values. A `flashconfig_neobootctrl_cfg.h` header and
`neo_NeoBootCtrl_ReProgAddresses.json` (the address ranges for reprogramming) are written
too. The whole boot control area is configured as 96 KiB, with an **original** and a
**copy** location, so a damaged primary copy can be replaced (to verify how the
copy is used).

##### The configuration block
The report `_neoout/neo_NeoBootCtrl_Report.txt` prints the block as tables. It has three parts,
each opened and closed by its own 32-bit start and end pattern:

| Part | Evaluated | Typical contents |
|---|---|---|
| 1 | At oscillator frequency, before the PLL runs | Active cores per cluster, clock set, PLL modulation, logic self-test switches, multi-controller mode, reset-pin port set-up |
| 2 | With the error reaction "start the plant software" | Size and addresses of boot control and boot header, boot manager type, reset-loop handling, secure-boot options, customer bootloader start, size and copy |
| 3 | With a configurable error reaction | Next block id and function id, system-chip type and register values, programming and plant-software options, CAN settings for the plant software |

The split follows *when* boot control can afford to fail. Part 1 is read before clocks
are up, so it holds only what is needed to get there. Part 2 describes the layout of
flash itself; the report titles it "evaluation with error reaction plant software", so an
error there starts the plant software instead of the next block. Part 3 is everything a project
may tune; its error reaction is configurable. After the three parts the report says
**536 bytes remain** in the configuration hex.

> [!TIP]
> "Configuration status" words such as `neo_NeoBootCtrl_BuildBootMgr` hold a fixed magic
> value when that part is built and a different one when it is not (for example the
> programming part shows "None"). Reading the report for these words is the quickest way
> to see which optional parts a project uses.

##### Shared reset numbering
Boot control and the application's reset module must agree on reset ids: a reset raised
in the boot stage is reported later by the application. Generation therefore writes
three lists, `neo_NeoBootCtrl_ResetsHw.json`, `…ResetsSb.json` and `…ResetsTraps.json`
(hardware resets, resets of the boot stage, traps). The `neo_Reset` generator reads them
(`NeoResetHWResets`, `NeoResetSBResets`) and turns them into its hardware, boot-stage
and trap tables with 53, 34 and 7 entries (note 05).

##### RAM owned by boot control
The report's memory section lists RAM areas that are "immutable": a 2 KiB fixed area
used only by boot control, per-core TCMs that it clears and leaves non-zero, and a
small TCM area lent to the security module. The application's memory layout must keep
these areas in mind (note 04).

#### 3. Worked Example
Answer "which block runs after boot control?" from the report alone:
1. Find part 3 (the third start pattern in the report).
2. Read `neo_NeoBootCtrl_StartNextBlock`: block id `0x0050` (80).
3. The next line is the function id: `0x000B` (11).
4. In part 2, `neo_NeoBootCtrl_CustBtldrId` is also `0x0050`: the next block is the customer
   bootloader, 256 KiB at an original and a copy location.
5. Function id 11 is the jump-table entry of that block's info table (note 01).

#### 4. Elsewhere

| Approach | Boot code | Settings | Trade-off |
|---|---|---|---|
| Reference package | Prebuilt binary parts per device | Generated config hex with framing patterns | Same tested binary everywhere; settings need a generator |
| Typical open MCU project | Compiled with the application | `#define`s | Simple; every change rebuilds and re-tests boot code |
| Vendor boot ROM headers | In silicon | Boot header fields in flash | Fixed format, few options |
| MCUboot (open source) | Own image | Image header and trailer, TLVs | Well documented; built for update swapping |

**Related**
- [Bootloader and DFU (general)](../../../../02_Software/03_Microcontrollers/10_Bootloader-DFU/README.md)
- [01 Reset vector to boot control](01_reset_vector_to_boot_control.md), [05 Reset reasons](05_reset_reasons.md)
- Package pages: [Infrastructure atlas (NeoBootCtrl)](../../18_Package-Atlas/12_Infrastructure/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
