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
- About 97 tasks, 80 ISRs and 12 OS applications on six cores
- Task name = core + partition + raster
- Schedule specification with about 5,500 process entries
- Schedule → configuration values → RTE task bodies
- Rate division inside a task
- Engine-synchronous tasks
- Init, shutdown and background tasks
- Runtime and stack measurement

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | OS package tour | `01_learning/01_os_package_tour.md` | planned |
| 02 | OS configuration values | `01_learning/02_os_configuration_values.md` | planned |
| 03 | Generated kernel and headers | `01_learning/03_generated_kernel_and_headers.md` | planned |
| 04 | Task naming core partition raster | `01_learning/04_task_naming_core_partition_raster.md` | planned |
| 05 | OS applications per core | `01_learning/05_os_applications_per_core.md` | planned |
| 06 | Target port layer | `01_learning/06_target_port_layer.md` | planned |
| 07 | Processes and rasters | `01_learning/07_processes_and_rasters.md` | planned |
| 08 | Schedule specification file | `01_learning/08_schedule_specification_file.md` | planned |
| 09 | From schedule to configuration values | `01_learning/09_from_schedule_to_configuration_values.md` | planned |
| 10 | Generated task bodies | `01_learning/10_generated_task_bodies.md` | planned |
| 11 | Rate division inside a task | `01_learning/11_rate_division_inside_a_task.md` | planned |
| 12 | Engine synchronous tasks | `01_learning/12_engine_synchronous_tasks.md` | planned |
| 13 | Init shutdown and special tasks | `01_learning/13_init_shutdown_and_special_tasks.md` | planned |
| 14 | Runtime and stack measurement | `01_learning/14_runtime_and_stack_measurement.md` | planned |
| 15 | Reading the schedule report | `01_learning/15_reading_the_schedule_report.md` | planned |

## In the Reference Package
- The schedule specification is a `.tisched` file under `Conf/OS_Shell`; forwarded values go to `_fwd`; readable reports are `_out/rba_OsArSchedExtn_Report.html` and `_out/rba_OsArSchedExtn_TISched_Reduced.txt`.
- Task bodies are generated as `_gen/swb/filegroup/src_files/rtegen/OS_<core><partition>1_<raster>_Task.c`.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
