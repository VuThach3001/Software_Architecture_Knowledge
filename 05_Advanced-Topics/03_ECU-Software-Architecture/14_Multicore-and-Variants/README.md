# Multicore and Variants

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Six cores, partitions and trust levels, cross-core data, and the variant mechanisms: system constants, software switches, device variants and customer replacement switches.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_OS.pdf` — SystemServices (R19-11)
  - `AUTOSAR_EXP_BSWDistributionGuide.pdf` — BSWGeneral (R19-11)

## Key Concepts
- Core allocation
- Partitions and trust levels
- Cross-core data and spinlocks
- System constants
- Software switches
- Device variants
- Customer replacement switches

## Map
```mermaid
flowchart TB
    subgraph Q1["Where does it run?"]
        N1["01 · Core"] --> N2["02 · Partition"]
        N1 --> N3["03 · Data and locks"]
    end
    subgraph Q2["When is a variant decided?"]
        N4["04 · System constant<br/>build"] --> N6["06 · Device<br/>build"]
        N4 --> N7["07 · Replacement<br/>build"]
        N5["05 · Software switch<br/>data, run time"]
    end
    N6 -.->|"other cores"| N1
    N7 -.->|"second producer"| N3
    classDef os fill:#e0e0e0,color:#222222
    classDef srv fill:#e6d9ff,color:#302448
    classDef mcal fill:#ffd6d6,color:#512321
    classDef app fill:#cfe8ff,color:#152f43
    class N1,N2,N3,N4 os
    class N5 srv
    class N6 mcal
    class N7 app
```
*Two questions of an integrator. The dotted arrows show that a variant can change the answer to the first question. One invented function, `Demo_Filt`, goes through all seven notes.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Core allocation](01_learning/01_core_allocation.md) · [practice](04_practice/01_core_allocation.toml) | `01_learning/01_core_allocation.md` | reviewed |
| 02 | [Partitions and trust levels](01_learning/02_partitions_and_trust_levels.md) · [practice](04_practice/02_partitions_and_trust_levels.toml) | `01_learning/02_partitions_and_trust_levels.md` | reviewed |
| 03 | [Cross-core data and spinlocks](01_learning/03_cross_core_data_and_spinlocks.md) · [practice](04_practice/03_cross_core_data_and_spinlocks.toml) | `01_learning/03_cross_core_data_and_spinlocks.md` | reviewed |
| 04 | [System constants](01_learning/04_system_constants.md) · [practice](04_practice/04_system_constants.toml) | `01_learning/04_system_constants.md` | reviewed |
| 05 | [Software switches](01_learning/05_software_switches.md) · [practice](04_practice/05_software_switches.toml) | `01_learning/05_software_switches.md` | reviewed |
| 06 | [Device variants](01_learning/06_device_variants.md) · [practice](04_practice/06_device_variants.toml) | `01_learning/06_device_variants.md` | reviewed |
| 07 | [Customer replacement switches](01_learning/07_customer_replacement_switches.md) · [practice](04_practice/07_customer_replacement_switches.toml) | `01_learning/07_customer_replacement_switches.md` | reviewed |

## In the Reference Package
- OS applications per core in the values of `NeoOs`, system constants in `NeoGConf`, software switches in `NeoSysVar`, device variants in `Mcal`, `NeoOs` and `NeoBswLib`, customer replacements in the `NeoSwS*` packages.
- Package pages: [NeoOs](../18_Package-Atlas/15_System-Services/), [NeoGConf](../18_Package-Atlas/18_Software-and-Tool-Configuration/), [NeoSysVar](../18_Package-Atlas/01_Application-Supervisor/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
