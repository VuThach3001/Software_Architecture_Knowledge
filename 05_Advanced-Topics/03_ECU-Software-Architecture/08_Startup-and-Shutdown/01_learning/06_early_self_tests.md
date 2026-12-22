---
id: ecu-startup-and-shutdown-n-06-early-self-tests
title: Early self-tests
kind: concept
packages: [NeoSftyHw, NeoConf, NeoESM]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.3.2, 7.11.3" }
    - { release: R19-11, document: SWS_CoreTest, section: "4.1, 7.1" }
    - { release: R19-11, document: SWS_RAMTest, section: "4.2, 7.5, 8.3.16" }
    - { release: R19-11, document: SWS_FlashTest, section: "7.1, 8.3.14" }
    - { release: R19-11, document: SWS_MemoryMapping, section: "7.2.1" }
  code:
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_MemTestRam" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_HwLogicTest" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_MemTestNvm" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_CfgChk" }
status: reviewed
---

# Cornell Notes

## Topic: Early self-tests

### Cue Column
- What is a latent fault, and why is the start a good moment to look for it?
- Which start-up tests does the chip run itself, and which does software run?
- Which three test modules does AUTOSAR specify, and what does each of them test?
- Why are self-tests *triggered* early but *evaluated* later?
- What is the difference between a destructive and a non-destructive RAM test?
- Why does a start-up test need a plan for a failed result?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  P["Power-on"] --> HB["Hardware BISTs"]
  HB --> SW["Software start-up checks"]
  SW --> EV{"All passed?"}
  EV -->|"yes"| GO["Continue start-up"]
  EV -->|"no"| SF["Defined reaction"]
  classDef lib fill:#d9f2d9
  classDef hw fill:#e8e8e8
  class P,HB hw
  class SW,EV,GO,SF lib
```
*The general idea: latent faults in safety hardware are searched for at the start, before the hardware is trusted.*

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

AUTOSAR covers a part of this with three driver modules:

| Module | Tests | Modes |
|---|---|---|
| Core Test | Registers, arithmetic unit, interrupts, memory protection unit, cache control (SWS_CoreTest 7.1) | Foreground, background |
| RAM Test | RAM cells, block by block (SWS_RAMTest 7.5) | Foreground, background |
| Flash Test | Flash blocks (SWS_FlashTest 7.1) and the ECC circuit (8.3.14) | Foreground, background |

A *foreground* test runs in one call. A *background* test is cut into pieces for a cyclic
main function. The foreground test fits the start: a full RAM test needs a moment in which
only one core runs, for example before the master activates the others (SWS_RAMTest 4.2). A
core test may even be limited to the start-up time (SWS_CoreTest 4.1).

The standard does not say which tests an ECU must run. The EcuM offers a place, because
its init blocks may contain "any kind of pre-OS, low level initialization code"
(SWS_ECUStateManager 7.3.2). It does not judge the results: each module reports and
reacts on its own (7.11.3).

#### 2. In the Reference Package

The hardware tests of the package live in `NeoSftyHw`. Its functional components are named
`neof_NeoSftyHw_<Name>`, one per hardware topic:

| Component | Topic |
|---|---|
| `neof_NeoSftyHw_HwLogicTest` | Built-in self-tests of the chip logic |
| `neof_NeoSftyHw_MemTestRam` | RAM |
| `neof_NeoSftyHw_MemTestNvm` | Flash memory |
| `neof_NeoSftyHw_CfgChk` | Settings in configuration registers |

These are the package's own modules, not the three AUTOSAR modules. A project configures
them in `NeoConf/NeoSftyHw`, in folders with the same names.

##### Where start-up code can call a test

```mermaid
flowchart LR
  A["Boot stage"] --> B["Per-core entry<br/>neo_Main"]
  B --> C["EcuM init list"]
  C --> D["Cyclic tasks"]
  T["Trigger a test"] -.-> A
  T -.-> B
  E["Evaluate and react"] -.-> C
  E -.-> D
  classDef boot fill:#fff3b0,color:#3b3000
  classDef lib fill:#d9f2d9,color:#193c2c
  classDef svc fill:#e6d9ff,color:#302448
  classDef os fill:#e0e0e0,color:#222
  class A boot
  class B,T,E lib
  class C svc
  class D os
```
*The general pattern: tests are started as early as possible and judged where error handling exists.*

Two places in this ECU are visible in the configuration. One is the per-core entry in
`NeoConf/NeoBswLib/neo_Main` (note 03). The other is the EcuM init list, generated into
`_neoout/EcuM_Cfg_Startup.c` (note 07). Which test runs where, how long it may take and
what follows a failure is left out here on purpose.

##### Trigger early, evaluate late
This is a common pattern, and it has two reasons.

1. **Hardware works in parallel.** A built-in self-test runs without the core. The earlier
   it starts, the less time the software waits for the result.
2. **A reaction needs help.** To store an event, inform a monitor or request a reset in an
   orderly way, other modules must be ready. At the very first step of a start nothing is
   ready.

So a check that finds something early keeps its finding and passes it on later. The price
is a gap between finding and reacting. A designer has to argue that nothing dangerous can
happen in this gap, for example because no output is active yet.

##### Side effects on memory
A test of RAM cells writes to these cells. AUTOSAR therefore has two policies for a block
(SWS_RAMTest 7.5): *non-destructive* restores the old content after the test, and
*destructive* leaves a defined fill pattern.

Built-in memory tests are destructive as well. The standard warns about it: RAM that is
tested in this way cannot hold data that shall survive a reset (SWS_MemoryMapping 7.2.1).
So the choice of tests and the RAM init classes of note 04 belong together.

#### 3. Worked Example
**All numbers are invented.**

*Part 1: what does a pattern find?* One bit of a RAM cell is broken and always reads 0. It
is bit 2, with the value 4.

| Step | Written | Read back | Result |
|---|---|---|---|
| 1 | `0x00` | `0x00` | no fault visible |
| 2 | `0xFF` | `0xFB` | **fault found** |

One pattern is not enough. The fault is latent as long as the software happens to store 0
in this bit. A test needs both values for each bit.

*Part 2: how much time does "trigger early" save?* A logic self-test takes 8 ms in
hardware. The software needs 12 ms to reach its error handling, and the evaluation takes 1
ms.

- Start the test at the end and wait: 12 + 8 + 1 = 21 ms.
- Start the test at the beginning: it is finished after 8 ms, while the software is still
  busy. The total is 12 + 1 = 13 ms.

The early trigger saves 8 ms, the whole duration of the test. If the test took 15 ms, the
software would have to wait 3 ms, and the total would be 15 + 1 = 16 ms.

#### 4. Elsewhere

| Approach | Where tests run | Notes |
|---|---|---|
| Reference package | Own components in `NeoSftyHw`, called from start-up code and tasks | One component per hardware topic |
| Vendor safety libraries | Called from startup code or a dedicated init task | Often a fixed list per device, with a safety manual |
| Small MCU without BIST hardware | Software March tests on RAM, CRC over flash | Runtime cost is large, so often only at power-on |
| AUTOSAR | Core Test, RAM Test, Flash Test; place in the init blocks chosen by the integrator | Errors handled by the modules themselves |

**Related**
- [Watchdog stack (general)](../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md), [Watchdog (MCU basics)](../../../../02_Software/03_Microcontrollers/05_Watchdog/README.md)
- [03 Jump table and per-core entry](03_jump_table_and_per_core_entry.md), [07 State manager init lists](07_state_manager_init_lists.md)
- Package pages: [Infrastructure atlas (NeoSftyHw)](../../18_Package-Atlas/12_Infrastructure/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
