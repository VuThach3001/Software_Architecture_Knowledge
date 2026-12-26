# RTA-OS (AUTOSAR OS)

> 🟨 Required · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
AUTOSAR OS (OSEK-based) as implemented by a commercial, generator-based kernel: configuration objects, the generated kernel, protection and multicore.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ AUTOSAR Basics | AUTOSAR Tutorial | Architecture | Automotive](https://www.youtube.com/watch?v=7b5BY1IAfwY)
  - [🎞️ Introduction to AUTOSAR](https://www.youtube.com/watch?v=NfZI8wvgZPo)
  - [🎞️ Udemy - Autosar Architecture (Learn from Scratch with Demo)](https://www.udemy.com/course/autosar-architecture/)
- 📝 Articles:
  - [📝 OSEK OS Overview](https://www.autosartoday.com/posts/osek_os_overview)
- 🔗 Links:
  - [🔗 AUTOSAR Standards](https://www.autosar.org/standards)
  - [💎 🔗 OSEK/VDX Operating System Specification 2.2.3](https://www.osek-vdx.org/mirror/os223.pdf)
  - [💎 🔗 OSEK/VDX OIL (OSEK Implementation Language) Specification 2.4.1](https://www.osek-vdx.org/mirror/oil241.pdf)
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_OS.pdf` — SystemServices (R19-11)
  - `AUTOSAR_SRS_OS.pdf` — SystemServices (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- OSEK/AUTOSAR OS and scalability classes
- Tasks, ISRs, resources, events
- Counters, alarms, schedule tables
- OS applications and protection
- Multicore, spinlocks and IOC
- Hooks and error handling
- AUTOSAR OS = OSEK OS (ISO 17356-3) plus restrictions, defined former undefined cases and extensions
- SC1 to SC4: SC2 adds timing protection, SC3 memory protection and OS-Applications, SC4 both; SC3/SC4 need extended status
- Resources use the immediate priority ceiling and work only within one core; spinlocks work across cores
- Schedule tables: expiry points with offsets on one counter; activations before events at each point
- Protection errors end in one ProtectionHook decision; without the hook, ShutdownOS
- The OS reports no errors to Det or Dem; the ErrorHook may

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [OSEK and the AUTOSAR OS standard](01_learning/01_osek_and_autosar_os_standard.md) · [practice](04_practice/01_osek_and_autosar_os_standard.toml) | `01_learning/01_osek_and_autosar_os_standard.md` | reviewed |
| 02 | [Configuration objects of the AUTOSAR OS](01_learning/02_configuration_objects.md) · [practice](04_practice/02_configuration_objects.toml) | `01_learning/02_configuration_objects.md` | reviewed |
| 03 | [The OS generator and the generated kernel](01_learning/03_generator_and_generated_kernel.md) · [practice](04_practice/03_generator_and_generated_kernel.toml) | `01_learning/03_generator_and_generated_kernel.md` | reviewed |
| 04 | [Tasks, ISRs and resources](01_learning/04_tasks_isrs_resources.md) · [practice](04_practice/04_tasks_isrs_resources.toml) | `01_learning/04_tasks_isrs_resources.md` | reviewed |
| 05 | [Counters, alarms and schedule tables](01_learning/05_counters_alarms_schedule_tables.md) · [practice](04_practice/05_counters_alarms_schedule_tables.toml) | `01_learning/05_counters_alarms_schedule_tables.md` | reviewed |
| 06 | [OS-Applications and protection](01_learning/06_os_applications_and_protection.md) · [practice](04_practice/06_os_applications_and_protection.toml) | `01_learning/06_os_applications_and_protection.md` | reviewed |
| 07 | [Multicore and the IOC](01_learning/07_multicore_and_ioc.md) · [practice](04_practice/07_multicore_and_ioc.toml) | `01_learning/07_multicore_and_ioc.md` | reviewed |
| 08 | [Hooks and error handling](01_learning/08_hooks_and_error_handling.md) · [practice](04_practice/08_hooks_and_error_handling.toml) | `01_learning/08_hooks_and_error_handling.md` | reviewed |

## Map
```mermaid
flowchart LR
    N1["OSEK and the AUTOSAR OS standard"] --> N2["Configuration objects of the AUTOSAR OS"]
    N2 --> N3["The OS generator and the generated kernel"]
    N2 --> N4["Tasks, ISRs and resources"]
    N2 --> N5["Counters, alarms and schedule tables"]
    N4 --> N5
    N1 --> N6["OS-Applications and protection"]
    N4 --> N7["Multicore and the IOC"]
    N6 --> N7
    N3 --> N7
    N6 --> N8["Hooks and error handling"]
    N7 --> N8
    classDef std fill:#e6d9ff,stroke:#7d5fb2
    classDef os fill:#e0e0e0,stroke:#666
    classDef run fill:#cfe8ff,stroke:#4a78a8
    class N1,N2,N3 std
    class N4,N5 run
    class N6,N7,N8 os
```
*Start with the standard and its objects, then the run-time objects and time base, then isolation, multicore and the hooks that tie error handling together.*

## In the Reference Package
- `NeoOs` wraps the kernel: `Os` (parameter definitions, error-hook templates), `neo_OsShell` (hooks, mode handling, core start), `neo_OsArSchedExtn` (scheduling extension) and the target port of the OS.
- Configuration in `NeoConf/NeoOs`: one container per task, ISR, resource, OS-Application, counter, alarm and schedule table. The OS tool reads an export with some more counters and alarms for the RTE.
- One OS on 6 cores with basic tasks. Each OS-Application belongs to one core; the RTE uses the IOC between them.
- Counts in the notes belong to one invented training project, the same as in the ECU topic [OS and Scheduling](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/README.md).
- The hook functions are in the OS shell: a template in `NeoOs/neo_OsShell`, the project's copy `neo_OsShell_Hooks_Cfg.c` in `NeoConf/NeoOs/neo_OsShell`.
- The kernel is generated by RTA-OS 12.3.0 in the build's post-processing stage into `_neogen/neobuild/filegroup/{includes,src_files}/corepost` and compiled by the tool into `RTAOS.a`.
- Package pages: [NeoOs](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
