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

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Reset vector to boot control | `01_learning/01_reset_vector_to_boot_control.md` | planned |
| 02 | Boot control blocks | `01_learning/02_boot_control_blocks.md` | planned |
| 03 | Jump table and per core entry | `01_learning/03_jump_table_and_per_core_entry.md` | planned |
| 04 | RAM initialisation | `01_learning/04_ram_initialisation.md` | planned |
| 05 | Reset reasons | `01_learning/05_reset_reasons.md` | planned |
| 06 | Early self tests | `01_learning/06_early_self_tests.md` | planned |
| 07 | State manager init lists | `01_learning/07_state_manager_init_lists.md` | planned |
| 08 | Starting the OS | `01_learning/08_starting_the_os.md` | planned |
| 09 | Startup two and mode manager | `01_learning/09_startup_two_and_mode_manager.md` | planned |
| 10 | System control power and terminal 15 | `01_learning/10_system_control_power_and_terminal_15.md` | planned |
| 11 | Shutdown and after run | `01_learning/11_shutdown_and_after_run.md` | planned |
| 12 | Trap logging | `01_learning/12_trap_logging.md` | planned |

## In the Reference Package
- Per-core entry functions `rba_Main_Core0` … `rba_Main_Core5` (configured in `Conf/BswLib/rba_Main`) initialise RAM, reset handling and the MPU, run self-tests and call `EcuM_Init`.
- Driver init order is generated into `EcuM_Cfg_Startup.c`: watchdog, error tracer, system control, timer module, watchdog interface, DMA, SPI, ADC, MCU, port, DIO, watchdog manager, flash, PWM, ICU, flash emulation, NvM and more.
- Each init call is wrapped by the MPU context wrapper of `SftyHw`.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
