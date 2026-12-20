# Standards and Certifications

> ⬜ Optional · Zone: Software · 🔗 Linked to the reference package

## Overview
The standards an engine ECU is built against: ISO 26262, MISRA C, AUTOSAR itself, ISO 14229 (UDS) and OBD regulations.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ Microchip University - An Introduction To The ISA/IEC 62443 Standard](https://mu.microchip.com/an-introduction-to-the-isaiec-62443-standard)
  - [🎞️ Exploring EMC Basics & Standards](https://www.youtube.com/watch?v=duhBkhlH-WY)
  - [🎞️👶 Microchip University - Introduction to Functional Safety](https://mu.microchip.com/introduction-to-functional-safety)
  - [🎞️ Udemy – Functional Safety According to ISO 26262 - Crash Course](https://www.udemy.com/course/iso-26262-crash-course/)
- 📝 Articles:
  - [📝 Intro to Embedded Development: Styles and Standards](https://www.allaboutcircuits.com/technical-articles/embedded-programming-styles-and-standards/)
  - [📝 Safety Standards and Certifications for Embedded Systems Development](https://www.linkedin.com/pulse/safety-standards-certifications-embedded-systems-development/)
  - [📝 A Guide to MISRA C Coding Standards - MISRA C and MISRA C++](https://www.perforce.com/resources/qac/misra-c-cpp)
  - [📝 A Firmware Development Standard by Jack Ganssle](http://www.ganssle.com/fsm.htm)
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_EXP_FunctionalSafetyMeasures.pdf` — Safety (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- ISO 26262 and ASIL
- MISRA C
- AUTOSAR conformance
- ISO 14229 and OBD regulations

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | ISO 26262 overview | `01_learning/01_iso_26262_overview.md` | planned |
| 02 | MISRA c | `01_learning/02_misra_c.md` | planned |
| 03 | Autosar as a standard | `01_learning/03_autosar_as_a_standard.md` | planned |
| 04 | ISO 14229 and OBD regulations | `01_learning/04_iso_14229_and_obd_regulations.md` | planned |

## In the Reference Package
- Safety partitions (QM and ASIL OS applications), the monitoring concept in `NeoMo` and `NeoSftyHw`, UDS and OBD in `NeoComDia` and `NeoDiaBas`.
- Package pages: [NeoMo](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/01_Application-Supervisor/), [NeoSftyHw](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/), [NeoComDia](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/), [NeoDiaBas](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
