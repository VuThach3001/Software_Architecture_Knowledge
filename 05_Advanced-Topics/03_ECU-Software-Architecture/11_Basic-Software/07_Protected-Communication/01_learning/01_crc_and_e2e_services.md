---
id: ecu-bsw-protected-communication-n-01-crc-and-e2e-services
title: CRC and E2E services
kind: concept
packages: [NeoE2EServices, NeoConf, configuration_output, generated_intermediates, binaries]
sources:
  spec:
    - { release: R19-11, document: SWS_CRCLibrary, section: "8.3, 10.2.2" }
    - { release: R19-11, document: SWS_E2ELibrary, section: "5.1.1, 5.1.2" }
  code:
    - { package: NeoE2EServices, path: "NeoE2EServices/Crc" }
    - { package: NeoE2EServices, path: "NeoE2EServices/E2E" }
    - { package: NeoConf, path: "NeoConf/NeoBswLib/neo_MemLay/neo_MemLay_Cfg_Relocation_LoCoMo.h" }
    - { package: configuration_output, path: "_neoout/Crc.c" }
    - { package: configuration_output, path: "_neoout/Crc_Cfg.c" }
    - { package: configuration_output, path: "_neoout/Crc_Cfg.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/armemmap/Crc_MemMap.h" }
    - { package: binaries, path: "_bin/neobuild/filegroup/interfaces/relocatable.map" }
status: reviewed
---

# Cornell Notes

## Topic: CRC and E2E services

### Cue Column
- Where is the C code of the CRC library before the build runs?
- Which two settings decide whether a CRC routine exists and how it computes?
- Why can a routine be in the image although no other code calls it?
- Who has the last word on the flash block of a function?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Values<br/>which routine, which method"] --> B["Validator<br/>is the choice allowed?"]
  B --> C["Templates<br/>write Crc.c and Crc_Cfg.c"]
  C --> D["Compiler<br/>one object per file"]
  D --> E["Archive"]
  E --> F["Linker<br/>takes the needed objects"]
  classDef cfg fill:#e0e0e0,color:#222222
  classDef svc fill:#e6d9ff,color:#302448
  class A,B,D,E,F cfg
  class C svc
```
*The library exists as templates. The C code appears only during the build.*

A CRC is a check number over a block of data. End-to-end protection (E2E) adds a counter and a data
ID, so that a receiver also notices lost, repeated or misrouted messages. The E2E library
uses the CRC library for its check number. The theory, the parameters of each CRC and its callers are in
[End-to-end protection](../../../../../02_Software/19_AUTOSAR/15_End-to-End-Protection/README.md).

This note follows the two libraries through the build, from a configuration value to a flash block.

#### 2. In the Reference Package

##### Package tour

`NeoE2EServices` has four modules. None of them contains a ready C source file.

| Module | Task | Main output in `_neoout` |
|---|---|---|
| `Crc` | CRC routines | `Crc.c`, `Crc_Cfg.c` |
| `E2E` | Protect and check functions per profile, state machine | `E2E.c`, `E2E_Pxx.c`, `E2E_SM.c` |
| `E2EXf` | Transformer for the RTE | `E2EXf.c`, `E2EXf_Lcfg.c` |
| `neo_E2EProtnWrpr` | Configured wrapper around the library | `neo_E2EWP.c`, `neo_E2EWP_Pxx.c` |

The last two are the subject of [note 02](02_e2e_transformer_and_wrapper.md). All four folders follow the
same pattern:

| File in `NeoE2EServices/Crc` | Role |
|---|---|
| `Crc_NEOBAM.arxml` | Build action manifest: announces the validate and generate steps |
| `Crc_EcucParamDef_confrules.arxml` | Which parameters exist, with defaults |
| `Crc_Validate.oaw`, `Crc_Validator.chk` | Workflow and rules of the validator |
| `Crc_Generate.oaw` | Workflow that expands five templates |
| `Crc_c.xpt`, `Crc_h.xpt`, `Crc_Cfg_c.xpt`, … | The templates, one per output file |
| `Crc_Utilities.ext` | Helper functions for templates and rules |
| Private headers | Hand-written access to hardware CRC units, one per device family |

##### How a CRC routine is chosen

Each routine has two parameters: an on/off switch and a method. The standard allows the methods
*table*, *runtime* and *hardware*, with *table* as the default. In this package, CRC-64 has no hardware method.

1. **The validator** stops the build if a routine is on but has no method. It also rejects the
   hardware method when the configured device does not support it for this CRC width.
2. **The template** `Crc_c.xpt` holds one macro for a CRC function. It expands the macro once
   for each routine that is on. Width, shift direction and method are macro arguments.
3. **Inside the macro**, the method selects one of three bodies:

| Method | Generated body | Cost |
|---|---|---|
| Table | One table lookup per byte | 256 constants |
| Runtime | A loop over the eight bits of each byte | Run time |
| Hardware | One call into the header of the device family | Needs the CRC unit |

So the generated file has no `#if` for the method. The other bodies were never written.

