---
id: ecu-post-build-n-10-resource-model
title: Resource model
kind: concept
packages: [binaries, logs, NeoTOOLCONF, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "3.6.1.30" }
  code:
    - { package: binaries, path: "_bin/mtp" }
    - { package: logs, path: "_neolog/mtp" }
    - { package: generated_intermediates, path: "_neogen/mtp/e2a" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/ToolConfig/NeoSwVerTools" }
status: reviewed
---

# Cornell Notes

## Topic: Resource model

### Cue Column
- What does AUTOSAR's task "Measure Resources" consume and produce?
- Why is a resource model built from the linked ELF and not from the sources?
- Which two models does the reference package write after the build, in which formats?
- What do 31,765 runnables, 95,431 labels and 607,611 access links describe?
- What does the second model contain besides the ELF, and why does it record the hex checksum?
- How full are RAM, the application code area and the dataset area?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    EXE["ECU executable<br/>ELF"] --> MR["Measure Resources"]
    MAP["Map of the executable"] --> MR
    RES["ECU resources description<br/>memories, cores"] --> MR
    MR --> SWC["SWC implementation<br/>resource consumption"]
    MR --> BSW["BSW module implementation<br/>resource consumption"]
    MR --> CHK["Budgets and checks<br/>memory use, access rules, timing"]
```
*Resources are measured on the linked result and fed back into the descriptions and into budget checks.*

What a function costs in flash, RAM, stack and run time is only known after the link:
inlining, section placement, alignment and dead-code removal change everything the
sources suggest. AUTOSAR's task "Measure Resources" (TR_Methodology 3.6.1.30) therefore
takes the ECU executable and its map, plus the ECU resources description, and writes
the measured consumption back into the implementation descriptions of components and
BSW modules.

A **resource model** goes further: it holds the linked software as a navigable model
— functions, variables, sections, which function reads or writes which variable, which
task runs which process, which memory area each object sits in. Two uses dominate:
- **Budgets**: how full is each memory area, how much headroom is left for the next
  release.
- **Rules**: may a function of one partition touch data of another (freedom from
  interference); are objects in the memory areas the safety concept expects; what does
  the timing look like across cores.

An open format for the second use is **AMALTHEA** of the Eclipse APP4MC project: a model
of software (runnables, labels, accesses), hardware and mapping, used for multicore
timing analysis.

#### 2. In the Reference Package

```mermaid
flowchart TB
    subgraph BUILD["the build, until 15:07:49"]
        ELF["_bin/neobuild/&lt;project&gt;.elf"]
        ADX["final ADX"]
        HEX["final hex"]
    end
    ELF --> E2A["ELF to AMALTHEA<br/>15:09:53 to 15:12:59"]
    E2A --> AM[("_bin/mtp/e2a/&lt;project&gt;.amxmi")]
    AM --> ACC["three access checks<br/>last one 15:18:33"]
    AM --> ALL["allocation check<br/>15:19:29"]
    ELF --> RM["resource analysis<br/>from 15:23"]
    ADX --> RM
    HEX --> RM
    RM --> X[("NeoEcuResModel.xmi")]
    RM --> J[("results JSON in _neolog")]
```
*Two models after the build: an AMALTHEA model for access and allocation checks, and an ECU resource model with a short results summary.*

Neither model is a build action: both are made after the 47 actions. The AMALTHEA model
and its checks come from the project's post-build batch file in
`NeoTOOLCONF/ToolConfig/NeoSwVerTools`, which calls a script of "safeguard" verifications; the
resource model comes from a separate resource-analysis run that started at 15:23 (which
script starts it is not visible in the inputs, to verify).

##### Model 1: ELF to AMALTHEA
`_neolog/mtp/e2a/e2a.log` records the run (185 s):
- 31,765 **runnables** (functions) and 95,431 **labels** (variables) found in the ELF;
  3 symbols ignored (start at 0 with a size), 156 aliases ignored, 699 static symbols
  renamed to make them unique;
- 30,776 functions disassembled and analysed for symbol and pointer accesses; the
  disassembly is kept in `_neogen/mtp/e2a/<project>_disassembly.zip`;
- a task-to-core mapping loaded, component models built for runnables and labels;
- 607,611 of 613,828 access links (who reads or writes what) added; 6,217 ignored and
  listed in a report.

The model is `_bin/mtp/e2a/<project>.amxmi`: a zip of 12.5 MB with one 515 MB XML file.
The safeguard script runs four checks on it, each with selector and constraint files
from `NeoTOOLCONF/ToolConfig/NeoSwVerTools`:
- three **access checks** with different rule sets (named CTA, EcuM and Trap). Only the
  log of the last one survives in `_neolog/mtp/acc/accesscheck.log`: 64,581 constraint
  violations (the previous run's log, kept as `.backup`, reports 32). What each rule set
  checks is in the selector files (to verify);
- one **allocation check**, which also writes a selector trace report.

Each tool writes its Excel report into `_bin/mtp/accessCheck` or `_bin/mtp/all`; the
script then renames it, moves it to `_neolog/mtp/acc` or `_neolog/mtp/all` (which is why the
`_bin/mtp` folders are empty), keeps an `_orig` copy and compares it with a stored
reference report (all but the trap report). Two more checks compare generated MPU reports and two calibration-support
headers with stored references (`_neolog/mtp/sfgd_mpu_chk.txt`: no differences;
`sfgd_neocalsup_chk.txt`: one of the two headers differs from its reference).

##### Model 2: the ECU resource model
`NeoEcuResModel.xmi` in the workspace root is a zip of 8.1 MB holding a 112 MB XMI file. The
resource-analysis tool builds it from four partial models and merges them:

| Part | Built from | Contents (counts in the XMI) |
|---|---|---|
| Architecture | workspace folders and files | 7,518 folders, 7,119 files, 13,006 + 7,341 attributes |
| ELF | ELF, object linker file, relocatable map, final ADX | 11 archives, 9,179 object files, 302,543 sections, 235,075 symbols |
| OS | OS configuration and measurement configuration | 6 OS cores, 177 task-map and 12 OS-application-map entries, 5,492 processes, 9,642 trace functions |
| Hardware and memory | memory layout, flash and EEPROM-emulation reports | 12 cores, 67 memory blocks in 49 categories, 164 resource limits, 345 NV blocks in 4 groups |

It reads the final ADX (1,164,077 elements) for stack usage, maps the RTE's own symbols to
components (128 symbols of `Rte.c` in the MC support data, 101 moved, 27 left over and
listed in `Rte_RemainingSymbolsList.txt` in the workspace root), and **stamps the checksum
of the final hex into the model**, so a model can always be matched to the image it
describes. It then tries to validate the device's resource maxima and to upload the
model to a central database; both need a network service and fail in this copy.

##### The results summary
A results JSON in `_neolog` holds three numbers:

| Area | Used | Total | Use |
|---|---|---|---|
| RAM (all RAM of the device) | 1,109,928 B | 1,817,600 B | 61.07 % |
| Application code area | 6,451,576 B | 9,846,784 B | 65.52 % |
| Dataset area (calibration data) | 3,857,696 B | 6,029,312 B | 63.98 % |

All three are marked "OK". The dataset figure counts the hook reservation as free.

#### 3. Worked Example
**Headroom for the next release.** A new function needs 40 KiB of code, 6 KiB of RAM and
10 KiB of calibration data.
- Code: free = 9,846,784 − 6,451,576 = 3,395,208 B (about 3.2 MiB); 40 KiB is 1.2 % of that.
- RAM: free = 1,817,600 − 1,109,928 = 707,672 B (about 691 KiB); 6 KiB is fine, but RAM is
  split per core and per area, so the free bytes must be in the right partition: the
  allocation report, not the total, answers that.
- Dataset: free = 6,029,312 − 3,857,696 = 2,171,616 B; 10 KiB is fine.

The totals say "yes"; the model says *where*. That is the difference between a map-file
summary and a resource model.

#### 4. Elsewhere

| Need | Reference package | Alternatives |
|---|---|---|
| Timing and access model | ELF to AMALTHEA (`.amxmi`) | Eclipse APP4MC tools on AMALTHEA; Inchron, Timing-Architects style tools (to verify) |
| Memory use per area | resource model + results JSON | linker map + `size`; `bloaty`, `puncover`, map-file analysers |
| Stack use | ADX stack entries | GCC `-fstack-usage` + call graph; static analysers |
| Feedback into descriptions | (not seen in the workspace) | AUTOSAR resource consumption in implementation descriptions (TR_Methodology 3.6.1.30) |

**Related**
- [Final deliverables](09_final_deliverables.md) · [Address calculation](02_address_calculation.md) (the ADX the model reads)
- [Multicore and Variants](../../14_Multicore-and-Variants/README.md) · [OS and Scheduling](../../09_OS-and-Scheduling/README.md) · [Simulation and CI](../../17_Simulation-and-CI/README.md)
- General: [Compilers / GCC](../../../../02_Software/05_Build-System/01_Compilers-GCC/README.md) (map files)

### Summary Section
<!-- Written by me, from memory, after practising. -->
