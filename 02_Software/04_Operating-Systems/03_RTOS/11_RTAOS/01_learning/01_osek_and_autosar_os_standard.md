---
id: rtaos-n-01-osek-and-autosar-os-standard
title: OSEK and the AUTOSAR OS standard
kind: concept
packages: [NeoOs, NeoConf, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "1, 4.1, 4.4, 4.6, 7.1, 7.11" }
    - { release: R19-11, document: SRS_OS, section: "4.2" }
  code:
    - { package: NeoOs, path: "NeoOs/Os", symbols: [RTAOSTool_12_3_0.bat, Os_SetupOSTool.bat] }
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsOS, OsNumberOfCores] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/corepost/Os.h", symbols: [NEO_AR_RELEASE_MAJOR_VERSION, DeclareTask] }
status: reviewed
---

# Cornell Notes

## Topic: OSEK and the AUTOSAR OS standard

### Cue Column
- Which five properties does the AUTOSAR OS specification use to classify its own OS?
- Which standard is the AUTOSAR OS built on, and what does "backward compatible" promise?
- Name two OSEK features AUTOSAR restricts, two undefined cases it fixes, and two things it adds.
- What do the four scalability classes add, step by step?
- Why must SC3 and SC4 always run with extended status?
- Where does a project choose the class and the status, and which generated header reflects the choice?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    OSEK["OSEK/VDX OS 2.2.3 = ISO 17356-3"] --> CORE["AUTOSAR OS core (SWS_OS 7.1)"]
    OIL["OIL = ISO 17356-6"] -.->|"replaced by ARXML"| CFG["ECU configuration (SWS_OS 10)"]
    CORE --> R["restrictions"]
    CORE --> U["undefined cases made defined"]
    CORE --> X["extensions: schedule tables, protection, OS-Applications, multicore, IOC"]
    X --> SC["scalability classes SC1 to SC4 (SWS_OS 7.11)"]
    CFG --> SC
    classDef os fill:#e0e0e0,stroke:#666
    classDef std fill:#e6d9ff,stroke:#7d5fb2
    class OSEK,OIL std
    class CORE,R,U,X,SC,CFG os
