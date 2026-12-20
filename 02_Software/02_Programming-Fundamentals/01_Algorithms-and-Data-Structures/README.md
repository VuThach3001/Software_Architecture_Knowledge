# Algorithms and Data Structures

> 🟨 Required · Zone: Software · 🔗 Linked to the reference package

## Overview
The data structures that dominate ECU code: fixed-size queues, lookup tables with interpolation, bit fields and checksums, all statically allocated.

## Learning Resources
- 📘 Books:
  - [📘👶💎 Grokking Algorithms - Aditya Y. Bhargava](https://www.manning.com/books/grokking-algorithms)
  - [📘💎 Introduction to Algorithms - Thomas H. Cormen, Charles E. Leiserson, Ronald L. Rivest and Clifford Stein](http://mitpress.mit.edu/9780262367509/introduction-to-algorithms/)
- 🎞️ Videos:
  - [🎞️ Udemy – Embedded Systems State Machines & Data Structures](https://www.udemy.com/course/embedded-systems-state-machines-data-structures-like-a-pro/)
  - [🎞️ Data Structures - Full Course Using C and C++](https://www.youtube.com/watch?v=B31LgI4Y4DQ)
- 📝 Articles:
- 🔗 Links:
  - [🔗 Collection of various algorithms in mathematics, machine learning, computer science, physics, etc implemented in C for educational purposes](https://github.com/TheAlgorithms/C)
  - [🔗 Data Structures in C](https://www.sanfoundry.com/c-programming-examples-data-structures/)
  - [🔗 Hello Algo](https://www.hello-algo.com/en/)
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_IFXLibrary.pdf` — Libraries (R19-11)
  - `AUTOSAR_SWS_IFLLibrary.pdf` — Libraries (R19-11)
  - `AUTOSAR_SWS_CRCLibrary.pdf` — Libraries (R19-11)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Ring buffers and FIFOs without dynamic memory
- Curves and maps with interpolation
- CRC computation (table-driven and hardware)
- Bit handling

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Queues and ring buffers in BSW | `01_learning/01_queues_and_ring_buffers_in_bsw.md` | planned |
| 02 | Lookup tables curves and maps | `01_learning/02_lookup_tables_curves_and_maps.md` | planned |
| 03 | CRC and checksums | `01_learning/03_crc_and_checksums.md` | planned |

## In the Reference Package
- `NeoPartnMgr` provides a FIFO between partitions.
- Curves and maps are interpolated with the AUTOSAR interpolation libraries in `NeoSrvLibs` (Ifl/Ifx) and the powertrain services in `NeoSrvPT`.
- CRC routines are in `NeoE2EServices` (Crc).
- Package pages: [NeoPartnMgr](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/), [NeoSrvLibs](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/17_AUTOSAR-Libraries/), [NeoSrvPT](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/17_AUTOSAR-Libraries/), [NeoE2EServices](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/17_AUTOSAR-Libraries/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
