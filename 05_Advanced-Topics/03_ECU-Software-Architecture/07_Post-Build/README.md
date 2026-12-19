# Post-Build

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
From ELF to deliverables: hex generation and cross-check, address calculation, A2L parts and merge, A2L extension, calibration data patching, hex merge with checksums, bypass-hook preparation, signature and the resource model.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- Hex generation and cross-check
- Address calculation (`.adx`)
- A2L parts and merge
- A2L extension
- Calibration data patched into the hex
- Hex merge and checksums
- Bypass-hook preparation
- Signature
- Resource model export

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Hex generation and cross check | `01_learning/01_hex_generation_and_cross_check.md` | planned |
| 02 | Address calculation | `01_learning/02_address_calculation.md` | planned |
| 03 | A2L parts and merge | `01_learning/03_a2l_parts_and_merge.md` | planned |
| 04 | A2L extension | `01_learning/04_a2l_extension.md` | planned |
| 05 | Calibration data patching | `01_learning/05_calibration_data_patching.md` | planned |
| 06 | Hex merge and checksums | `01_learning/06_hex_merge_and_checksums.md` | planned |
| 07 | Hooks preparation | `01_learning/07_hooks_preparation.md` | planned |
| 08 | Signature | `01_learning/08_signature.md` | planned |
| 09 | Final deliverables | `01_learning/09_final_deliverables.md` | planned |
| 10 | Resource model | `01_learning/10_resource_model.md` | planned |

## In the Reference Package
- Final outputs in `_bin/swb`: ELF, hex (cleaned, with checksums), A2L (final and a variant without hooks), label lists.
- A resource model (zipped XMI) describes objects, sections, symbols, OS tasks and NV blocks after the link.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
