---
id: ecu-bsw-safety-n-05-hardware-safety-tests
title: Hardware safety tests
kind: concept
packages: [NeoSftyHw]
sources:
  spec:
    - { release: R19-11, document: EXP_FunctionalSafetyMeasures, section: "4.1, 4.2" }
  code:
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_AdcTestCen" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_AdcTestPartn" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_AdcTestDiag" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_GtmTestCen" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_MemTestRam" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_MemTestNvm" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_HwLogicTest" }
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_CfgChk" }
    - { package: NeoSftyHw, path: "NeoConf/NeoSftyHw" }
status: reviewed
---

# Cornell Notes

## Topic: Hardware safety tests

### Cue Column
- What is a latent fault, and why does a normal function not find it?
- Which hardware units have their own test module?
- What does a configuration check compare?
- How is a converter test split over central part, partition part and diagnosis?
- Why is a cyclic memory test cut into small steps?
- Which files make up a typical test module?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  S["Stimulus<br/>a known input"] --> U["Hardware unit"]
  U --> R["Result"]
  E["Expected result"] --> C{"Equal enough?"}
  R --> C
  C -->|"yes"| OK["Unit can be trusted"]
  C -->|"no"| F["Report to error handling"]
  classDef ctl fill:#d9f2d9,color:#193c2c
  classDef hw fill:#e0e0e0,color:#222
  class S,R,E,C,OK,F ctl
  class U hw
```
*The basic shape of a hardware test: known input, expected result, comparison.*

A **latent fault** is a fault that nobody notices yet. A broken memory cell that is
never read is latent. So is a monitor that can no longer raise an alarm. Hardware tests
look for such faults before they matter.

There are two moments for a test:
- **At start-up**, when nothing depends on the hardware yet. Tests may destroy data.
  See [Startup and shutdown](../../../08_Startup-and-Shutdown/README.md).
- **Cyclically**, while the vehicle drives. Tests must be short and must not disturb the
  functions.

AUTOSAR describes two standard modules for this: Core Test for the processing unit and
RAM Test for the memory cells (EXP_FunctionalSafetyMeasures 4.1 and 4.2). RAM Test
distinguishes synchronous foreground tests, which finish in one call, and asynchronous
background tests, which are cut into pieces.

#### 2. In the Reference Package

##### One module per hardware topic

| Module (`neof_NeoSftyHw_…`) | Unit under test | Idea of the test |
|---|---|---|
| `AdcTestCen`, `…Partn`, `…Diag` | Analog-to-digital converter | Read known test voltages and compare the results |
| `GtmTestCen`, `…Partn` | Timer module | Create signals, measure them back, watch the clocks |
| `MemTestRam` | RAM | Evaluate the memory self-test and the error reports of the RAM |
| `MemTestNvm` | Flash memory | Checksums over blocks, error-correction reports |
| `HwLogicTest` | Self-test logic of the chip | Start built-in self-tests and evaluate them |
| `CfgChk` | Configuration registers | Compare registers with the intended setting |

The folder contents confirm the split. `NeoSftyHw/neof_NeoSftyHw_GtmTestCen` even
contains small programs (`.mcs` files) that run inside the timer module. So a part
of the timer test runs on the timer's own processor, while the core does other work.

##### Three parts, one test
The converter test shows the pattern of note 03 as a sequence:

```mermaid
sequenceDiagram
  participant H as Converter
  participant C as AdcTestCen
  participant P as AdcTestPartn
  participant D as AdcTestDiag
  participant F as Fault management
  C->>H: read the known test voltages
  H-->>C: conversion results
  C->>C: compare with the expected values
  C->>P: status of the test
  P->>P: decide what it means here
  D->>P: ask for the status
  P-->>D: status
  D->>F: report the diagnostic event
```
*One part reads and compares. The partition part decides, and the diagnosis part only reports.*

The central part reads the converter through its driver, not through registers of its own.
Why the effort of three parts? The converter exists once, so one test is enough. But
each partition that uses converter values must draw its own conclusion. With this split it can
do so without access to the converter. And the safety code does not call fault management
itself.

##### The configuration check
`CfgChk` tests no cells and no logic. It checks **settings**. A register with a wrong
setting can be as harmful as a broken unit, although the unit itself is healthy. The module
is cut into one source file per topic, for example one for clock monitors and one for
voltage monitors.

One more part, for the memory protection, is generated into `_neoout`. A generated
reference is useful here. The setting and the reference come from the same configuration,
so they stay in step when somebody changes a value.

##### What a test module looks like
Open `NeoSftyHw/neof_NeoSftyHw_AdcTestCen`:

| Part | Purpose |
|---|---|
| `…Cen.c`, `…Cen.h`, `…_Prv.h`, `…_Types.h` | Static code and types |
| `…_EcucParamDef_confrules.arxml` | Which parameters can be configured |
| `….neobam` | Build action: runs validator and generator |
| Java folder | The generator with its templates |
| `NeoConf/NeoSftyHw/neof_NeoSftyHw_AdcTestCen` | The values of this project |

So the test procedure is fixed code. What a project can choose is configuration. A project
changes `NeoConf`, not the safety code.

##### Scheduling
The cyclic parts are called by a generated dispatcher in `_neoout/neomoexe_co.c`. The
tasks and the periods are left out here. Note 07 explains how a program-flow check can
supervise processes that are called in this way.

#### 3. Worked Example
The heater monitor stores its values in RAM. We want a cyclic test of a RAM area.
**All numbers are invented.**

- Size of the area: 64 KB = 65,536 bytes.
- One step tests 256 bytes. The step runs every 10 ms.

1. Number of steps: 65,536 / 256 = 256.
2. Time for one full round: 256 × 10 ms = 2,560 ms = 2.56 s.
3. One step for one block:
   save the block → write a pattern → read it back → write the inverted pattern → read
   it back → restore the block.
4. While a block is tested, nobody else may write into it. So each step locks the area
   for a short time.

The trade-off is visible in the numbers. With 1,024 bytes per step a round takes only
64 × 10 ms = 640 ms, but each lock lasts about four times as long. A test designer
chooses between a short round and short locks.

What does the test say about the heater? If the round finds no fault, the cells hold
their values. It still says nothing about the calculation of 1,370 W.

#### 4. Elsewhere

| Approach | How | When it fits |
|---|---|---|
| AUTOSAR RAM Test and Core Test | Standard module with foreground and background tests | Portable basic software |
| Chip maker's safety library | Tests written for one chip family | Good coverage figures come with it |
| Hardware self-test only | Runs at reset, no software | Short, but does not run while driving |
| ECC and lockstep | Permanent check in hardware | Finds faults at once, still needs a test of the checker |

The last row is the reason for many tests in this topic. A checker is hardware too. It
can be broken without any symptom.

**Related**
- [Startup and shutdown](../../../08_Startup-and-Shutdown/README.md)
- [03 Controller monitoring](03_controller_monitoring.md), [08 Shut-off paths](08_shut_off_paths.md)
- [Fault management in the package](../../09_Fault-Management/README.md)
- Package page: [Infrastructure (NeoSftyHw)](../../../18_Package-Atlas/12_Infrastructure/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
