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
- RTE configuration generation (ECU extract, flat view, RTE and partition configuration values, per-task recurrence)
- RTE generator run (generation phase only; RTE code, headers, BSW module description, MC-support, IOC needs)
- Memory-map header generation (BSW headers from templates, component headers renamed per OS-Application)
- OS generation in post-processing (reads the RTE's IOC needs, fills the IOC symbols into a copy of the MC-support data, kernel linked from a library)
- Trace instrumentation (empty VFB hooks; generated configuration of the timing tracer)
- Data code from parameter/variable descriptions (`_merged_dat.c`, `<unit>_dat.h`, pointer tables for calibration)
- Message headers and message copies (`*_msg.h`, `neomsgcp_copy.c`)
- Model-generated application code (delivered as source; sidecar data and configuration files)

## Map
```mermaid
flowchart TB
    N01["RTE configuration generation: from the schedule export to RTE values"] --> N02["The RTE generator run: inputs, outputs and who reads them"]
    N01 --> N03["Memory map header generation: two generators, 1,341 headers"]
    N02 --> N03
    N02 --> N04["OS generation: where the kernel generator sits in the chain"]
    N04 --> N05["Trace instrumentation: VFB hooks and the timing tracer's generated configuration"]
    N02 --> N05
    N02 --> N06["Calibration and measurement data code: the data stage"]
    N06 --> N07["Message headers and message copies for legacy processes"]
    N02 --> N07
    N06 --> N08["Model-generated application code: generated before the build, compiled like hand code"]
    N07 --> N08
```
*Reading order follows the build: RTE configuration and generation first, then the headers and the OS that depend on them, then the data stage and the model code that feeds it.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [RTE configuration generation: from the schedule export to RTE values](01_learning/01_rte_configuration_generation.md) · [practice](04_practice/01_rte_configuration_generation.toml) | `01_learning/01_rte_configuration_generation.md` | reviewed |
| 02 | [The RTE generator run: inputs, outputs and who reads them](01_learning/02_rte_generator_run.md) · [practice](04_practice/02_rte_generator_run.toml) | `01_learning/02_rte_generator_run.md` | reviewed |
| 03 | [Memory map header generation: two generators, 1,341 headers](01_learning/03_memory_map_header_generation.md) · [practice](04_practice/03_memory_map_header_generation.toml) | `01_learning/03_memory_map_header_generation.md` | reviewed |
| 04 | [OS generation: where the kernel generator sits in the chain](01_learning/04_os_generation.md) · [practice](04_practice/04_os_generation.toml) | `01_learning/04_os_generation.md` | reviewed |
| 05 | [Trace instrumentation: VFB hooks and the timing tracer's generated configuration](01_learning/05_trace_instrumentation.md) · [practice](04_practice/05_trace_instrumentation.toml) | `01_learning/05_trace_instrumentation.md` | reviewed |
| 06 | [Calibration and measurement data code: the data stage](01_learning/06_calibration_and_measurement_data_code.md) · [practice](04_practice/06_calibration_and_measurement_data_code.toml) | `01_learning/06_calibration_and_measurement_data_code.md` | reviewed |
| 07 | [Message headers and message copies for legacy processes](01_learning/07_message_headers.md) · [practice](04_practice/07_message_headers.toml) | `01_learning/07_message_headers.md` | reviewed |
| 08 | [Model-generated application code: generated before the build, compiled like hand code](01_learning/08_model_generated_application_code.md) · [practice](04_practice/08_model_generated_application_code.toml) | `01_learning/08_model_generated_application_code.md` | reviewed |

## In the Reference Package
- Order of the generators: `rtegen.conf.neortecfggen` (4 min) → `rtegen.codegen.rtegen` (RTA-RTE, 49 s) → `rtegen.codegen.armemmap` (1.5 min) → data stage (about 38 min) → `corepost.rtaos` (1.4 min) → `corepost.swtrace` (4 s) → `build.compile`.
- RTE: 99 C files (`Rte.c`, `Rte_Lib.c`, 97 task bodies) and 2,685 headers in `_neogen/neobuild/filegroup/{src_files,includes}/rtegen`; description outputs in `_neogen/neobuild/module/rtegen`.
- MemMap: 269 headers in `includes/armemmap` and 1,072 in `includes/neortecfggen`; only 69 BSW headers name a non-default section.
- Data and messages: `_merged_dat.c` (22 MB), 1,775 `*_dat.h` in `includes/data`, 368 `*_msg.h` in `includes/neomsgcp`, `neomsgcp_copy.c` called from the task bodies.
- Compile: 6,574 C units in two compile groups, 104 of them from `_neogen/neobuild`; include order `project`, `corecfg`, `rtegen`, `data`, `neomsgcp`, `corepost`, `armemmap`, `neortecfggen`, `swtrace`. The kernel sources in `src_files/corepost` are in neither compile list; the kernel is linked from `_reduced_rtaos.a`, a copy of `RTAOS.a` without eight objects.
- Model code: 744 ASCET and 148 Simulink files in the compile list, all generated before the build.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
