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
- BSMM — Rule-based mode arbitration of basic software.
- DiaApl — Application-side diagnostic functions.
- DiaBas — OBD base services.
- DiaSrv — Diagnostic service functions shared by applications (to verify).
- DSMApl — Application-side parts of fault management.
- DSMBas — Fault management: fault checks, debouncing, event memory, inhibition and the AUTOSAR Dem/FiM adapter.
- EbOs — AUTOSAR OS with its shell, scheduling extension and target port.
- ESM — ECU state machine, init lists, startup and shutdown.
- SigQly — Signal quality and status handling (to verify).
- SysA — Adapters between legacy and AUTOSAR interfaces (to verify).
- SysB — System control: main relay, terminal 15, power and real-time clock.
- WdgS — Watchdog manager and watchdog interface.
- WdgSApl — Supervision adapters for application entities.

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | BSMM | `01_learning/01_BSMM.md` | planned |
| 02 | DiaApl | `01_learning/02_DiaApl.md` | planned |
| 03 | DiaBas | `01_learning/03_DiaBas.md` | planned |
| 04 | DiaSrv | `01_learning/04_DiaSrv.md` | planned |
| 05 | DSMApl | `01_learning/05_DSMApl.md` | planned |
| 06 | DSMBas | `01_learning/06_DSMBas.md` | planned |
| 07 | [EbOs — the operating system package](01_learning/07_EbOs.md) · [practice](04_practice/07_EbOs.toml) | `01_learning/07_EbOs.md` | reviewed |
| 08 | ESM | `01_learning/08_ESM.md` | planned |
| 09 | SigQly | `01_learning/09_SigQly.md` | planned |
| 10 | SysA | `01_learning/10_SysA.md` | planned |
| 11 | SysB | `01_learning/11_SysB.md` | planned |
| 12 | WdgS | `01_learning/12_WdgS.md` | planned |
| 13 | WdgSApl | `01_learning/13_WdgSApl.md` | planned |

## In the Reference Package
- Layer: services.
- `BSMM`: 3 module folders; 3 arxml, 26 c, 27 h, 1 java, 22 tpl.
- `DiaApl`: 24 module folders; 28 arxml, 45 c, 89 h, 84 xml.
- `DiaBas`: 17 module folders; 1 arxml, 121 c, 51 h, 42 xml.
- `DiaSrv`: 12 module folders; 1 arxml, 17 c, 26 h, 21 xml.
- `DSMApl`: 12 module folders; 4 arxml, 12 c, 36 h, 25 xml.
- `DSMBas`: 23 module folders; 6 arxml, 150 c, 108 h, 8 tpl, 85 xml.
- `EbOs`: 10 module folders; 17 arxml, 13 c, 30 h, 77 java, 45 tpl, 2 xml.
- `ESM`: 2 module folders; 3 arxml, 17 c, 6 h, 21 tpl.
- `SigQly`: 4 module folders; 1 arxml, 3 h, 2 xml.
- `SysA`: 8 module folders; 1 arxml, 4 c, 17 h, 15 xml.
- `SysB`: 9 module folders; 17 arxml, 27 c, 48 h, 47 tpl.
- `WdgS`: 2 module folders; 4 arxml, 2 c, 4 h, 11 tpl.
- `WdgSApl`: 3 module folders; 3 arxml, 2 h, 9 tpl.
- Package pages: [BSMM](./), [DiaApl](./), [DiaBas](./), [DiaSrv](./), [DSMApl](./), [DSMBas](./), [EbOs](./), [ESM](./), [SigQly](./), [SysA](./), [SysB](./), [WdgS](./), [WdgSApl](./)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
