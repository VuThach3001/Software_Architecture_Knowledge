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

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Osek and autosar OS standard | `01_learning/01_osek_and_autosar_os_standard.md` | planned |
| 02 | Configuration objects | `01_learning/02_configuration_objects.md` | planned |
| 03 | Generator and generated kernel | `01_learning/03_generator_and_generated_kernel.md` | planned |
| 04 | Tasks ISRS resources | `01_learning/04_tasks_isrs_resources.md` | planned |
| 05 | Counters alarms schedule tables | `01_learning/05_counters_alarms_schedule_tables.md` | planned |
| 06 | OS applications and protection | `01_learning/06_os_applications_and_protection.md` | planned |
| 07 | Multicore and IOC | `01_learning/07_multicore_and_ioc.md` | planned |
| 08 | Hooks and error handling | `01_learning/08_hooks_and_error_handling.md` | planned |

## In the Reference Package
- `NeoOs` wraps the kernel: `Os` (parameter definitions, error-hook templates), `neo_OsShell` (hooks, mode handling, core start), `neo_OsArSchedExtn` (scheduling extension), a Cortex-R52 target port.
- Configuration in `NeoConf/NeoOs`: about 97 tasks, 80 ISRs, 14 resources, 12 OS applications, 6 counters, 3 schedule tables.
- The kernel is generated in the build's post-processing stage into `_neogen/neobuild/filegroup/{includes,src_files}/corepost`.
- Package pages: [NeoOs](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
