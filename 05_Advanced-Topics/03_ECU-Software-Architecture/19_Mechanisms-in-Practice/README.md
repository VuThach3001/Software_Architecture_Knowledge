# Mechanisms in Practice

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
The small mechanisms behind everyday tasks, each with numbers that you can calculate by hand. How does a raw value become a physical value? When is a fault stored? What blocks a function? Each note follows one invented example, the small fan ECU *FanDemo*, and ends with a way to find the mistake when something does not work.

The [Integration Recipes](../15_Integration-Recipes/README.md) say which files to change. The [End-to-End Flows](../13_End-to-End-Flows/README.md) say who calls whom. This topic explains what happens inside, and how to find out why it does not happen.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- Factor, offset and resolution
- Signal quality and substitute values
- Debouncing, fault states and blocked functions
- Sensor and actuator chains
- Power-stage diagnosis
- Values, routines and tests for the tester
- Consistent data between tasks and cores

## Map
```mermaid
flowchart LR
  A["01 Why a change<br/>has no effect"]
  B["02 Raw to physical"] --> C["03 Quality and<br/>substitute values"]
  C --> D["04 Stored fault"] --> E["05 Blocked function"]
  C --> F["06 Analog sensor<br/>07 SENT sensor"]
  E --> G["08 Actuator"] --> H["09 Power-stage faults<br/>10 Smart chips"]
  D --> I["11 Tester values<br/>13 OBD values"] --> J["12 Actuator and<br/>end-of-line tests"]
  K["14 Shared data"]
```
*Read 01 to 05 first. After that, sensors, actuators and diagnostics can be read in any order. Notes 01 and 14 help with every task.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name):

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Why a change has no effect](01_learning/01_why_a_change_has_no_effect.md) · [practice](04_practice/01_why_a_change_has_no_effect.toml) | `01_learning/01_why_a_change_has_no_effect.md` | reviewed |
| 02 | [From raw value to physical value](01_learning/02_raw_value_to_physical_value.md) · [practice](04_practice/02_raw_value_to_physical_value.toml) | `01_learning/02_raw_value_to_physical_value.md` | reviewed |
| 03 | [Signal quality and substitute values](01_learning/03_signal_quality_and_substitute_values.md) · [practice](04_practice/03_signal_quality_and_substitute_values.toml) | `01_learning/03_signal_quality_and_substitute_values.md` | reviewed |
| 04 | [From a bad signal to a stored fault](01_learning/04_from_bad_signal_to_stored_fault.md) · [practice](04_practice/04_from_bad_signal_to_stored_fault.toml) | `01_learning/04_from_bad_signal_to_stored_fault.md` | reviewed |
| 05 | [Find what blocks a function](01_learning/05_find_what_blocks_a_function.md) · [practice](04_practice/05_find_what_blocks_a_function.toml) | `01_learning/05_find_what_blocks_a_function.md` | reviewed |
| 06 | [An analog sensor, step by step](01_learning/06_analog_sensor_step_by_step.md) · [practice](04_practice/06_analog_sensor_step_by_step.toml) | `01_learning/06_analog_sensor_step_by_step.md` | reviewed |
| 07 | [A SENT sensor from the data sheet](01_learning/07_sent_sensor_from_the_data_sheet.md) · [practice](04_practice/07_sent_sensor_from_the_data_sheet.toml) | `01_learning/07_sent_sensor_from_the_data_sheet.md` | reviewed |
| 08 | [An actuator with position control](01_learning/08_actuator_with_position_control.md) · [practice](04_practice/08_actuator_with_position_control.toml) | `01_learning/08_actuator_with_position_control.md` | reviewed |
| 09 | [Power-stage faults and test pulses](01_learning/09_power_stage_faults_and_test_pulses.md) · [practice](04_practice/09_power_stage_faults_and_test_pulses.toml) | `01_learning/09_power_stage_faults_and_test_pulses.md` | reviewed |
| 10 | [Smart chips: registers and start-up](01_learning/10_smart_chip_registers_and_start_up.md) · [practice](04_practice/10_smart_chip_registers_and_start_up.toml) | `01_learning/10_smart_chip_registers_and_start_up.md` | reviewed |
| 11 | [Tester values and routines](01_learning/11_tester_values_and_routines.md) · [practice](04_practice/11_tester_values_and_routines.toml) | `01_learning/11_tester_values_and_routines.md` | reviewed |
| 12 | [Actuator tests and end-of-line tests](01_learning/12_actuator_and_end_of_line_tests.md) · [practice](04_practice/12_actuator_and_end_of_line_tests.toml) | `01_learning/12_actuator_and_end_of_line_tests.md` | reviewed |
| 13 | [OBD values and support bits](01_learning/13_obd_values_and_support_bits.md) · [practice](04_practice/13_obd_values_and_support_bits.toml) | `01_learning/13_obd_values_and_support_bits.md` | reviewed |
| 14 | [Share data between tasks and cores](01_learning/14_share_data_between_tasks_and_cores.md) · [practice](04_practice/14_share_data_between_tasks_and_cores.toml) | `01_learning/14_share_data_between_tasks_and_cores.md` | reviewed |

## In the Reference Package
- The mechanisms live in the packages `NeoComVeh`, `NeoSigQly`, `NeoDSMBas`, `NeoDSMApl`, `NeoDELib`, `NeoDEDia`, `NeoIoSrv`, `NeoIoExtDev`, `NeoSentStack`, `NeoComDia`, `NeoDiaBas`, `NeoDiaApl`, `NeoComEOL`, `NeoBswLib`.
- All example names, numbers, limits and times in this topic are invented. They are not values of the reference package.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
