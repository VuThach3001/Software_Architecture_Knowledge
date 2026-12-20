# Startup and Shutdown

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
From reset to the first task and back to power-off: boot control, per-core entry, RAM initialisation, reset reasons, early self-tests, EcuM init lists, OS start, the mode manager, system control, after-run and trap logging.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:
- 📄 AUTOSAR specifications:
  - `AUTOSAR_SWS_ECUStateManager.pdf` — ModeManagement (R19-11)
  - `AUTOSAR_SWS_BSWModeManager.pdf` — ModeManagement (R19-11)
  - `AUTOSAR_SWS_OS.pdf` — SystemServices (R19-11)

## Key Concepts
- Reset vector and boot control blocks
- Jump table and per-core entry functions
- RAM initialisation by init class
- Reset reasons and trap log
- Early self-tests
- EcuM driver init lists
- StartOS and StartupTwo
- BswM
- Main relay, terminal 15, after-run
- Shutdown
- Reset loop detection and staying in the bootloader
- Cross-core wait points and barriers during start-up
- Trigger self-tests early, evaluate them late

## Map

```mermaid
flowchart TD
  N01["Reset vector to boot control"] --> N02["Boot control blocks"]
  N02 --> N03["Jump table and per-core entry"]
  N03 --> N04["RAM initialisation"]
  N03 --> N05["Reset reasons"]
  N05 --> N04
  N03 --> N06["Early self-tests"]
  N04 --> N07["State manager init lists"]
  N06 --> N07
  N07 --> N08["Starting the OS"]
  N08 --> N09["Startup two and mode manager"]
  N09 --> N10["System control, power and terminal 15"]
  N10 --> N11["Shutdown and after-run"]
  N05 --> N12["Trap logging"]
  N12 --> N07
  classDef boot fill:#fff3b0
  classDef lib fill:#d9f2d9
  classDef svc fill:#e6d9ff
  classDef os fill:#e0e0e0
  class N01,N02 boot
  class N03,N04,N05,N06,N12 lib
  class N07,N09,N10,N11 svc
  class N08 os
```
*Read top to bottom for start-up; notes 10 and 11 cover the way back to power-off, and trap logging links a crash to the next start.*

![Power-on to first task, step by step](01_learning/assets/01_reset_vector_to_boot_control-power-on-to-first-task.svg)

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Reset vector to boot control](01_learning/01_reset_vector_to_boot_control.md) · [practice](04_practice/01_reset_vector_to_boot_control.toml) | `01_learning/01_reset_vector_to_boot_control.md` | reviewed |
| 02 | [Boot control blocks](01_learning/02_boot_control_blocks.md) · [practice](04_practice/02_boot_control_blocks.toml) | `01_learning/02_boot_control_blocks.md` | reviewed |
| 03 | [Jump table and per-core entry](01_learning/03_jump_table_and_per_core_entry.md) · [practice](04_practice/03_jump_table_and_per_core_entry.toml) | `01_learning/03_jump_table_and_per_core_entry.md` | reviewed |
| 04 | [RAM initialisation](01_learning/04_ram_initialisation.md) · [practice](04_practice/04_ram_initialisation.toml) | `01_learning/04_ram_initialisation.md` | reviewed |
| 05 | [Reset reasons](01_learning/05_reset_reasons.md) · [practice](04_practice/05_reset_reasons.toml) | `01_learning/05_reset_reasons.md` | reviewed |
| 06 | [Early self-tests](01_learning/06_early_self_tests.md) · [practice](04_practice/06_early_self_tests.toml) | `01_learning/06_early_self_tests.md` | reviewed |
| 07 | [State manager init lists](01_learning/07_state_manager_init_lists.md) · [practice](04_practice/07_state_manager_init_lists.toml) | `01_learning/07_state_manager_init_lists.md` | reviewed |
| 08 | [Starting the OS](01_learning/08_starting_the_os.md) · [practice](04_practice/08_starting_the_os.toml) | `01_learning/08_starting_the_os.md` | reviewed |
| 09 | [Startup two and mode manager](01_learning/09_startup_two_and_mode_manager.md) · [practice](04_practice/09_startup_two_and_mode_manager.toml) | `01_learning/09_startup_two_and_mode_manager.md` | reviewed |
| 10 | [System control, power and terminal 15](01_learning/10_system_control_power_and_terminal_15.md) · [practice](04_practice/10_system_control_power_and_terminal_15.toml) | `01_learning/10_system_control_power_and_terminal_15.md` | reviewed |
| 11 | [Shutdown and after-run](01_learning/11_shutdown_and_after_run.md) · [practice](04_practice/11_shutdown_and_after_run.toml) | `01_learning/11_shutdown_and_after_run.md` | reviewed |
| 12 | [Trap logging](01_learning/12_trap_logging.md) · [practice](04_practice/12_trap_logging.toml) | `01_learning/12_trap_logging.md` | reviewed |

## In the Reference Package
- Per-core entry functions `neo_Main_Core0` … `neo_Main_Core5` (configured in `NeoConf/NeoBswLib/neo_Main`) initialise RAM, reset handling and the MPU, run self-tests and call `EcuM_Init`.
- Driver init order is generated into `_neoout/EcuM_Cfg_Startup.c`: error tracer, system control (first init), timer module, watchdog, watchdog interface, DMA, serial link, SPI, ADC, MCU, port, DIO, watchdog manager, flash, PWM, ICU, … flash emulation, NvM and more (123 calls on core 0).
- Most of these init calls go through the MPU context wrapper of `NeoSftyHw` (`…_neof_NeoSftyHw_MpuCntxtWrpr_Wrapped`).
- Boot control (`NeoBootCtrl/neo_NeoBootCtrl`) ships prebuilt hex parts per device plus a generated configuration block; it starts the customer bootloader block by memory-layout block id and function id, and the application's info table points to `neo_Main_JumpTable_cau32`.
- RAM is initialised per core from generated set/copy tables in four classes (each reset, software reset, trap reset, power-on), chosen by the reset type from `neo_Reset`.
- `neo_Reset` numbers resets in five groups (hardware, boot stage, traps, application soft and software resets), stores software reset ids with a complement, and detects reset loops.
- `EcuM_Init` starts the slave cores before the driver init lists; `NvM_ReadAll` and the communication stacks run before `StartOS`; `EcuM_StartupTwo` is called from the OS `StartupHook`.
- The ECU life cycle is system control's `neo_SyC_States` (BOOT … DRIVE, POSTDRIVE, SHUTDOWN); the BswM handles only communication modes.
- The OS is never shut down: after the cores meet in the shutdown syncs, the OS shell on core 0 calls `EcuM_OnGoOffTwo` and `EcuM_AL_SwitchOff`; the main relay opens (only with terminal 15 off) and the software waits for the supply to fail.
- Traps are logged by `neo_TrapLog_Handler` into power-on-cleared RAM (which a trap reset does not clear), copied into a saved-zone RAM mirror during the next start, and written to NvM from a 50 ms task.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
