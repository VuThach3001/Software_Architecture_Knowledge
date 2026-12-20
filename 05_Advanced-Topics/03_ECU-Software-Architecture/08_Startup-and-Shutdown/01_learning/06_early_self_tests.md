---
id: ecu-startup-and-shutdown-n-06-early-self-tests
title: Early self-tests
kind: concept
packages: [NeoSftyHw, NeoBootCtrl, NeoConf, NeoESM]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.3.2, 7.11.3" }
  code:
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_MemTestRam", symbols: [neof_NeoSftyHw_MemTestRam_Strtup, neof_NeoSftyHw_MemTestRam_ChkGtmVblRam, neof_NeoSftyHw_MemTestRam_TrigErrReactn] }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_HwLogicTest", symbols: [neof_NeoSftyHw_HwLogicTest_TriggerNBIST, neof_NeoSftyHw_HwLogicTest_TriggerABIST, neof_NeoSftyHw_HwLogicTest_Init] }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_MemTestNvm", symbols: [neof_NeoSftyHw_MemTestNvm_StrtUp_Hndlr] }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_CfgChk" }
status: reviewed
---

# Cornell Notes

## Topic: Early self-tests

### Cue Column
- Which hardware self-tests run before the OS, and which software only reads their results?
- Why are self-tests *triggered* early but *evaluated* later?
- Who keeps the offline memory self-test results safe across the boot stage's own tests?
- What does the flash test at start-up check, and what does it prepare for later?
- Why are the timer module's RAMs tested around its own init?
- How does a failed start-up test lead to a reset, and why not a reset loop?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  P["Power-on"] --> HB["Hardware BISTs"]
  HB --> SW["Software start-up checks"]
  SW --> EV{"All passed?"}
  EV -->|"yes"| GO["Continue start-up"]
  EV -->|"no"| SF["Safe state: error pin, reset"]
  classDef lib fill:#d9f2d9
  classDef hw fill:#e8e8e8
  class P,HB hw
  class SW,EV,GO,SF lib
```
*Latent faults in safety hardware are searched for at every start, before the hardware is trusted.*

Functional-safety standards (ISO 26262 part 5) ask that latent faults in hardware
safety mechanisms be found, usually at every start: a fault that sits silently in a
watchdog, an ECC decoder or a comparator would only show when it is needed. So an ECU
tests itself while nothing else depends on the hardware yet. Typical start-up tests:

| Test | What it covers | Usually run by |
|---|---|---|
| MBIST | RAM cells and their ECC | Hardware self-test controller |
| LBIST | Digital logic (scan chains) | Hardware self-test controller |
| Analog/other BISTs | Monitors, comparators, alarm paths | Hardware, triggered by software |
| Flash ECC and checksum | Program and data flash | Software |
| Configuration read-back | MPU, clocks, monitors | Software |

AUTOSAR does not specify self-tests. They fit into the pre-OS part of start-up, where
the EcuM lets the integrator add "any kind of pre-OS, low level initialisation code"
to the init blocks (SWS_ECUStateManager 7.3.2), and the EcuM itself ignores errors
during initialisation: each module reports and reacts on its own (7.11.3).

#### 2. In the Reference Package

```mermaid
flowchart LR
  subgraph Boot["Boot stage"]
    BM["Offline MBIST results saved in fixed RAM"]
    BL["LBIST option: off in this build"]
  end
  subgraph Main["neo_Main_Core0"]
    N["Trigger NBIST"]
    CK["MPU and firewall config check"]
    MR["Check MBIST results"]
    NV["Flash test start-up"]
    AB["Trigger ABIST, error-path check"]
  end
  subgraph Init["EcuM DriverInitOne"]
    GT["Timer-module RAM tests"]
    EH["Error handling init"]
    TE["Deferred error reaction"]
    HL["Evaluate BIST results"]
    CE["Config check, power-on handling"]
  end
  BM --> MR
  N --> HL
  AB --> HL
  MR --> TE
  Boot --> Main --> Init
  classDef lib fill:#d9f2d9
  classDef boot fill:#fff3b0
  classDef svc fill:#e6d9ff
  class BM,BL boot
  class N,CK,MR,NV,AB lib
  class GT,EH,TE,HL,CE svc
