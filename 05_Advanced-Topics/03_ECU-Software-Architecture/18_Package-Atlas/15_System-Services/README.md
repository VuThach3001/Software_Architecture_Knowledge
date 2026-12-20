# System Services

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the System Services cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoBSMM — Rule-based mode arbitration of basic software.
- NeoDiaApl — Application-side diagnostic functions.
- NeoDiaBas — OBD base services.
- NeoDiaSrv — Diagnostic service functions shared by applications (to verify).
- NeoDSMApl — Application-side parts of fault management.
- NeoDSMBas — Fault management: fault checks, debouncing, event memory, inhibition and the AUTOSAR Dem/FiM adapter.
- NeoOs — AUTOSAR OS with its shell, scheduling extension and target port.
- NeoESM — ECU state machine, init lists, startup and shutdown.
- NeoSigQly — Signal quality and status handling (to verify).
- NeoSysA — Adapters between legacy and AUTOSAR interfaces (to verify).
- NeoSysB — System control: main relay, terminal 15, power and real-time clock.
- NeoWdgS — Watchdog manager and watchdog interface.
- NeoWdgSApl — Supervision adapters for application entities.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | NeoBSMM | `01_learning/01_NeoBSMM.md` | planned |
| 02 | NeoDiaApl | `01_learning/02_NeoDiaApl.md` | planned |
| 03 | NeoDiaBas | `01_learning/03_NeoDiaBas.md` | planned |
| 04 | NeoDiaSrv | `01_learning/04_NeoDiaSrv.md` | planned |
| 05 | NeoDSMApl | `01_learning/05_NeoDSMApl.md` | planned |
| 06 | NeoDSMBas | `01_learning/06_NeoDSMBas.md` | planned |
| 07 | [NeoOs — the operating system package](01_learning/07_NeoOs.md) · [practice](04_practice/07_NeoOs.toml) | `01_learning/07_NeoOs.md` | reviewed |
| 08 | NeoESM | `01_learning/08_NeoESM.md` | planned |
| 09 | NeoSigQly | `01_learning/09_NeoSigQly.md` | planned |
| 10 | NeoSysA | `01_learning/10_NeoSysA.md` | planned |
| 11 | NeoSysB | `01_learning/11_NeoSysB.md` | planned |
| 12 | NeoWdgS | `01_learning/12_NeoWdgS.md` | planned |
| 13 | NeoWdgSApl | `01_learning/13_NeoWdgSApl.md` | planned |

## In the Reference Package
- Layer: services.
- `NeoBSMM`: 3 module folders; 3 arxml, 26 c, 27 h, 1 java, 22 tpl.
- `NeoDiaApl`: 24 module folders; 28 arxml, 45 c, 89 h, 84 xml.
- `NeoDiaBas`: 17 module folders; 1 arxml, 121 c, 51 h, 42 xml.
- `NeoDiaSrv`: 12 module folders; 1 arxml, 17 c, 26 h, 21 xml.
- `NeoDSMApl`: 12 module folders; 4 arxml, 12 c, 36 h, 25 xml.
- `NeoDSMBas`: 23 module folders; 6 arxml, 150 c, 108 h, 8 tpl, 85 xml.
- `NeoOs`: 10 module folders; 17 arxml, 13 c, 30 h, 77 java, 45 tpl, 2 xml.
- `NeoESM`: 2 module folders; 3 arxml, 17 c, 6 h, 21 tpl.
- `NeoSigQly`: 4 module folders; 1 arxml, 3 h, 2 xml.
- `NeoSysA`: 8 module folders; 1 arxml, 4 c, 17 h, 15 xml.
- `NeoSysB`: 9 module folders; 17 arxml, 27 c, 48 h, 47 tpl.
- `NeoWdgS`: 2 module folders; 4 arxml, 2 c, 4 h, 11 tpl.
- `NeoWdgSApl`: 3 module folders; 3 arxml, 2 h, 9 tpl.
- Package pages: [NeoBSMM](./), [NeoDiaApl](./), [NeoDiaBas](./), [NeoDiaSrv](./), [NeoDSMApl](./), [NeoDSMBas](./), [NeoOs](./), [NeoESM](./), [NeoSigQly](./), [NeoSysA](./), [NeoSysB](./), [NeoWdgS](./), [NeoWdgSApl](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