The values of a project are in `NeoConf/NeoE2EServices/Crc`. A value in such a file can sit under a
**variation point**: it counts only if a condition on a system constant is true. Otherwise the
generated `Crc_Cfg.h` shows the default of the parameter. So check the condition before you believe the value.

##### The E2E library

The E2E module works the same way. As the standard requires, each profile gets its own source file, and the
state machine gets one too.

##### The linker takes object files

The compiled files go into an archive. The linker takes a member only when something refers to it. The unit
of this choice is the **object file**, not the function:

| Generated file | Content | What one reference brings into the image |
|---|---|---|
| `Crc.c` | All CRC routines that are switched on, and the version function | All of them |
| `Crc_Cfg.c` | All lookup tables | All tables |
| `E2E_Pxx.c` | The functions of one profile | This profile only |
| `neo_E2EWP_Pxx.c` | Data of the wrapper for one profile | The wrapper data of this profile |

So a CRC routine can be in the image although nobody calls it: it shares the object file with a used one. An
E2E profile without a reference stays out, because it has a file of its own.

A linker can also remove unused sections, but only on request (part 4).
The standard wants a CRC library to be built in such a way that only the used parts are linked (8.3). One file
per routine is one way to get there.

##### Where the routines are placed

Every function and table gets its own linker section. `Crc_MemMap.h` assigns it to a partition, and a shared
header turns this into a section name with a flash block.

A second input makes the final choice. The list `neo_MemLay_Cfg_Relocation_LoCoMo.h` names single functions and
tables and assigns each one to a block and its partition. A layout tool writes the list from access counts and
sizes, and it is stored with the project configuration. See
[From the memory layout to the linker file](../../../06_Compiler-and-Linker/01_learning/06_memory_layout_inventory_to_linker_file.md).

So a function and its table can end in different blocks. Only the map file shows the final place.

#### 3. Worked Example

Take an **invented** project. It switches on CRC-8, CRC-16 and CRC-32, all with the table method. Only the
CRC-32 routine has a caller. The flash has a block A and a block B. Follow this routine
from its setting to its block.

![Four build steps for the CRC-32 routine: the setting CRC_32_TABLE, the generated lookup loop with 256 table values, one section each for function and table, and two different flash blocks after linking.](assets/01_crc_and_e2e_services-routine-journey.svg)
*Configuration decides what exists. The linker input decides where it lives. The blocks are invented.*

1. **Configure.** The routine is on, and its method is `CRC_32_TABLE`.
2. **Validate.** A method is present, and it is not the hardware method. The rules pass.
3. **Generate.** The template cuts the word `TABLE` out of the value and writes the lookup loop to `Crc.c`.
   `Crc_Cfg.c` gets a table of 256 × 4 = **1,024 bytes**.
4. **Compile.** Function and table land in two objects, each in its own section. Both sections ask for block A.
5. **Link.** The relocation list names only the function, which moves to block B. The table stays in block A.

**What does the whole library cost?** The code sizes are invented.

| Part | Code bytes | Table bytes |
|---|---|---|
| Version function | 16 | – |
| CRC-8 | 48 | 256 × 1 = 256 |
| CRC-16 | 72 | 256 × 2 = 512 |
| CRC-32 | 80 | 256 × 4 = 1,024 |
| **Sum** | **216** | **1,792** |

Together this is 2,008 bytes. The two routines without a caller cost 48 + 72 = 120 bytes of code and
256 + 512 = 768 bytes of tables. That is **888 of 2,008 bytes**, or 44 %. Switching them off in the
configuration removes them. First search the sources for other users, because a file that is not linked
today can still refer to a routine.

#### 4. Elsewhere

- **One function per object file:** classic C libraries split their sources this way. The linker then
  leaves unused functions out without any special option.
- **Section garbage collection:** with GCC, `-ffunction-sections` and `--gc-sections` remove unused functions
  even when they share an object file.
- **Delivered source with `#if`:** many libraries ship one C file and switch parts off with macros. You can
  read the code without a build, but you must evaluate the macros yourself.

**Related**
- [02 · E2E transformer and wrapper](02_e2e_transformer_and_wrapper.md)
- [Generators and templates](../../../03_Configuration-Process/01_learning/06_generators_and_templates.md)
- [Section naming](../../../06_Compiler-and-Linker/01_learning/08_section_naming_core_partition_init_class.md)
- [Reading the map file](../../../06_Compiler-and-Linker/01_learning/10_reading_the_map_file.md)
- [End-to-end protection](../../../../../02_Software/19_AUTOSAR/15_End-to-End-Protection/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
