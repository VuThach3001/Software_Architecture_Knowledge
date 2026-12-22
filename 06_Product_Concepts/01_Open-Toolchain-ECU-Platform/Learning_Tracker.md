# Open-Toolchain ECU Platform — Learning & Practice Tracker

> A tracker for the knowledge and hands-on skills required to build the platform.
>
> **Importance scale (simplified Bloom's Taxonomy):**
>
> - **L1 — Know**: Recognize and recall concepts, terminology, APIs.
> - **L2 — Understand**: Explain principles, read code fluently, draw diagrams.
> - **L3 — Apply**: Write working code/demos on real hardware independently.
> - **L4 — Master**: Optimize, debug deeply, integrate across subsystems, production-ready.
>
> **Status:** ☐ Not started • ◐ In progress • ☑ Done

---

## 1. Architecture

| # | Topic | Level | Status | Notes |
|---|-------|:-----:|:------:|-------|
| 1 | Layered architecture and module groups | **L4** | ☐ | `02_Software/19_AUTOSAR/01_Layered-Architecture` |
| 2 | Software components, ports, runnables | **L4** | ☐ | `02_Software/19_AUTOSAR/03_Software-Components-and-VFB` |
| 3 | RTE generation and task mapping | **L3** | ☐ | `02_Software/19_AUTOSAR/04_RTE`, note 04 here |
| 4 | BSW configuration classes | **L3** | ☐ | `02_Software/19_AUTOSAR/05_BSW-General` |

---

## 2. Toolchain

| # | Topic | Level | Status | Notes |
|---|-------|:-----:|:------:|-------|
| 1 | Compile pipeline and linker scripts | **L4** | ☐ | `02_Software/05_Build-System/01_Compilers-GCC`, note 02 here |
| 2 | Memory layout to linker script | **L3** | ☐ | `05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker` |
| 3 | Post-build: hex, checksums, A2L | **L3** | ☐ | `05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build`, note 06 here |
| 4 | Binary rules (ABI): type sizes, enums, call rules | **L3** | ☐ | note 02 here, `02_example/minimal_skeleton/checks` |
| 5 | Small generators: schema, checks, templates | **L3** | ☐ | note 05 here, `02_example/minimal_skeleton/cfg` |
| 6 | Run without hardware: PC build, emulator | **L3** | ☐ | `05_Advanced-Topics/03_ECU-Software-Architecture/17_Simulation-and-CI`, note 07 here |

---

## 3. Runtime

| # | Topic | Level | Status | Notes |
|---|-------|:-----:|:------:|-------|
| 1 | Startup from reset to first task | **L4** | ☐ | `05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown` |
| 2 | Static OS: tasks, ISRs, alarms | **L4** | ☐ | `02_Software/04_Operating-Systems/03_RTOS/11_RTAOS`, note 03 here |
| 3 | CAN stack from driver to signal | **L3** | ☐ | `02_Software/19_AUTOSAR/08_Communication-Stack` |
| 4 | NV data on flash | **L3** | ☐ | `02_Software/19_AUTOSAR/09_Memory-Stack` |
| 5 | XCP measurement and calibration | **L3** | ☐ | `03_Interfaces-and-Protocols/05_Automotive/06_XCP` |
