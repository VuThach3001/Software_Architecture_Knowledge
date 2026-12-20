# Computer Architecture

> 🟨 Required · Zone: Hardware · 🔗 Linked to the reference package

## Overview
How a processor executes code: pipeline, memory hierarchy, buses, privilege levels and protection. The reference package runs on a six-core Arm Cortex-R52 automotive microcontroller, so this topic is the hardware model behind its startup code, memory layout and OS configuration.

## Learning Resources
- 📘 Books:
  - [📘👶💎 Computer Organization and Design: ARM Edition - David A. Patterson, John L. Hennessy](https://a.co/d/8YPUXG7)
  - [📘👶💎 Digital Design and Computer Architecture: ARM Edition - Sarah Harris, David Harris](https://a.co/d/4otoVvI)
  - [📘👶💎 Digital Design and Computer Architecture: RISC-V Edition - Sarah Harris, David Harris](https://a.co/d/61l7Jtb)
  - [📘👶 The Elements of Computing Systems - Noam Nisan, Shimon Schocken](https://a.co/d/cX6jkLl)
  - [📘 Computer Organization and Embedded Systems - Carl Hamacher, Zvonko Vranesic, Safwat Zaky, Naraig Manjikian](https://a.co/d/2lt4Svf)
  - [📘 Embedded Systems Architecture - Tammy Noergaard](https://www.oreilly.com/library/view/embedded-systems-architecture/9780123821966/)
  - [📘 Embedded Systems Architecture - Daniele Lacamera](https://www.packtpub.com/product/embedded-systems-architecture-second-edition/9781803239545)
  - [📘 The Definitive Guide to ARM® Cortex®-M0 and Cortex-M0+ Processors - Joseph Yiu](https://www.oreilly.com/library/view/the-definitive-guide/9780128032787/)
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Arm Cortex-R52: Thumb-2 instruction set, single-precision FPU
- Multi-core clusters and core-local memories
- Memory map: flash, RAM, tightly coupled memory, peripherals
- Caches and the memory protection unit (MPU)
- Exception levels, modes and the interrupt controller
- Hardware security module (HSM) as a separate core

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Cortex r multicore basics | `01_learning/01_cortex_r_multicore_basics.md` | planned |
| 02 | Memory protection unit | `01_learning/02_memory_protection_unit.md` | planned |
| 03 | Exception levels and modes | `01_learning/03_exception_levels_and_modes.md` | planned |
| 04 | Caches and tightly coupled memory | `01_learning/04_caches_and_tightly_coupled_memory.md` | planned |
| 05 | Hardware security module core | `01_learning/05_hardware_security_module_core.md` | planned |

## In the Reference Package
- Target: six Cortex-R52 cores in three clusters plus a Cortex-M4 co-core; the OS target port is in `NeoOs` and the MCU drivers in `Mcal`.
- Memory regions (code and data-set flash, overlay RAM, cluster RAM, per-core TCM, system RAM) come from the memory-layout inventory in `NeoConf/NeoBswLib/neo_MemLay`.
- Per-core entry code in `NeoBswLib/neo_Main` switches the exception level, sets up the MPU and runs early memory tests.
- HSM firmware is delivered as a separate hex in the configuration output; its driver is in `NeoSecuMgr`.
- Package pages: [Mcal](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/09_MCAL/), [NeoBswLib](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/), [NeoOs](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/), [NeoSftyHw](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/), [NeoSecuMgr](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
