# OS and Scheduling

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
How every function gets CPU time: the OS package and configuration, the generated kernel, task naming, OS applications per core, the target port, processes and rasters, the schedule specification and how it becomes OS and RTE configuration, task bodies and measurement.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_OS.pdf` — SystemServices (R19-11)
  - `AUTOSAR_SWS_RTE.pdf` — RTE (R19-11)

## Key Concepts
- Tasks, ISRs and OS-Applications on six cores: the configuration binds each one to a core
- Task name = core + partition + raster
- Rasters: the fast ones from a repeating schedule table, the slow ones from a counter in a fast periodic task
- Schedule specification: one ordered list of processes and RTE events per task
- Schedule → configuration values → RTE task bodies
- Rate division inside a task (RTE dividers) vs raster counters (how often a task ran)
- Engine-synchronous tasks via software interrupt, pre-task and RTE external triggers
- Init as a cross-core `ChainTask` sequence; shutdown by tasks of its own
- Runtime and stack measurement: response time, core load, stack watermarks

## Map
```mermaid
flowchart TB
    N01["OS package tour: where the scheduler's parts live"] --> N02["OS configuration values: what Os_EcucValues declares"]
    N01 --> N03["The generated kernel and its headers"]
    N02 --> N04["Task naming: core, partition, raster"]
    N02 --> N05["OS-Applications per core"]
    N03 --> N06["Target port layer: tool scripts, hardware counters and interrupts"]
    N04 --> N07["Processes and rasters: how periodic work is laid out"]
    N07 --> N08["The schedule specification file"]
    N08 --> N09["From schedule specification to configuration values"]
    N09 --> N03
    N09 --> N10["Generated task bodies: what runs inside a task"]
    N10 --> N11["Rate division inside a task"]
    N10 --> N12["Engine-synchronous tasks"]
    N05 --> N13["Init, shutdown and special tasks"]
    N10 --> N13
    N11 --> N14["Runtime and stack measurement"]
    N09 --> N15["Reading the schedule report"]
    N14 --> N15
```
*Reading order: package and configuration first, then the schedule chain from specification to task body, then the special cases and the tools to check them.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [OS package tour: where the scheduler's parts live](01_learning/01_os_package_tour.md) · [practice](04_practice/01_os_package_tour.toml) | `01_learning/01_os_package_tour.md` | reviewed |
| 02 | [OS configuration values: what Os_EcucValues declares](01_learning/02_os_configuration_values.md) · [practice](04_practice/02_os_configuration_values.toml) | `01_learning/02_os_configuration_values.md` | reviewed |
| 03 | [The generated kernel and its headers](01_learning/03_generated_kernel_and_headers.md) · [practice](04_practice/03_generated_kernel_and_headers.toml) | `01_learning/03_generated_kernel_and_headers.md` | reviewed |
| 04 | [Task naming: core, partition, raster](01_learning/04_task_naming_core_partition_raster.md) · [practice](04_practice/04_task_naming_core_partition_raster.toml) | `01_learning/04_task_naming_core_partition_raster.md` | reviewed |
| 05 | [OS-Applications per core](01_learning/05_os_applications_per_core.md) · [practice](04_practice/05_os_applications_per_core.toml) | `01_learning/05_os_applications_per_core.md` | reviewed |
| 06 | [Target port layer: tool scripts, hardware counters and interrupts](01_learning/06_target_port_layer.md) · [practice](04_practice/06_target_port_layer.toml) | `01_learning/06_target_port_layer.md` | reviewed |
| 07 | [Processes and rasters: how periodic work is laid out](01_learning/07_processes_and_rasters.md) · [practice](04_practice/07_processes_and_rasters.toml) | `01_learning/07_processes_and_rasters.md` | reviewed |
| 08 | [The schedule specification file](01_learning/08_schedule_specification_file.md) · [practice](04_practice/08_schedule_specification_file.toml) | `01_learning/08_schedule_specification_file.md` | reviewed |
| 09 | [From schedule specification to configuration values](01_learning/09_from_schedule_to_configuration_values.md) · [practice](04_practice/09_from_schedule_to_configuration_values.toml) | `01_learning/09_from_schedule_to_configuration_values.md` | reviewed |
| 10 | [Generated task bodies: what runs inside a task](01_learning/10_generated_task_bodies.md) · [practice](04_practice/10_generated_task_bodies.toml) | `01_learning/10_generated_task_bodies.md` | reviewed |
| 11 | [Rate division inside a task](01_learning/11_rate_division_inside_a_task.md) · [practice](04_practice/11_rate_division_inside_a_task.toml) | `01_learning/11_rate_division_inside_a_task.md` | reviewed |
| 12 | [Engine-synchronous tasks](01_learning/12_engine_synchronous_tasks.md) · [practice](04_practice/12_engine_synchronous_tasks.toml) | `01_learning/12_engine_synchronous_tasks.md` | reviewed |
| 13 | [Init, shutdown and special tasks](01_learning/13_init_shutdown_and_special_tasks.md) · [practice](04_practice/13_init_shutdown_and_special_tasks.toml) | `01_learning/13_init_shutdown_and_special_tasks.md` | reviewed |
| 14 | [Runtime and stack measurement](01_learning/14_runtime_and_stack_measurement.md) · [practice](04_practice/14_runtime_and_stack_measurement.toml) | `01_learning/14_runtime_and_stack_measurement.md` | reviewed |
| 15 | [Reading the schedule report](01_learning/15_reading_the_schedule_report.md) · [practice](04_practice/15_reading_the_schedule_report.toml) | `01_learning/15_reading_the_schedule_report.md` | reviewed |

## In the Reference Package
- The numbers in the notes belong to one invented training project; [note 02](01_learning/02_os_configuration_values.md) shows it.
- The schedule specification is a `.neosched` file under `NeoConf/NeoOsShell`; forwarded values go to `_neofwd`; readable reports are `_neoout/neo_OsArSchedExtn_Report.html` and `_neoout/neo_OsArSchedExtn_NeoSched_Reduced.txt`.
- Task bodies are generated as `_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C<core>_<partition>1_<raster>.c`.
- The OS generator reads the scheduling extension's export (`_neoout/…_OsConfigExport_EcucValues.arxml`), not the hand-edited OS values; the export adds `OsTaskPeriod` and RTE counters and alarms.
- The kernel is generated into `_neogen/neobuild/filegroup/src_files/corepost` and linked from `RTAOS.a`; hardware-counter callbacks live in `NeoOs/neo_OsShell`.
- Mode, init, shutdown and slow-raster logic: `NeoConf/NeoOs/neo_OsShell/neo_OsShell_ModeM_Cfg.c`; engine-synchronous task link: `NeoESC/NeoESC_TaskLink`.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
