---
id: atlas-software-and-tool-configuration-n-03-neocellcy
title: "NeoCELLCY — a small supplement to the element library"
kind: package
packages: [NeoCELLCY, NeoCEL, NeoCELPrj, NeoBswLib]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "5.5.1" }
  code:
    - { package: NeoCELLCY, path: "NeoCELLCY" }
    - { package: NeoCELLCY, path: "NeoCELLCY/NeoCELLCY_Hdr/neoptcel_locking.h" }
status: reviewed
---

# Cornell Notes

## Topic: NeoCELLCY — a small supplement to the element library

### Cue Column
- Which two unrelated things does this package hold?
- An old component calls a lock with an unknown name. Where is this name defined?
- Why should new code not use this header?
- What does a diagnostic tester need to show a test result as a physical value?

### Notes Section

#### 1. Essence
Large code bases keep **compatibility layers**. When a service gets a new name, old callers continue with the old one, and a small
header maps the old name to the new service. This saves many changes, but a reader needs one more step to find the real code.
General topic for the service behind this example:
[Timing and Multicore](../../../../../02_Software/19_AUTOSAR/18_Timing-and-Multicore/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoCELLCY` is the smallest package of the element library family. It supplies two things that the larger packages do not
have: conversions for diagnosis test results, and a header with older names for locks.

##### Position
Cluster *Software and Tool Configuration*. It stands beside `NeoCEL` and `NeoCELPrj`. It is delivered as a package of its own.

```mermaid
flowchart LR
  C["Older component"] --> H["Common header of<br/>NeoCELPrj"]
  H --> L["neoptcel_locking.h<br/>in NeoCELLCY"]
  L --> B["neo_BswSrv in<br/>NeoBswLib"]
  D["Conversion data for<br/>test results"] --> G["Diagnosis<br/>generators"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef cfg fill:#fff3b0,color:#3a3000
  classDef srv fill:#e6d9ff,color:#302448
  classDef oth fill:#e0e0e0,color:#222222
  class C app
  class L,D cfg
  class B srv
  class H,G oth
```
*Two parts without a connection to each other: a header for C code (top) and a data file for generators (bottom).*

##### Folder tree
| Folder | Content | Reader |
|---|---|---|
| `NeoCELLCY_Hdr` | One header, `neoptcel_locking.h` | The compiler |
| A folder for test results | One configuration data file | Tools of the diagnosis system |

##### Files by role
- **Header with older lock names.** It maps the names to the common lock of `neo_BswSrv`. Take care: some old names speak of
  interrupts only, but on a chip with several cores they take a lock that all cores share. The header has no lock of its own. It also
  holds macros that define a lock variable in the right memory section.
- **Conversion data for test results.** Each entry connects an internal conversion with the identifier that a diagnostic
  tester knows. It adds a factor, an offset and a short description. With it, a tester can show a stored test result as a physical value.
- **Component description.** A short NeoParVar file that announces the data file to the build.

##### Configuration and generated output
There are no project values in `NeoConf` for this package. The data file is an input for tools. It produces no C file of its own in `_neoout`.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | Common header of `NeoCELPrj` | Includes the lock header. So nearly every older component gets it without knowing |
| Out | `NeoBswLib` | The real lock services |
| Out, at build time | Diagnosis system | The conversion data |

A component does not include the lock header directly. If you search for its users, search for the lock names, not for the
name of the header.

> [!TIP]
> Use the lock services of `NeoBswLib` in new platform code, or an exclusive area of the RTE in an AUTOSAR component. Keep the old names
> only where they already exist.

##### Scheduling
Does not apply. The macros run in the code of the caller.

##### AUTOSAR mapping
| Content | AUTOSAR counterpart |
|---|---|
| Lock names | Exclusive areas of the RTE and of the BSW scheduler |
| Conversion data | Related to a CompuMethod (TPS_SoftwareComponentTemplate 5.5.1), but in a format of its own |

##### Related topics
- [NeoCEL](02_NeoCEL.md): table of the four packages with a similar name
- [NeoCELPrj](04_NeoCELPrj.md): the header chain that leads to the lock names
- [Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md): fault checks and test results
- [Multicore and Variants](../../../14_Multicore-and-Variants/README.md): which lock protects against which core

#### 4. Elsewhere
Open real-time kernels do the same: after a function is renamed, a compatibility header keeps the old name for some releases.

### Summary Section
<!-- Written by me, from memory, after practising. -->
