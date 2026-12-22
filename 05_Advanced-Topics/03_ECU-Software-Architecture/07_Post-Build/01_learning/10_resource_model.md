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
- Why can a new function not fit although the usage total shows enough free RAM?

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
    AM --> ACC["access checks"]
    AM --> ALL["allocation check"]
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
The script then checks the model against rules. The rules are in selector and constraint files
in `NeoTOOLCONF/ToolConfig/NeoSwVerTools`:
- an **access check** follows the access links. A selector describes a group of
  functions or variables, and a constraint denies one group the access to another. The check
  can run several times with different rule sets;
- an **allocation check** looks at the place of each object: is it in a memory area that its
  owner and its use allow?

Each check writes an Excel report. The script moves the reports to `_neolog/mtp`, which is why
the check folders under `_bin/mtp` are empty. It can also compare a report with a stored
reference, so that a reviewer only reads what is new. The same comparison with a reference is
used for some generated files.

A report of such a tool is not a verdict. A rule can be too strict, a selector can hit too many
functions, and a pointer access can be resolved wrongly. Somebody who knows the design must
judge each new entry. This note does not describe the rules or the results of this package.

##### Model 2: the ECU resource model
`NeoEcuResModel.xmi` in the workspace root is a zip of 8.1 MB holding a 112 MB XMI file. The
resource-analysis tool builds it from four partial models and merges them:

| Part | Built from | Contents (counts in the XMI) |
|---|---|---|
| Architecture | workspace folders and files | 7,518 folders, 7,119 files, 13,006 + 7,341 attributes |
| ELF | ELF, object linker file, relocatable map, final ADX | 11 archives, 9,179 object files, 302,543 sections, 235,075 symbols |
| OS | OS configuration and measurement configuration | 6 OS cores, 177 task-map and 12 OS-application-map entries, 5,492 processes, 9,642 trace functions |
| Hardware and memory | memory layout, flash and EEPROM-emulation reports | cores, memory blocks with their categories, resource limits, NV blocks in groups |

It reads the final ADX (1,164,077 elements) for stack usage, maps the RTE's own symbols to
components (128 symbols of `Rte.c` in the MC support data, 101 moved, 27 left over and
listed in `Rte_RemainingSymbolsList.txt` in the workspace root), and **stamps the checksum
of the final hex into the model**, so a model can always be matched to the image it
describes. It then tries to validate the device's resource maxima and to upload the
model to a central database; both need a network service and fail in this copy.

##### The results summary
A results JSON in `_neolog` holds three areas: the RAM of the device, the application code area
and the dataset area with the calibration data. For each area it gives the used bytes, the
total, the use in percent and a status. A build server can read this short file without
opening the model.

#### 3. Worked Example
**Headroom for the next release.** All numbers are invented. A new function needs 40 KiB of
code, 6 KiB of RAM and 10 KiB of calibration data. The summary says:

| Area | Used | Total | Use | Free |
|---|---:|---:|---:|---:|
| RAM | 1,200,000 B | 2,000,000 B | 60 % | 800,000 B |
| Application code area | 6,000,000 B | 10,000,000 B | 60 % | 4,000,000 B |
| Dataset area | 2,000,000 B | 4,000,000 B | 50 % | 2,000,000 B |

- Code: 40 KiB = 40,960 B, about 1.0 % of the free bytes. Dataset: 10,240 B, about 0.5 %.
- RAM: 6 KiB = 6,144 B, about 0.8 % of the free bytes. But RAM is split per core and per area.
  The function runs on core 1 and needs fast local RAM. The model shows:

| RAM area | Free |
|---|---:|
| Local RAM of core 0 | 60,000 B |
| Local RAM of core 1 | 4,000 B |
| Shared RAM | 736,000 B |

Together this is the 800,000 B of the summary. Still, the function does not
fit: core 1 has 4,000 B left, and 6,144 B are needed. The team can move other data out of the local
RAM of core 1, or place a part of the new data in shared RAM and accept slower accesses. The
access links of model 1 help with this choice: they show which functions use each variable.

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
