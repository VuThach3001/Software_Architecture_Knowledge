# Code Generation

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Everything generated before compilation: RTE configuration and code, memory-map headers, the OS kernel, trace instrumentation, calibration and measurement data code, message headers, and where model-generated application code comes from.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_RTE.pdf` — RTE (R19-11)
  - `AUTOSAR_SWS_MemoryMapping.pdf` — Memory (R19-11)
  - `AUTOSAR_SWS_OS.pdf` — SystemServices (R19-11)

## Key Concepts
- RTE configuration generation (ECU extract, RTE configuration values)
- RTE generator run
- Memory-map header generation
- OS generation in post-processing
- Trace instrumentation
- Data code from parameter/variable descriptions
- Message headers (`*_msg.h`, `*_dat.h`)
- Model-generated application code

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | RTE configuration generation | `01_learning/01_rte_configuration_generation.md` | planned |
| 02 | RTE generator run | `01_learning/02_rte_generator_run.md` | planned |
| 03 | Memory map header generation | `01_learning/03_memory_map_header_generation.md` | planned |
| 04 | OS generation | `01_learning/04_os_generation.md` | planned |
| 05 | Trace instrumentation | `01_learning/05_trace_instrumentation.md` | planned |
| 06 | Calibration and measurement data code | `01_learning/06_calibration_and_measurement_data_code.md` | planned |
| 07 | Message headers | `01_learning/07_message_headers.md` | planned |
| 08 | Model generated application code | `01_learning/08_model_generated_application_code.md` | planned |

## In the Reference Package
- RTE: 99 C files (`Rte.c`, `Rte_Lib.c`, one file per task) and about 2,700 headers in `_gen/swb/filegroup/{src_files,includes}/rtegen`.
- MemMap: about 270 headers in `includes/armemmap` and 1,070 in `includes/rteconfgen`.
- Messages: about 370 `*_msg.h` in `includes/mcop` and 1,800 `*_dat.h` in `includes/data`.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
