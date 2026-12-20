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

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Core allocation | `01_learning/01_core_allocation.md` | planned |
| 02 | Partitions and trust levels | `01_learning/02_partitions_and_trust_levels.md` | planned |
| 03 | Cross core data and spinlocks | `01_learning/03_cross_core_data_and_spinlocks.md` | planned |
| 04 | System constants | `01_learning/04_system_constants.md` | planned |
| 05 | Software switches | `01_learning/05_software_switches.md` | planned |
| 06 | Device variants | `01_learning/06_device_variants.md` | planned |
| 07 | Customer replacement switches | `01_learning/07_customer_replacement_switches.md` | planned |

## In the Reference Package
- OS applications per core (`NeoApp_<core>_<Q|C|A>_1`), system constants in `NeoGConf`, software switches in `NeoSysVar`, device variants in `Mcal` and `NeoOs`, customer replacements in the `SwS*` packages.
- Package pages: [NeoOs](../18_Package-Atlas/15_System-Services/), [NeoGConf](../18_Package-Atlas/18_Software-and-Tool-Configuration/), [NeoSysVar](../18_Package-Atlas/01_Application-Supervisor/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
