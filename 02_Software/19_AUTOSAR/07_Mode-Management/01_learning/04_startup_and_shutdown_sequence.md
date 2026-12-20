---
id: ar-mode-management-n-04-startup-and-shutdown-sequence
title: Startup and shutdown sequence
kind: flow
packages: [NeoESM, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.1.2, 7.3, 7.3.1, 7.3.2, 7.3.3, 7.3.5, 7.3.6, 7.3.7, 7.4, 7.4.1, 7.4.2, 7.9.5, 7.9.6, 7.11.3, 8.3.2.1" }
    - { release: R19-11, document: EXP_ModeManagementGuide, section: "3.3.2, 3.3.3, 3.3.4, 3.3.5" }
    - { release: R19-11, document: SWS_COMManager, section: "5.5" }
  code:
    - { package: NeoESM, path: "NeoESM/EcuM", symbols: [EcuM_Startup.c, EcuM_StartupTwo, EcuM_MainFunction.c] }
    - { package: configuration_output, path: "_neoout", symbols: [EcuM_Cfg_Startup.c, EcuM_Cfg_Shutdown.c, NvM_ReadAll, NvM_WriteAll] }
    - { package: NeoConf, path: "NeoConf/SWAdp/swadp.c", symbols: [Rte_Start] }
    - { package: NeoConf, path: "NeoConf/NeoOs/neo_OsShell/neo_OsShell_Hooks_Cfg.c", symbols: [ShutdownOS, ShutdownAllCores] }
status: draft
---

# Cornell Notes

## Topic: Startup and shutdown sequence

### Cue Column
- What must already have happened when `EcuM_Init` is called?
- What runs in StartPreOS, in which order, and why should it be short?
- How does the EcuM get control back after `StartOS`?
- What are the four steps of StartPostOS?
- Which BSW is initialised in the UP phase, by whom, and in which order?
- Who decides to shut down, and what runs in OffPreOS and OffPostOS?
- How do the cores of a multicore ECU start and stop together?
- What happens to a wakeup that arrives during shutdown?

### Notes Section

#### 1. Essence

![The ECU life cycle in nine steps: reset, StartPreOS, StartOS, StartPostOS, BswM start-up, run, decision to go down, OffPreOS, OffPostOS](assets/04_startup_and_shutdown_sequence-ecu-life-cycle.svg)

*Read the snake 1 → 9. Step 1 is boot code, steps 2–4 belong to the EcuM, steps 5–7 to the BswM's rules, steps 8–9 to the EcuM again: the EcuM opens and closes, the BswM does the middle.*

```mermaid
gantt
  title Start-up in the standard (relative order, not real times)
  dateFormat X
  axisFormat %s
  section Before EcuM
  Reset and C start-up code          :a1, 0, 2s
  section StartPreOS (EcuM_Init)
  Init block 0 (DET, no config)      :b1, after a1, 1s
  Post-build config and check        :b2, after b1, 1s
  Init block I (MCU, port, GPT, Wdg) :b3, after b2, 3s
  Reset reason, target, StartOS      :b4, after b3, 1s
  section StartPostOS (EcuM_StartupTwo)
  SchM_Start, BswM_Init, SchM_Init   :c1, after b4, 1s
  section UP (BswM rules)
  NvM_Init and NvM_ReadAll           :d1, after c1, 3s
  Comm stacks, Dcm, Dem, ComM        :d2, after d1, 3s
  Rte_Start, SW-Cs run               :d3, after d2, 3s
```
*The standard keeps the pre-OS part small and moves the heavy work — reading NvM, starting communication and the RTE — into the UP phase under BswM control.*

##### Start-up
**Before `EcuM_Init`** the MCU is minimally set up: a stack exists and C variables are
initialised (SWS_ECUStateManager 7.3.1). The boot path to that point is hardware- and
toolchain-specific.

**StartPreOS** is what `EcuM_Init` does, in this order (7.3.2): program interrupt priorities
(optional callout), *init block 0* (`EcuM_AL_DriverInitZero`: modules that need no post-build
data), determine the post-build configuration and check its consistency (`EcuM_ErrorHook` if
it fails), *init block I* (`EcuM_AL_DriverInitOne`), read the reset reason and map it to a
wakeup source, select the default shutdown target, the optional loop-detection callout, and
finally `StartOS`. The standard asks to keep it short: drivers belong in UP where possible,
and only category I interrupts — those that need no OS — may be used (7.3.2). The recommended
blocks put the DET (and Dem pre-init) in block 0 and MCU, port, GPT, watchdog, WdgM, ADC, ICU,
PWM and OCU drivers in block I (7.3.5). The DET is initialised before all other drivers if any
module reports development errors, but not started by the EcuM (7.3.6). Return values of
init calls are ignored: each module reports its own errors (7.11.3).

**`StartOS` does not return.** To get control back, the integrator configures an autostart
task whose first action is `EcuM_StartupTwo` (7.3). That runs **StartPostOS** (7.3.3):
`SchM_Start`, `BswM_Init`, `SchM_Init`, `SchM_StartTiming`. From here the ECU is in **UP**.

**The UP phase start-up is integration work** (7.1.2, 7.3.7). The BswM initialises the rest,
either through the EcuM's generated `EcuMDriverInitListBswM` or through its own rules. At
that point there is no memory stack, no communication and no RTE. The integrator triggers
`NvM_Init` and `NvM_ReadAll`; NvM tells the BswM when it is done, and only then are Com, Dem
and FiM initialised; the RTE starts after NvM and Com (7.1.2). ComM in particular expects NvM
to be ready when it initialises (SWS_COMManager 5.5). The guide shows the matching rules: one
rule initialises the memory drivers and starts `NvM_ReadAll`, a second one fires on "ReadAll
finished", initialises the communication and diagnostic stacks and starts the RTE
(EXP_ModeManagementGuide 3.3.2).

**Multicore** (7.9.5): the master EcuM starts the other cores after init block I; each core
then calls `EcuM_Init` itself. The OS synchronises all cores before the start-up hooks and
again before the first tasks. StartPostOS runs on every core, and each EcuM initialises its
core's BswMs; one BswM per partition starts the RTE there.

##### Shutdown
```mermaid
sequenceDiagram
  participant B as BswM
  participant E as EcuM
  participant O as OS
  participant H as Integration code
  Note over B: rules: no RUN request left
  B->>B: Rte_Stop, ComM_DeInit, NvM_WriteAll
  B->>E: EcuM_SelectShutdownTarget(OFF or RESET)
  B->>E: EcuM_GoDownHaltPoll
  Note over E: OffPreOS
  E->>H: EcuM_OnGoOffOne
  E->>B: BswM_Deinit, then SchM_Deinit
  E->>E: pending wakeups? then target RESET
  E->>O: ShutdownOS (ShutdownAllCores on multicore)
  O->>E: ShutdownHook calls EcuM_Shutdown
  Note over E: OffPostOS
  E->>H: EcuM_OnGoOffTwo
  E->>H: EcuM_AL_SwitchOff or EcuM_AL_Reset
```
*Shutdown mirrors start-up: the BswM empties the UP phase, the EcuM runs one part with and one part without the OS.*

The decision to go down is a BswM rule. In the guide's example the ECU runs while a SW-C
requests it; then the rules disable communication, wait until every ComM channel has no
pending request, stop Dem, the RTE and ComM, start `NvM_WriteAll`, and when the write
finishes record the shutdown cause and call the EcuM (EXP 3.3.3, 3.3.4). The guide still
uses the older names `EcuM_GoDown` and `EcuM_GoHalt`; in R19-11 the single entry is
`EcuM_GoDownHaltPoll`, acting on the target chosen before (8.3.2.1). Sleep uses the same
path with target SLEEP (EXP 3.3.5).

**OffPreOS** (7.4.1): `EcuM_OnGoOffOne`, `BswM_Deinit`, `SchM_Deinit`, a check for pending
wakeups — if there are any, the target becomes RESET so the ECU restarts at once — and last
`ShutdownOS`. The OS calls its shutdown hook, which must call `EcuM_Shutdown`. **OffPostOS**
(7.4.2): `EcuM_OnGoOffTwo`, then `EcuM_AL_Reset` or `EcuM_AL_SwitchOff`. Neither returns. On
multicore ECUs all cores shut down together: slave EcuMs de-initialise their BswM and SchM
and signal the master, which waits for all of them and then calls `ShutdownAllCores`
(7.9.6).

#### 2. In the Reference Package

| Step | Standard | Reference package | Deep dive |
|---|---|---|---|
| Heavy init | UP phase, BswM | Pre-OS: `NvM_ReadAll` and the comm stacks are in the EcuM list in `_neoout/EcuM_Cfg_Startup.c` | [07](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/07_state_manager_init_lists.md) |
| StartPostOS | 4 calls | `EcuM_StartupTwo` (`NeoESM/EcuM/EcuM_Startup.c`): `BswM_Init` on the start-up core, `SchM_Init` on every core; no `SchM_Start`, no `SchM_StartTiming` | [09](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/09_startup_two_and_mode_manager.md) |
| RTE start | BswM action | `Rte_Start` in `NeoConf/SWAdp/swadp.c`, run as an init-task process | [09](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/09_startup_two_and_mode_manager.md) |
| Decide to go down | BswM rules | System control's state machine | [10](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/10_system_control_power_and_terminal_15.md) |
| `NvM_WriteAll` | UP, before OffPreOS | In `EcuM_OnGoOffTwo` (`_neoout/EcuM_Cfg_Shutdown.c`) | [11](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md) |
| OS end | `ShutdownOS` / `ShutdownAllCores` | Not used: the OS shell hooks say so in `NeoConf/NeoOs/neo_OsShell/neo_OsShell_Hooks_Cfg.c` | [11](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md) |

The EcuM *module* still contains the standard path: `NeoESM/EcuM/EcuM_MainFunction.c` calls
`EcuM_OnGoOffOne`, `BswM_Deinit`, `SchM_Deinit` and `ShutdownAllCores` or `ShutdownOS`. The
project never enters it: apart from the BswM's (unconfigured) action, no code calls
`EcuM_GoDownHaltPoll`. OS start on all six cores is covered in
[08 Starting the OS](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/08_starting_the_os.md).

#### 3. Worked Example
A CAN wakeup arrives while a standard ECU is in OffPreOS (7.4, 7.4.1):
1. The BswM has already stopped the RTE, written NvM and called `EcuM_GoDownHaltPoll` with
   target OFF.
2. `EcuM_OnGoOffOne`, `BswM_Deinit` and `SchM_Deinit` run. The CAN driver's wakeup
   detection has set the event, so `EcuM_GetPendingWakeupEvents` is not empty.
3. The EcuM changes the target to RESET with the default reset mode (7.4.1), then calls
   `ShutdownOS`. The shutdown is finished, not aborted (SWS_EcuM_02756).
4. OffPostOS calls `EcuM_OnGoOffTwo` and `EcuM_AL_Reset`. The ECU starts again from step 1;
   `EcuM_Init` maps the reset reason to a wakeup source, and the wakeup is validated in UP.

> [!WARNING]
> Without this check a wakeup that arrives after the "go down" decision would be lost and
> the ECU would switch itself off while the network wants it. That is why the check is the
> last action before `ShutdownOS`.

#### 4. Elsewhere

| Stage | AUTOSAR Classic | FreeRTOS | Zephyr | Linux |
|---|---|---|---|---|
| Before the OS | StartPreOS init blocks | `main()`: hardware init, create tasks | `SYS_INIT` levels PRE_KERNEL_1 and _2 | Bootloader, kernel early init |
| OS start | `StartOS`, never returns | `vTaskStartScheduler`, never returns | Kernel starts the main thread | Kernel starts PID 1 |
| Rest of start-up | BswM rules, RTE start | Application tasks | POST_KERNEL and APPLICATION levels | systemd units by dependency |
| Shutdown | BswM rules → OffPreOS → OffPostOS | Not defined by the kernel | `sys_reboot`; power-off is SoC- or board-specific (to verify) | systemd stops units in reverse order, then power-off |

AUTOSAR Adaptive replaces this fixed sequence with Execution Management, which starts and
stops processes for each requested machine or function-group state (to verify). The Classic
idea that survives is the split between a small fixed part without an OS and a configurable
part with one.

**Related**
- [01 ECU state manager](01_ecu_state_manager.md) · [02 BSW mode manager](02_bsw_mode_manager.md) · [03 Communication manager](03_communication_manager.md)
- [Main functions and init (BSW General)](../../05_BSW-General/01_learning/05_main_functions_and_init.md)
- Advanced: [07](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/07_state_manager_init_lists.md), [08](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/08_starting_the_os.md), [09](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/09_startup_two_and_mode_manager.md), [10](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/10_system_control_power_and_terminal_15.md), [11](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