```
*AUTOSAR OS is OSEK OS with a few rules tightened and a set of new features; the scalability class decides which of the new features a product has.*

**What kind of OS.** SWS_OS chapter 1 places the AUTOSAR OS in one family of operating
systems: it is configured and scaled *statically*, it can be analysed for real-time
behaviour, it schedules by *priority*, it offers *run-time protection* (memory, timing)
and it fits on small controllers without external resources. The requirements document
says the same from the other side: the OS keeps only scheduling and synchronisation,
while communication, memory management or file systems belong to other modules
(SRS_OS 4.2.1). Telematics and infotainment ECUs are expected to keep their own large
OS and to offer the AUTOSAR API through an *OS abstraction layer* (SWS_OS 1, 4.4).
There is no dynamic memory management at all (SWS_OS 4.6.3).

**The base: OSEK.** OSEK/VDX was a joint German and French automotive initiative of
the 1990s; its OS specification, version 2.2.3, became ISO 17356-3 (2005), and its
configuration language OIL became ISO 17356-6 (public history; the exact version match
is to verify; both ISO parts are the references [15] and [16] of SWS_OS 3.2.1). SWS_OS 7.1.1 lists what AUTOSAR takes from
it: fixed-priority scheduling, interrupt handling with interrupts always above tasks,
some protection against wrong use of services, and the start-up and shutdown interfaces
`StartOS`/`StartupHook` and `ShutdownOS`/`ShutdownHook`. The first requirement of the
whole document is that the API stays backward compatible with OSEK OS (SWS_Os_00001,
tracing SRS_Os_00097), so an OSEK application runs unchanged.

Why not just use OSEK? SWS_OS 4.1 names two gaps: OSEK cannot isolate software
components from different suppliers at run time, and it gives too little support for a
safety case that must show faults do not spread.

**Restrictions, fixes and extensions** (SWS_OS 7.1.2):

| Kind | Examples |
|---|---|
| Restriction | Alarm callbacks only in SC1 (SWS_Os_00242); no OSEK COM inside the OS, because RTE or COM always exist; `RES_SCHEDULER` is no longer created automatically but is an ordinary resource; the `DeclareTask`-style macros must exist but do nothing |
| Undefined → defined | `SetRelAlarm` with increment 0 returns `E_OS_VALUE` (SWS_Os_00304); the first `StartOS` never returns (00424); if `ShutdownHook` returns, the OS disables interrupts and loops forever (00425) |
| Extension | Interrupt enable/disable services usable before `StartOS` (00299); an alarm may increment a software counter (00301); absolute alarms can autostart (00476); null pointer arguments give `E_OS_PARAM_POINTER` in extended status (00566) |

**Scalability classes.** Not every ECU needs protection, so SWS_OS 7.11 defines four
classes. Table 4 of the specification shows the features per class; the
reading below is mine, checked column by column in the PDF:

| Feature (section) | SC1 | SC2 | SC3 | SC4 | Hardware needed |
|---|---|---|---|---|---|
| OSEK OS (all conformance classes), counter interface, free-running timer interface, schedule tables, stack monitoring | ✓ | ✓ | ✓ | ✓ | — |
| ProtectionHook (7.8) | | ✓ | ✓ | ✓ | — |
| Timing protection (7.7.2), global-time synchronisation (7.4) | | ✓ | | ✓ | timer with high-priority interrupt; global time source |
| Memory protection (7.7.1), OS-Applications, service protection, trusted functions | | | ✓ | ✓ | MPU (memory protection); privileged and non-privileged modes (trusted functions) |

Table 5 adds minimum counts: at least 2 schedule tables in SC1 and SC3 and 8 in SC2 and
SC4, at least 2 OS-Applications in SC3 and SC4, at least 8 software counters in every
class. SC3 and SC4 must always use **extended status** (SWS_Os_00327): every service
checks its parameters and reports errors, because protection is worthless if a bad
handle can corrupt the kernel. *Standard status* only reports the few errors OSEK
requires and is faster.

> [!NOTE]
> On multicore, OS-Applications exist in every class, because they are the unit that is
> placed on a core (SWS_OS 7.9.3). Note 07 covers this.

#### 2. In the Reference Package
| Fact | Where |
|---|---|
| One container, `OsOS`, holds the global settings: the number of cores (6), the scalability class, the status and the system hooks | `NeoConf/NeoOs/Os/Os_EcucValues.arxml` |
| The generated `Os.h` turns the chosen class and status into macros, so code can ask for them at compile time | `_neogen/neobuild/filegroup/includes/corepost/Os.h` |
| Same header: AUTOSAR release 4.5.0, vendor software major version 12 | version macros at the top of `Os.h` |
| `DeclareTask`, `DeclareResource`, `DeclareAlarm`, `DeclareEvent` exist as empty macros, as SWS_OS 7.1.2.1 asks | `Os.h` |
| The OS tool, RTA-OS, is pinned to version 12.3.0 | `NeoOs/Os/RTAOSTool_12_3_0.bat` |

Release 4.5.0 is the classic-platform release number behind R19-11. The class is a decision of
the project, not of the OS product: the same tool generates a small or a large kernel from the
values in `OsOS`. The package-level picture is in
[OS package tour](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/01_os_package_tour.md)
and [OS configuration values](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md).

#### 3. Worked Example
*Which class does a project need?* Three invented ECUs, none of them the reference package:

| Question | Window-lift module | Climate controller | Steering controller |
|---|---|---|---|
| Software from several suppliers that must not write into each other's data? | no | yes | yes |
| Must the OS stop a task that runs too long? | no | no, run times are shown by analysis | yes |
| Class | SC1 | SC3 | SC4 |

1. The first question decides about memory protection. A yes leaves SC3 and SC4.
2. The second question decides about timing protection. A yes leaves SC2 and SC4.
3. For SC3 and SC4, extended status is then mandatory (SWS_Os_00327), and the hardware needs an
   MPU and two processor modes (Table 4). For SC2 and SC4 it needs a timer whose interrupt has a
   high priority.

A project with a no and a yes, in this order, would take SC2.

#### 4. Elsewhere
| OS | Configured | Scheduling | Protection |
|---|---|---|---|
| OSEK/VDX OS (ISO 17356-3) | Static, in OIL | Fixed priority, conformance classes BCC1 to ECC2 | Extended-status checks only |
| AUTOSAR Classic OS | Static, in ARXML | Fixed priority per core | Scalable: none (SC1) to memory and timing (SC4) |
| FreeRTOS | `FreeRTOSConfig.h` plus run-time creation of tasks | Fixed priority, optional time slicing | Optional MPU port |
| AUTOSAR Adaptive | Processes on a POSIX OS (PSE51 profile, to verify) | Whatever the POSIX OS offers | MMU and processes |

The classic OS sits where OSEK left off: same API and static model, plus the isolation
that multi-supplier ECUs need.

**Related**
- [02 Configuration objects](02_configuration_objects.md) · [04 Tasks, ISRs and resources](04_tasks_isrs_resources.md) · [06 OS-Applications and protection](06_os_applications_and_protection.md)
- General RTOS ideas: [RTOS basics](../../01_RTOS-Basics/README.md) · [OS fundamentals](../../../01_OS-Fundamentals/README.md)
- Specific side: [NeoOs package page](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/01_learning/07_NeoOs.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
