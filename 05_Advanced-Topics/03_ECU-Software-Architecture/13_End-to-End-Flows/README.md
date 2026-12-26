# End-to-End Flows

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
Ten traces through the whole stack. Each follows one piece of data or one event across packages, files and tasks. Each note answers the question: where would I look if the value is wrong here?

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- Sensor to actuator
- CAN signal in and out
- Fault to DTC to tester
- NV data to flash
- Process from schedule to task
- Calibration parameter to A2L and hex
- Power-on to first task
- Shutdown and after-run
- Diagnostic request to response

## Map

```mermaid
flowchart TB
  subgraph BT["Build time"]
    N6["06 Process<br/>to task"]
    N7["07 Parameter<br/>to A2L and hex"]
  end
  subgraph LC["Life of the ECU"]
    N8["08 Power on"] --> N9["09 Shutdown"]
    N9 --> N5["05 NV data<br/>to flash"]
    N5 -.->|"next start"| N8
  end
  subgraph RT["While driving"]
    N1["01 Sensor<br/>to actuator"]
    N2["02 CAN in"]
    N3["03 CAN out"]
    N4["04 Fault to DTC"] --> N10["10 Diagnostic<br/>request"]
  end
  BT --> LC
  LC --> RT
  classDef bt fill:#ffe4b3,color:#4a3510
  classDef lc fill:#e6d9ff,color:#302448
  classDef rt fill:#cfe8ff,color:#152f43
  class N6,N7 bt
  class N8,N9,N5 lc
  class N1,N2,N3,N4,N10 rt
```
*Start with note 01. The coolant temperature and the learned injector factor of that note come back in several others.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). All notes are drafts:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Sensor to actuator](01_learning/01_sensor_to_actuator.md) · [practice](04_practice/01_sensor_to_actuator.toml) | `01_learning/01_sensor_to_actuator.md` | reviewed |
| 02 | [CAN signal bus to application](01_learning/02_can_signal_bus_to_application.md) · [practice](04_practice/02_can_signal_bus_to_application.toml) | `01_learning/02_can_signal_bus_to_application.md` | reviewed |
| 03 | [CAN signal application to bus](01_learning/03_can_signal_application_to_bus.md) · [practice](04_practice/03_can_signal_application_to_bus.toml) | `01_learning/03_can_signal_application_to_bus.md` | reviewed |
| 04 | [Fault to DTC to tester](01_learning/04_fault_to_dtc_to_tester.md) · [practice](04_practice/04_fault_to_dtc_to_tester.toml) | `01_learning/04_fault_to_dtc_to_tester.md` | reviewed |
| 05 | [NV data write to flash](01_learning/05_nv_data_write_to_flash.md) · [practice](04_practice/05_nv_data_write_to_flash.toml) | `01_learning/05_nv_data_write_to_flash.md` | reviewed |
| 06 | [Process from schedule to task](01_learning/06_process_from_schedule_to_task.md) · [practice](04_practice/06_process_from_schedule_to_task.toml) | `01_learning/06_process_from_schedule_to_task.md` | reviewed |
| 07 | [Calibration parameter to A2L and hex](01_learning/07_calibration_parameter_to_a2l_and_hex.md) · [practice](04_practice/07_calibration_parameter_to_a2l_and_hex.toml) | `01_learning/07_calibration_parameter_to_a2l_and_hex.md` | reviewed |
| 08 | [Power on to first task](01_learning/08_power_on_to_first_task.md) · [practice](04_practice/08_power_on_to_first_task.toml) | `01_learning/08_power_on_to_first_task.md` | reviewed |
| 09 | [Shutdown and after run](01_learning/09_shutdown_and_after_run.md) · [practice](04_practice/09_shutdown_and_after_run.toml) | `01_learning/09_shutdown_and_after_run.md` | reviewed |
| 10 | [Diagnostic request to response](01_learning/10_diagnostic_request_to_response.md) · [practice](04_practice/10_diagnostic_request_to_response.toml) | `01_learning/10_diagnostic_request_to_response.md` | reviewed |

## In the Reference Package
- Each flow crosses several packages of the atlas. The front matter of each note lists the files to open.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
