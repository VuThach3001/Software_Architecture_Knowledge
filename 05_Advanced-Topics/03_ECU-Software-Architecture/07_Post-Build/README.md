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
- Hex generation and cross-check: two converters (`gsrec`, `objcopy`), compared by content
- Address calculation (`.adx`): ELF + DWARF to an address table, merged with name mappings
- A2L parts and merge: data-stage template with placeholders, RTE part, interface parts, snippets
- A2L extension: system constants, project-specific removals, one `FUNCTION` per package
- Calibration data patched into the hex, or checked against the A2L
- Hex merge and checksums: several hex files, gap fill, linked blocks with checksums
- Bypass-hook preparation: what a build must leave ready for hooks in a finished image
- Signature: what it proves, why it comes last, and the signature services of the crypto stack
- Resource model export: AMALTHEA model and ECU resource model

## Map
```mermaid
flowchart LR
    N01["Hex generation and cross-check"] --> N05["Calibration data patching"]
    N01 --> N06["Hex merge and checksums"]
    N02["Address calculation"] --> N03["A2L parts and merge"]
    N03 --> N04["A2L extension"]
    N04 --> N05
    N05 --> N06
    N02 --> N06
    N04 --> N07["Hooks preparation"]
    N06 --> N07
    N06 --> N08["Signature"]
    N07 --> N09["Final deliverables"]
    N08 --> N09
    N09 --> N10["Resource model"]
```
*Two lanes after the link: hex (01, 05, 06) and A2L (02, 03, 04). They meet in the calibration check (05 reads the A2L), the hex merge (06 reads the address table), the hooks preparation (07) and the deliverables (09). Signature (08) explains the principle of code signing. The resource model (10) is written after the build.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Hex generation and cross-check](01_learning/01_hex_generation_and_cross_check.md) · [practice](04_practice/01_hex_generation_and_cross_check.toml) | `01_learning/01_hex_generation_and_cross_check.md` | reviewed |
| 02 | [Address calculation](01_learning/02_address_calculation.md) · [practice](04_practice/02_address_calculation.toml) | `01_learning/02_address_calculation.md` | reviewed |
| 03 | [A2L parts and merge](01_learning/03_a2l_parts_and_merge.md) · [practice](04_practice/03_a2l_parts_and_merge.toml) | `01_learning/03_a2l_parts_and_merge.md` | reviewed |
| 04 | [A2L extension](01_learning/04_a2l_extension.md) · [practice](04_practice/04_a2l_extension.toml) | `01_learning/04_a2l_extension.md` | reviewed |
| 05 | [Calibration data patching](01_learning/05_calibration_data_patching.md) · [practice](04_practice/05_calibration_data_patching.toml) | `01_learning/05_calibration_data_patching.md` | reviewed |
| 06 | [Hex merge and checksums](01_learning/06_hex_merge_and_checksums.md) · [practice](04_practice/06_hex_merge_and_checksums.toml) | `01_learning/06_hex_merge_and_checksums.md` | reviewed |
| 07 | [Hooks preparation](01_learning/07_hooks_preparation.md) · [practice](04_practice/07_hooks_preparation.toml) | `01_learning/07_hooks_preparation.md` | reviewed |
| 08 | [Signature](01_learning/08_signature.md) · [practice](04_practice/08_signature.toml) | `01_learning/08_signature.md` | reviewed |
| 09 | [Final deliverables](01_learning/09_final_deliverables.md) · [practice](04_practice/09_final_deliverables.toml) | `01_learning/09_final_deliverables.md` | reviewed |
| 10 | [Resource model](01_learning/10_resource_model.md) · [practice](04_practice/10_resource_model.toml) | `01_learning/10_resource_model.md` | reviewed |

## In the Reference Package
- Post-link stages `build.link.hexgen`, `asap2` (5 actions) and `exectarget` (3 actions), then `writeback`: about 9.8 minutes, more than half of it the hooks preparation.
- Intermediates in one folder per stage under `_neogen/neobuild/module` (for example `build`, `asap2` and `hexmod`); logs in folders of the same names under `_neolog/neobuild/module`; switches in `NeoTOOLCONF/NeoMake/swbuild_config.xml`.
- Final outputs in `_bin/neobuild`: ELF, final hex (the application and separately built pieces, with block checksums), the final A2L and three earlier A2L stages, Green Hills debugger files; `filegroup/` holds the link intermediates and a second hex variant.
- Security of the image is covered in general terms in [Security](../11_Basic-Software/14_Security/README.md); this topic does not describe the protection of a particular build.
- After the build: an AMALTHEA model (`_bin/mtp/e2a`, zipped XMI) for access and allocation checks, and an ECU resource model (`NeoEcuResModel.xmi`, zipped) with architecture, ELF, OS, memory and NV parts.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
