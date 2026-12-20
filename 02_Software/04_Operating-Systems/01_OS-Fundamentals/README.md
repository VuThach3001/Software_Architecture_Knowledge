# OS Fundamentals

> 🟧 Recommended · Zone: Software · 🔗 Linked to the reference package

## Overview
Tasks, scheduling, preemption and priority inversion, and why automotive ECUs use static, fully configured operating systems.

## Learning Resources
- 📘 Books:
  - [📘👶 The little book about OS development](https://littleosbook.github.io/)
  - [📘👶 Operating Systems: From 0 to 1](https://github.com/tuhdo/os01/blob/master/Operating_Systems_From_0_to_1.pdf)
  - [📘💎 Operating Systems: Three Easy Pieces -  Remzi H Arpaci-Dusseau, Andrea C Arpaci-Dusseau](https://pages.cs.wisc.edu/~remzi/OSTEP/)
  - [📘💎 Modern Operating Systems - Andrew S. Tanenbaum, Herbert Bos](https://www.pearson.com/en-us/subject-catalog/p/modern-operating-systems/P200000003295)
- 🎞️ Videos:
- 📝 Articles:
  - [📝👶 Putting the “You” in CPU](https://cpu.land/)
  - [📝👶 Operating System in 1,000 Lines](https://operating-system-in-1000-lines.vercel.app/en/)
  - [📝 Porting Mac OS X to the Nintendo Wii](https://bryankeller.github.io/2026/04/08/porting-mac-os-x-nintendo-wii.html)
- 🔗 Links:
  - [🔗 An operating system](https://github.com/roscopeco/anos)
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_OS.pdf` — SystemServices (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Processes, tasks and threads
- Scheduling and preemption
- Priority inversion and priority ceiling
- Static versus dynamic operating systems

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Tasks scheduling and preemption | `01_learning/01_tasks_scheduling_and_preemption.md` | planned |
| 02 | Priority inversion and ceiling | `01_learning/02_priority_inversion_and_ceiling.md` | planned |
| 03 | Static vs dynamic OS | `01_learning/03_static_vs_dynamic_os.md` | planned |

## In the Reference Package
- The reference package runs about a hundred statically configured tasks on six cores; see `03_RTOS/11_RTAOS` and the OS and scheduling unit of the ECU architecture.
- Package pages: [NeoOs](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
