# AUTOSAR Libraries

> 🟧 Recommended · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
One package page per package of the AUTOSAR Libraries cluster: purpose, position, folder tree, files by role, configuration and generated output, interfaces, scheduling and AUTOSAR mapping.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- NeoE2EServices — CRC routines, E2E library, E2E transformer and wrapper.
- NeoSecServices — Crypto stack, secure on-board communication, key management and intrusion detection.
- NeoSrvLibs — AUTOSAR math, interpolation and bit-handling libraries, with extensions for ramps, buffers and matrix mathematics.
- NeoSrvPT — Powertrain service functions: filters, controllers, curves and maps, timers and bit access, partly forwarded to the AUTOSAR libraries.

## Map
```mermaid
flowchart TB
  APP["Application and<br/>generated code"] --> PT["NeoSrvPT<br/>service names"]
  BSW["Platform<br/>modules"] --> SL["NeoSrvLibs<br/>math libraries"]
  PT --> SL
  BSW --> E2E["NeoE2EServices<br/>Crc, E2E"]
  BSW --> SEC["NeoSecServices<br/>crypto, SecOC, KeyM, IdsM"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef srv fill:#e6d9ff,color:#302448
  classDef oth fill:#e0e0e0,color:#222222
  class APP app
  class PT,SL,E2E,SEC srv
  class BSW oth
```
*Two packages calculate for everybody, and two protect data. The two math packages are connected: `NeoSrvPT` forwards a part of its services to `NeoSrvLibs`.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [NeoE2EServices — CRC and end-to-end protection as generated libraries](01_learning/01_NeoE2EServices.md) · [practice](04_practice/01_NeoE2EServices.toml) | `01_learning/01_NeoE2EServices.md` | reviewed |
| 02 | [NeoSecServices — the AUTOSAR security modules](01_learning/02_NeoSecServices.md) · [practice](04_practice/02_NeoSecServices.toml) | `01_learning/02_NeoSecServices.md` | reviewed |
| 03 | [NeoSrvLibs — the AUTOSAR math libraries and two extensions](01_learning/03_NeoSrvLibs.md) · [practice](04_practice/03_NeoSrvLibs.toml) | `01_learning/03_NeoSrvLibs.md` | reviewed |
| 04 | [NeoSrvPT — the powertrain service library and its AUTOSAR forwarding](01_learning/04_NeoSrvPT.md) · [practice](04_practice/04_NeoSrvPT.toml) | `01_learning/04_NeoSrvPT.md` | reviewed |

### Which package do I open?

| Package | Holds | Open it for | Not here, but in | Project values |
|---|---|---|---|---|
| `NeoSrvLibs` | `Mfx`, `Mfl`, `Ifx`, `Ifl`, `Bfx`, `Efx`, matrix mathematics | A function with an AUTOSAR name | `Crc`: `NeoE2EServices` | `NeoConf/NeoSrvLibs` |
| `NeoSrvPT` | `NeoSrvB`, `NeoSrvX`, `NeoSrvF`, forwarding headers | A service name in application code, block curves and maps, software timers | The algorithm of a forwarded service: `NeoSrvLibs` | `NeoConf/NeoSrvPT` |
| `NeoE2EServices` | `Crc`, `E2E`, transformer, wrapper | A check number, the protection of data against faults | Authentication against attacks: `NeoSecServices` | `NeoConf/NeoE2EServices` and network data |
| `NeoSecServices` | `Csm`, `CryIf`, crypto drivers, `SecOC`, `KeyM`, `IdsM` | A crypto job, a secured message | Secure boot, HSM driver, update: `NeoSecuMgr` | `NeoConf/NeoSecServices` |

Other libraries of the platform: locks, memory copy and queues are in `NeoBswLib` (cluster 12), the macros of generated code in `NeoCdGen`
and the inference library in `NeoMLLib` (both cluster 18).

## In the Reference Package
- Layer: library.
- `NeoE2EServices`: 5 module folders; 8 arxml, 4 h, 64 tpl.
- `NeoSecServices`: 9 module folders; 7 arxml, 105 c, 110 h, 33 java, 193 tpl.
- `NeoSrvLibs`: 30 module folders; 22 arxml, 1000 c, 137 h, 1 java, 12 tpl.
- `NeoSrvPT`: 4 module folders; 209 c, 97 h, 4 xml.
- Package pages: [NeoE2EServices](01_learning/01_NeoE2EServices.md), [NeoSecServices](01_learning/02_NeoSecServices.md), [NeoSrvLibs](01_learning/03_NeoSrvLibs.md), [NeoSrvPT](01_learning/04_NeoSrvPT.md)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
