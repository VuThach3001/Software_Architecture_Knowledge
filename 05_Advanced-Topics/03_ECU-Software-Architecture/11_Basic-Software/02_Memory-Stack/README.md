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

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Memory package tour | `01_learning/01_memory_package_tour.md` | planned |
| 02 | NV block configuration | `01_learning/02_nv_block_configuration.md` | planned |
| 03 | NV jobs one function per file | `01_learning/03_nv_jobs_one_function_per_file.md` | planned |
| 04 | Read all write all | `01_learning/04_read_all_write_all.md` | planned |
| 05 | Flash emulation and file system layers | `01_learning/05_flash_emulation_and_file_system_layers.md` | planned |
| 06 | Flash driver variants | `01_learning/06_flash_driver_variants.md` | planned |
| 07 | Memory diagnosis and backup | `01_learning/07_memory_diagnosis_and_backup.md` | planned |

## In the Reference Package
- `Mem`: NvM, MemIf, `rba_FeeFs2`/`rba_FeeFs3`, `rba_Fls<Device>`, `rba_MemLib`, `rba_MemDiag`, `rba_MemBckp`; about 345 NV blocks in the resource model.
- Package pages: [Mem](../../18_Package-Atlas/14_Memory-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
