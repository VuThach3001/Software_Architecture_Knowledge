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
    - { package: NeoBswLib, path: "NeoBswLib/neo_Reset" }
status: reviewed
---

# Cornell Notes

## Topic: Boot control blocks

### Cue Column
- Why does the boot control package contain Java and hex templates, but no C files?
- Which outputs does the generation of boot control write, and which one holds the project's settings?
- What are the start and end patterns around a settings block for?
- Which errors does a pattern not find, and what finds them?
- How does boot control share the reset numbering with the application?
- Why should you read the report and not the hex file?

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
    H1["Code parts as hex"]
    H6["Configuration as hex"]
    H7["Epilogue as hex"]
    R["Report.txt"]
    RJ["Reset lists as JSON"]
  end
  V --> J
  T --> J
  D --> J
  J --> H1 & H6 & H7 & R & RJ
  RJ --> RR["neo_Reset generator"]
  classDef boot fill:#fff3b0
  class J,T,D,V,H1,H6,H7,R,RJ boot
```
*The package turns device templates plus project values into hex parts; only the configuration part holds project settings, and the reset lists flow on to `neo_Reset`.*

##### Purpose
`NeoBootCtrl` (one module, `neo_NeoBootCtrl`) builds the first software stage of
the ECU. It contains no C source at all: Java classes (configuration
readers, a hex generator, a linker for the parts, a memory manager, a report writer), a
set of `*.hxt` hex templates per supported device, device description JSON files and
FreeMarker templates (three headers, the report and a hex copy script).

##### The hex parts
Generation writes several hex files to `_neoout`. The main ones are:

| File | Role |
|---|---|
| `neo_NeoBootCtrl_HwBase.hex` | Hardware base code: clocks, cores, RAM |
| `neo_NeoBootCtrl_BootMgr.hex` | Boot manager: chooses the next block |
| `neo_NeoBootCtrl_SysChip.hex` | Set-up of the system basis chip |
| `neo_NeoBootCtrl_Epilogue.hex` | Block end record for the memory layout |
| `neo_NeoBootCtrl_Cfg.hex` | Project configuration block |

More code parts exist for optional functions. Each code part is copied from the template
for the selected device. The configuration hex is different: it is computed from the
project's values.

This split is the point of the design. The code parts are not compiled per project: they are copied
from the templates. What a project decides itself sits in the configuration. Two projects can still
differ in the code parts, for example if they use other optional functions or another package version.

##### The configuration block
What does a project set? The values cover four areas:

| Area | Examples of questions |
|---|---|
| Start of the hardware | Which clock setting, which cores? |
| Memory layout | Where do boot control and the next image live? |
| Hand-over | Which block runs next, and through which entry (note 01)? |
| Devices | Which system basis chip is fitted, and how is it set up? |

A settings block like this raises two design questions. *When* can the boot code read it?
Some values are needed before the clocks run at full speed, others only much later. And
*what* happens if the block is not valid? A boot stage cannot ask anybody, so the answer
must be fixed in advance. How this package answers the second question is left out here on
purpose.

> [!TIP]
> Do not start with the hex file. Generation also writes
> `_neoout/neo_NeoBootCtrl_Report.txt`, which prints the same settings as readable tables.
> Compare the reports of two builds to see which setting has changed.

##### Shared reset numbering
Boot control and the application's reset module must agree on reset ids: a reset raised
in the boot stage is reported later by the application. Generation therefore writes
three lists as JSON files: hardware resets, resets of the boot stage, and traps. The
`neo_Reset` generator reads them and builds its tables from them (note 05). So nobody
maintains the same list twice.

##### RAM that boot control needs
Boot control runs before the application, but in the same RAM. The report has a memory
section that lists the areas it uses. The memory layout of the application must keep them
in mind, and the application initialises its own RAM before the first use (note 04).

#### 3. Worked Example
A boot stage reads a small settings block. **Layout and all values are invented.**

| Field | Size | Content |
|---|---|---|
| Start pattern | 4 bytes | fixed value |
| Version | 2 bytes | 3 |
| Length | 2 bytes | 24 |
| Settings | 24 bytes | the project's values |
| Checksum | 4 bytes | computed over the settings |
| End pattern | 4 bytes | fixed value |

The block takes 4 + 2 + 2 + 24 + 4 + 4 = 40 bytes. The flash area reserved for it has 128
bytes, so 88 bytes stay free for later versions.

Which field finds which error?

| Situation | Start pattern | Checksum | End pattern |
|---|---|---|---|
| Flash was erased, nothing written | **wrong** | not read | not read |
| Programming stopped after 20 bytes | right | **wrong** | **wrong** |
| One bit of a setting has changed | right | **wrong** | right |
| Older layout, version 2 | right | right | right |

Take the third row with a toy checksum, the sum of the bytes modulo 256. Four settings 10,
20, 30 and 40 give 100. One bit changes and 20 becomes 28. The sum is now 108, so the
error is found. The two patterns alone would not have seen it.

The last row shows a different problem. The block is complete and correct, but the boot
code expects version 3. Only the version field can tell. A frame proves that a block is
complete; it does not prove that both sides mean the same thing.

#### 4. Elsewhere

| Approach | Boot code | Settings | Trade-off |
|---|---|---|---|
| Reference package | Prebuilt binary parts per device | Generated config hex, separate from the code | Same tested binary everywhere; settings need a generator |
| Typical open MCU project | Compiled with the application | `#define`s | Simple; every change rebuilds and re-tests boot code |
| Vendor boot ROM headers | In silicon | Boot header fields in flash | Fixed format, few options |
| MCUboot (open source) | Own image | Image header and trailer, TLVs | Well documented; built for update swapping |

**Related**
- [Bootloader and DFU (general)](../../../../02_Software/03_Microcontrollers/10_Bootloader-DFU/README.md)
- [01 Reset vector to boot control](01_reset_vector_to_boot_control.md), [05 Reset reasons](05_reset_reasons.md)
- Package pages: [Infrastructure atlas (NeoBootCtrl)](../../18_Package-Atlas/12_Infrastructure/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