```
*Read the arrows between columns: tests are started in the boot stage or in `neo_Main_Core0`, and their results are judged in the EcuM init list once error handling exists.*

All tests live in the safety hardware package `NeoSftyHw` (functional components named
`neof_NeoSftyHw_<Name>`). The order is fixed by two places: the per-core entry
`NeoConf/NeoBswLib/neo_Main/neo_Main_Cfg_<Device>.c` (note 03) and the EcuM init list
`_neoout/EcuM_Cfg_Startup.c` (note 07).

##### In the boot stage
Boot control can run a logic BIST at start-up; this build configures it off, and the
option to skip it with a debugger attached is on. The hardware's offline memory BISTs
run before software. Their results would be overwritten when the boot stage runs its
own online BISTs, so boot control **copies them to fixed RAM first**; the application
later restores them from there (comment in `neof_NeoSftyHw_MemTestRam`).

##### In `neo_Main_Core0`
1. `neof_NeoSftyHw_HwLogicTest_TriggerNBIST` right after the first core barrier: starts a
   short hardware test (the source allows about 15 µs for it).
2. After setting up the hypervisor MPU and the firewall, `neof_NeoSftyHw_CfgChk_HypCoreMPU_Init`
   and `…_Firewall_Init` check the configuration at once. On a mismatch they request the
   reset `NEO_RESET_NEOF_NEOSFTYHW_CFGCHK_FAILED` (if that reaction is configured); either
   way they mark the check as executed.
3. After RAM init: `neof_NeoSftyHw_MemTestRam_Strtup` checks the offline MBIST results —
   end flags and status per memory, the self-test controller's error status, the
   memory error unit's entries for system and peripheral RAM, and generic status
   registers. Some memories are deliberately excluded because of documented silicon
   errata.
4. `neof_NeoSftyHw_MemTestNvm_StrtUp_Hndlr`: looks at flash ECC errors already reported and
   finds, through an extra link chain in the application's info table, the checksum
   blocks that the cyclic flash test will check later.
5. Before `EcuM_Init`: `neof_NeoSftyHw_HwLogicTest_TriggerABIST` (the source allows about
   3.5 ms for completion) and a second `HwLogicTest` function that checks the alarm path
   from the error collection logic to the fault collection unit.

##### In the EcuM init list (core 0)
- Around `neo_Gtm_Init` (the timer module): `neof_NeoSftyHw_MemTestRam_ChkGtmVblRam`
  writes and reads patterns in its variable RAM before init; `…_ChkGtmCodRam` compares
  its code RAM with the flash copy after init.
- `neof_NeoSftyHw_ErrMngtModlSw_Init`, `neof_NeoSftyHw_ErrHndlg_Init`: error handling becomes
  available.
- `neof_NeoSftyHw_MemTestRam_TrigErrReactn`: the **deferred reaction** to anything the RAM
  test found earlier; its description calls it the start-up error reaction and says it
  belongs in the EcuM driver init list.
- `neof_NeoSftyHw_HwLogicTest_Init`: evaluates the BIST results.
- `neof_NeoSftyHw_CfgChk_EcuM_Init` and `neof_NeoSftyHw_ErrHndlgSrv_PwrOnRst_Hdl`.

> [!NOTE]
> Trigger early, evaluate late. A hardware test runs in parallel with start-up, and an
> error reaction needs error handling, NvM and sometimes an error pin. So the reference
> package starts tests as early as possible and judges them in the init list.

##### Reaction to a failure
`neof_NeoSftyHw_HwLogicTest_Init` (`NeoSftyHw/neof_NeoSftyHw_HwLogicTest`) works like this:
1. It clears its error status (a power-on-cleared variable) at every start, so the
   evaluation is fail-safe.
2. It copies a destructive-reset request from temperature monitoring into that status
   and then clears the request, to **avoid continuous destructive resets**.
3. If a BIST failed, it asks the error-handling service for a power-on reset
   (`neof_NeoSftyHw_ErrHndlgSrv_ReqPwrOnRst`).
4. It releases the error pin and marks itself as executed.

The execution flags live in a section commented as "not cleared for any reset". The
cyclic `neof_NeoSftyHw_HwLogicTest_Proc` (10 ms) later checks that the init functions ran in
order; if not, it activates the error pin and requests the reset
`NEO_RESET_NEOF_NEOSFTYHW_HWLOGICTEST_INIORDER`.

#### 3. Worked Example
A RAM cell fails the offline MBIST after a power-on:
1. The hardware runs the offline MBIST; boot control saves its results to fixed RAM and
   runs its own steps.
2. `neof_NeoSftyHw_MemTestRam_Strtup` restores the results and finds the failing memory's
   end flag wrong; it stores the failure information and continues start-up.
3. In `EcuM_AL_DriverInitOne`, once error handling is initialised,
   `neof_NeoSftyHw_MemTestRam_TrigErrReactn` triggers the configured reaction.
4. The configured reaction runs with error handling available, instead of a silent hang
   in the middle of RAM init.

#### 4. Elsewhere

| Approach | Where tests run | Notes |
|---|---|---|
| Reference package | Boot stage + `neo_Main_Core0` + init list | Tests split by when results and reactions are possible |
| Vendor safety libraries | Called from startup code or a dedicated init task | Often a fixed list per device, with a safety manual |
| Small MCU without BIST hardware | Software March tests on RAM, CRC over flash | Runtime cost is large, so often only at power-on |
| AUTOSAR | Not standardised; `EcuM_AL_DriverInitZero/One` callouts | Errors handled by the modules themselves |

**Related**
- [Watchdog stack (general)](../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md), [Watchdog (MCU basics)](../../../../02_Software/03_Microcontrollers/05_Watchdog/README.md)
- [03 Jump table and per-core entry](03_jump_table_and_per_core_entry.md), [07 State manager init lists](07_state_manager_init_lists.md)
- Package pages: [Infrastructure atlas (NeoSftyHw)](../../18_Package-Atlas/12_Infrastructure/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
