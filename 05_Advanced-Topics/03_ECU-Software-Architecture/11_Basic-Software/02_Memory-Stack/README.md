# Memory Stack

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
The memory package: NV block configuration, NvM jobs (one function per file), ReadAll/WriteAll, the flash emulation and file-system layers, flash drivers per device, memory diagnosis and backup.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_NVRAMManager.pdf` — Memory (R19-11)
  - `AUTOSAR_SWS_MemoryAbstractionInterface.pdf` — Memory (R19-11)
  - `AUTOSAR_SWS_FlashEEPROMEmulation.pdf` — Memory (R19-11)
  - `AUTOSAR_SWS_FlashDriver.pdf` — Memory (R19-11)

## Key Concepts
- NV block configuration
- NvM job functions
- ReadAll and WriteAll
- Flash emulation and file-system layers
- Flash drivers per device
- Memory diagnosis and backup

## Map

```mermaid
flowchart LR
    N1["01 · Package tour<br/>source or image?"] --> N2["02 · Block configuration"]
    N2 --> N3["03 · Jobs in NvM"]
    N3 --> N4["04 · ReadAll and WriteAll"]
    N2 --> N5["05 · File system layers"]
    N5 --> N6["06 · Flash drivers"]
    N4 --> N7["07 · Diagnosis and backup"]
    N5 --> N7
    classDef svc fill:#e6d9ff,color:#302448
    classDef ecu fill:#d9f2d9,color:#193c2c
    classDef mcal fill:#ffd6d6,color:#512321
    class N1,N2,N3,N4,N7 svc
    class N5 ecu
    class N6 mcal
```
*Read the tour first. The upper path follows NvM, the lower path follows the data into flash.*

## Notes
Read the general topic [Memory Stack](../../../../02_Software/19_AUTOSAR/09_Memory-Stack/README.md) first. These notes go deeper into the reference package. Each note has a practice file with the same name.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Memory package tour](01_learning/01_memory_package_tour.md) · [practice](04_practice/01_memory_package_tour.toml) | `01_learning/01_memory_package_tour.md` | reviewed |
| 02 | [NV block configuration](01_learning/02_nv_block_configuration.md) · [practice](04_practice/02_nv_block_configuration.toml) | `01_learning/02_nv_block_configuration.md` | reviewed |
| 03 | [NV jobs one function per file](01_learning/03_nv_jobs_one_function_per_file.md) · [practice](04_practice/03_nv_jobs_one_function_per_file.toml) | `01_learning/03_nv_jobs_one_function_per_file.md` | reviewed |
| 04 | [Read all write all](01_learning/04_read_all_write_all.md) · [practice](04_practice/04_read_all_write_all.toml) | `01_learning/04_read_all_write_all.md` | reviewed |
| 05 | [Flash emulation and file system layers](01_learning/05_flash_emulation_and_file_system_layers.md) · [practice](04_practice/05_flash_emulation_and_file_system_layers.toml) | `01_learning/05_flash_emulation_and_file_system_layers.md` | reviewed |
| 06 | [Flash driver variants](01_learning/06_flash_driver_variants.md) · [practice](04_practice/06_flash_driver_variants.toml) | `01_learning/06_flash_driver_variants.md` | reviewed |
| 07 | [Memory diagnosis and backup](01_learning/07_memory_diagnosis_and_backup.md) · [practice](04_practice/07_memory_diagnosis_and_backup.toml) | `01_learning/07_memory_diagnosis_and_backup.md` | reviewed |

## In the Reference Package
- `Mem` contains NvM, MemIf, Fee, Fls, a legacy EEPROM adapter and small helper modules.
- **Blocks:** the NvM table and the Fee table count different things. One NvM block can need several Fee blocks, and Fee also serves the legacy adapter and itself. Note 02 shows the difference with an invented example.
- **Variants:** two file systems (`neo_FeeFs2`, `neo_FeeFs3`) and one flash driver `neo_Fls<Device>` per device family. The configuration chooses, and the map file proves the choice (note 01).
- **Helpers and options:** `neo_MemLib`, `neo_MemDiag` for error reporting and `neo_MemBckp` for a backup.
- Package pages: [Mem](../../18_Package-Atlas/14_Memory-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
