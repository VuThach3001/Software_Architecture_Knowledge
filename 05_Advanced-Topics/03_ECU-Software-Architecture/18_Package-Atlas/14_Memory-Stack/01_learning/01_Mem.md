---
id: atlas-memory-stack-n-01-mem
title: "Mem — the package for data that survives power-off"
kind: package
packages: [Mem, NeoConf, NeoESM, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.1.1" }
    - { release: R19-11, document: SWS_FlashEEPROMEmulation, section: "1, 7.1.3" }
  code:
    - { package: Mem, path: "Mem" }
    - { package: Mem, path: "Mem/Fee/Fee_Prv_FsIf.h" }
    - { package: Mem, path: "Mem/neo_EepAdaptDGS" }
    - { package: Mem, path: "Mem/neo_NvmAdpr/neo_NvmAdpr.c" }
    - { package: Mem, path: "Mem/MemIf" }
    - { package: NeoConf, path: "NeoConf/Mem" }
    - { package: configuration_output, path: "_neoout/NvM_Report.txt" }
    - { package: configuration_output, path: "_neoout/Fee_Prv_Cfg.h" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
status: reviewed
---

# Cornell Notes

## Topic: Mem — the package for data that survives power-off

### Cue Column
- Which folder belongs to which layer of the memory stack?
- Why are there two ways to store a value?
- Which layer decides where a block lies in flash?
- Where does a module declare its NV block?
- Which main functions move a write forward, and who calls them?

### Notes Section

#### 1. Essence
An ECU keeps learned values, fault entries and settings in non-volatile memory. AUTOSAR splits the
work: NvM manages blocks, MemIf selects the device, Fee makes flash look like an EEPROM and
spreads the wear, and Fls programs the flash. Each layer knows only the one below. General topic:
[Memory stack](../../../../../02_Software/19_AUTOSAR/09_Memory-Stack/README.md).

#### 2. In the Reference Package

##### Purpose
`Mem` holds the complete memory stack, from the block service down to the flash driver. It adds
three things to the four AUTOSAR modules: an exchangeable file system under Fee, an adapter for
older functions that still expect an EEPROM, and error reporting for the memory.

##### Position
Cluster *Memory Stack*, layer: services. The package crosses the layers of the standard: NvM is a
service, MemIf and Fee are ECU abstraction, and Fls is a driver. The flash driver is therefore here
and not in `Mcal`.

```mermaid
flowchart TB
    APP["Components and BSW modules"] --> ADP["neo_NvmAdpr"]
    ADP --> NVM["NvM"]
    NVM --> MIF["MemIf"]
    MIF --> FEE["Fee"]
    OLD["Older functions"] --> EEP["neo_EepAdaptDGS"]
    EEP -->|"direct calls"| FEE
    FEE --> FS["File system<br/>neo_FeeFs3"]
    FS --> FLS["Fls"]
    FLS --> DRV["Driver for one<br/>device family"]
    classDef app fill:#cfe8ff,color:#17344d
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef mcal fill:#ffd6d6,color:#512321
    class APP,OLD app
    class ADP,NVM,EEP svc
    class MIF,FEE,FS ecu
    class FLS,DRV mcal
```
*Two paths meet in Fee. For any stored value, ask first whether it came through NvM or through the EEPROM adapter.*

##### Folder tree
| Layer | Module folders | What it is |
|---|---|---|
| Block service | `NvM` | AUTOSAR NvM: blocks, job queue, ReadAll and WriteAll |
| | `neo_NvmAdpr` | Extra: stands in front of the NvM services and adapts them to the phase of the ECU |
| | `neo_EepAdaptDGS` | Extra: EEPROM interface for older functions, with its own block list and queue |
| Memory abstraction | `MemIf` | AUTOSAR MemIf: one interface for all memory devices |
| Flash emulation | `Fee` | AUTOSAR Fee: jobs, users and block configuration |
| File system | `neo_FeeFs3`, `neo_FeeFs2` | Extra: two designs for the layout of the data in flash. The configuration selects one, here `neo_FeeFs3` |
| Flash driver | `Fls` | AUTOSAR Fls: the part that is equal for all devices |
| | `neo_Fls<Device>` folders | Hardware sequences per microcontroller family, one with its own service library |
| | One more driver folder | Extra: driver for an external flash chip on the SPI bus |
| Support | `neo_MemDiag` | Extra: turns failed memory jobs into diagnostic events |
| | `neo_MemBckp` | Extra: optional backup and restore of the stored blocks |
| | `neo_MemLib` | Extra: copy, compare, checksum and timer helpers for the other modules |
| Metadata | `__Mem` | Description of the package, no code |

A folder in the tree is not proof that its code runs. The package serves several products, and
switches in the configuration remove the variants that a project does not use.

##### Files by role
- **NvM:** nearly one C file per service (`NvM_WriteBlock.c`, `NvM_ReadAll.c`). Files named
  `NvM_Job*.c` hold the state machines behind the services.
- **Fee:** `Fee_Prv_FsIf.h` is the switch between Fee and the selected file system. Open it when you
  want to know which function a job really reaches.
- **Adapter names:** `_neoout/NvM_Cfg.h` says which NvM services go through `neo_NvmAdpr`. The public function,
  for example `NvM_WriteBlock`, calls the adapter, and the adapter calls the real service in `NvM`.
- **File system:** one C file per internal layer, for example rows, sections and caches.
- **Fls:** one C file per service in the core. The device folders follow the same split.
- **Generators:** Java classes with FreeMarker templates in most modules. The EEPROM adapter is older
  and uses Perl modules with its own template files.
- **Templates for the project** (`*_Cfg_SchM.h_tpl`): patterns for the lock functions.

##### Configuration and generated output
- **Values:** `NeoConf/Mem/NvM`, `Fee`, `MemIf` and `Fls` hold ARXML values and the lock headers. The
  EEPROM adapter uses XML files instead: a basic one in `NeoConf/Mem/neo_EepAdaptDGS` and more in the folders
  of the modules that own its blocks.
- **Blocks of other modules:** a module that needs an NV block can declare it in a values file in its
  own `NeoConf` folder. Forward steps of other modules create further blocks. The configuration process merges
  all of them before NvM generates. So do not expect the full list in `NeoConf/Mem/NvM`.
- **Output:** `_neoout`. `NvM_Cfg.c` holds the block table, `Fee_Prv_Cfg.h` the switches of Fee and
  the file system, `neo_FeeFs3_Prv_Cfg.c` the block table of the file system, and `Fls_Cfg.c` the
  table of driver functions.
- **Reports:** `NvM_Report.txt`, `Fee_Report.txt`, `Fls_Report.txt`. They are the fastest way to find
  a block and its properties.
- **For the RTE:** `NvM_Cfg_SWCD.arxml` describes the service ports through which components use NvM.

##### Interfaces in and out
- **In:** NvM services from components and BSW modules, EEPROM orders from older functions, init and
  ReadAll at startup, WriteAll at shutdown.
- **Out:** notifications to the owner of a block, events to Dem through `neo_MemDiag`, checksums from
  the CRC library, and flash commands to the hardware.

Fee keeps one job per user, so NvM and the EEPROM adapter can wait at the same time. A breakpoint in
NvM shows only the first of the two.

##### Scheduling
All write work is asynchronous in normal operation. The caller places an order, and main functions in
a background task carry it out step by step: first the EEPROM adapter, then NvM, then MemIf, whose
step also runs Fee and Fls. A background task has no fixed period, so the duration of a write cannot be
read from the configuration. During startup and shutdown the adapters loop until the work is done.

##### AUTOSAR mapping
| AUTOSAR module | In the package |
|---|---|
| NvM | `NvM` |
| MemIf | `MemIf` |
| Fee | `Fee` together with the selected file system |
| Fls | `Fls` together with one `neo_Fls<Device>` |
| None | The adapters, `neo_MemDiag`, `neo_MemBckp`, `neo_MemLib` |

##### Related topics
- [Memory stack in detail](../../../11_Basic-Software/02_Memory-Stack/README.md): blocks, jobs, file system, driver
- [Fault management](../../../11_Basic-Software/09_Fault-Management/README.md): Dem receives the memory events
- [Startup and shutdown](../../../08_Startup-and-Shutdown/README.md): when ReadAll and WriteAll run
- [MCAL package](../../09_MCAL/README.md): the other drivers

#### 4. Elsewhere
Zephyr has a similar split. Its [settings subsystem](https://docs.zephyrproject.org/latest/services/storage/settings/index.html)
stores key-value pairs and leaves the storage to a back end. One back end is
[NVS](https://docs.zephyrproject.org/latest/services/storage/nvs/nvs.html). It appends new data to flash
sectors in a ring, so the erase cycles are spread over the sectors.

### Summary Section
<!-- Written by me, from memory, after practising. -->
