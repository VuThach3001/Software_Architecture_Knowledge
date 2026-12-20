# SIL / HIL Testing

> ⬜ Optional · Zone: Software · 🔗 Linked to the reference package

## Overview
Running ECU software without the ECU (software-in-the-loop) or against a simulated plant (hardware-in-the-loop).

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ Embedded CI/CD with HIL Testing (YouTube Playlist)](https://youtube.com/playlist?list=PL4cGeWgaBTe1uwiqIAc6fwPzPpvgPZI2J)
- 📝 Articles:
  - [📝 Hardware-in-Loop and Software-in-Loop Testing](https://roboticsknowledgebase.com/wiki/system-design-development/In-Loop-Testing/)
- 🔗 Links:

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- SIL and HIL
- Virtual ECU
- Stubbing the basic software

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | SIL HIL concepts | `01_learning/01_sil_hil_concepts.md` | planned |
| 02 | Virtual ECU and virtual BSW | `01_learning/02_virtual_ecu_and_virtual_bsw.md` | planned |

## In the Reference Package
- `NeoVBsw` provides virtual BSW stubs (`vCan`, `vOS`, `vAdc` and others), `NeoVecuSup` virtual-ECU support and `NeoSIL_Tools` the scripts; a separate SIL toolchain builds it.
- Package pages: [NeoVBsw](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/20_Simulation-Support/), [NeoVecuSup](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/20_Simulation-Support/), [NeoSIL_Tools](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/20_Simulation-Support/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
