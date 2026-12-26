---
id: ecu-bsw-safety-n-02-function-monitoring
title: Function monitoring
kind: concept
packages: [NeoMo]
sources:
  spec:
    - { release: R19-11, document: EXP_FunctionalSafetyMeasures, section: "3.7.2" }
  code:
    - { package: NeoMo, path: "NeoMo/NeoMoFTrqCmp_Eng/neomoftrqcmp_eng.c" }
    - { package: NeoMo, path: "NeoMo/NeoMoFSrv_Lib" }
    - { package: NeoMo, path: "NeoMo/NeoMoFSrv_LibF" }
    - { package: NeoMo, path: "NeoMo/NeoMo_Glbl" }
    - { package: NeoMo, path: "NeoMo/NeoMoExe_Co/neomoexe_co.neobam" }
    - { package: NeoMo, path: "NeoConf/NeoSftySrv/NeoMoExe_Co/neomoexe_co_ecucvalues.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Function monitoring

### Cue Column
- What are the four steps of a function monitor?
- What is a complement variable, and which fault does it reveal?
- How do the data flow through the level-2 chain in the package?
- What does a typical level-2 process do at its start and at its end?
- Why does `NeoMo` have its own arithmetic library?
- Who writes the dispatcher that calls the monitors?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  R["Read inputs<br/>on an own path"] --> P["Compute the<br/>permissible value"]
  A["Rebuild the<br/>actual value"] --> C{"Actual within<br/>permissible?"}
  P --> C
  C -->|"yes"| K["Keep permission"]
  C -->|"no, and it lasts"| E["Request a reaction"]
  classDef mon fill:#fff3b0,color:#3d3510
  class R,P,A,C,K,E mon
```
*A function monitor asks one question: is what really happens still allowed?*

Function monitoring is level 2. It does not repeat level 1 line by line. It uses a
simpler model that answers a simpler question: *may the output be this high?*

| Step | Purpose |
|---|---|
| Read inputs on an own path | A wrong level-1 input must not reach both levels |
| Compute the permissible value | The upper limit that the demand justifies |
| Rebuild the actual value | Start from what the output really does, not from the level-1 request |
| Compare and debounce | Ignore one short disturbance, react to a lasting one |

AUTOSAR does not define these monitors. It describes one possible design in which the
monitoring software sits in a **complex driver**, with direct access to the raw inputs
and outputs it needs (EXP_FunctionalSafetyMeasures 3.7.2).

#### 2. In the Reference Package

##### The chain
The dispatcher in `_neoout/neomoexe_co.c` calls the level-2 processes. This is
the main data flow between them, simplified:

```mermaid
flowchart LR
  RX["Received frames<br/>NeoMoFFrm_RxFr"] --> IN["Inputs<br/>NeoMoFIn_Co, NeoMoFESpd_Co"]
  IN --> INJ["Injection data<br/>NeoMoFInj…"]
  INJ --> ACT["Actual torque<br/>NeoMoFTrqAct_Eng"]
  IN --> PTD["Permissible torque<br/>NeoMoFTrqPtd_Eng"]
  ACT --> CMP["Compare<br/>NeoMoFTrqCmp_Eng"]
  PTD --> CMP
  CMP --> RE["Reaction and<br/>error handling"]
  classDef mon fill:#fff3b0,color:#3d3510
  class RX,IN,INJ,ACT,PTD,CMP,RE mon
```
*Two branches meet in the comparison. One branch comes from the demand, the other from what is really injected.*

Each box is one or more folders in `NeoMo`. Other modules stand around the chain:
- `NeoMoFValLvl1_TqActEng` checks an actual torque value that comes from level 1.
- `NeoMo_Glbl` holds state that the monitors share.

##### Inside one process
Open `NeoMo/NeoMoFTrqCmp_Eng/neomoftrqcmp_eng.c`. Like most level-2 function
modules it was generated from an ASCET model. A typical level-2 process has this frame:

| Part | What happens |
|---|---|
| 1. Enter | Call the program-flow function "I have started" |
| 2. Check own memory | Compare stored variables with their complements |
| 3. Work | The real monitoring logic |
| 4. Store | Write each new value together with its complement |
| 5. Leave | Call the program-flow function "I have finished" |

A **complement variable** holds the same value with all bits inverted. If a RAM cell
changes by accident, the pair no longer fits together. The next run sees this before it
uses the value.

##### An own library
`NeoMo/NeoMoFSrv_Lib` gives level 2 its own basic functions: arithmetic that stops at
limits instead of overflowing, curve and map interpolation, low-pass filters, delays,
ramps and debouncing. `NeoMo/NeoMoFSrv_LibF` is a smaller library for floating point:
comparison, conversion from integers, limits, and checks for invalid numbers. The reason for an own library is independence: a fault in a
level-1 library should not also be in level 2.

##### Own memory sections
The monitors include a header from `NeoMo/NeoMo_Glbl` before code and data. It puts them
into memory sections with names of their own. The linker can then place the monitoring
software as a group.

##### The generated dispatcher

```mermaid
flowchart LR
  V["neomoexe_co_ecucvalues.arxml<br/>task, process, order"] --> G["Java generators"]
  O["OS configuration"] --> G
  G --> C1["neomoexe_co.c<br/>dispatcher functions"]
  G --> C2["Expected program flow<br/>for level 3"]
  G --> C3["Component description<br/>for the RTE"]
  C3 --> RT["RTE events start<br/>the dispatchers"]
  classDef cfg fill:#e6d9ff,color:#302448
  classDef out fill:#d9f2d9,color:#193c2c
  class V,O cfg
  class C1,C2,C3,RT out
```
*One configuration feeds the call order, the expected program flow and the RTE description.*

The generation of the dispatcher is described in `NeoMo/NeoMoExe_Co/neomoexe_co.neobam`.
Its main input is
`NeoConf/NeoSftySrv/NeoMoExe_Co/neomoexe_co_ecucvalues.arxml`: which process runs in
which task, and in which order. From the same data a generator of level 3 derives the
program flow that level 3 expects. This is the strong point of the design: when an
integrator adds a monitor, the call and the expectation change together. Nobody edits both
by hand.

#### 3. Worked Example
The invented heater from note 01, as a level-2 process. Names and numbers are invented.
The code is written for this note and only shows the frame:

```c
void HtrMon_Proc(void)
{
    FlowCheck_Enter(HTRMON_ID);
    CheckPair(HtrMon_pwrPtd, HtrMon_pwrPtdCpl);

    uint16 dem = HtrMon_ReadDemand();             /* 61 % */
    uint16 ptd = (uint16)((20u * dem) + 150u);    /* W    */
    HtrMon_Judge(HtrMon_ReadPower() <= ptd);

    HtrMon_pwrPtd    = ptd;
    HtrMon_pwrPtdCpl = (uint16)~ptd;
    FlowCheck_Leave(HTRMON_ID);
}
```

1. The demand on the level-2 path is 61 %, so `ptd` = 20 × 61 + 150 = 1,370 W.
2. The measured power is 1,900 W. The judgement is "not plausible".
3. The process stores 1,370 and its complement: 65,535 − 1,370 = 64,165.
4. Before the next run one RAM bit flips and 1,370 becomes 1,498. The complement of
   1,498 is 64,037, not 64,165. `CheckPair` sees the difference before the value is used.

Step 2 finds a fault of **level 1**. Step 4 finds a fault of the **controller**. Both
checks live in the same process, but they protect against different things.

#### 4. Elsewhere

| Approach | Strength | Weakness |
|---|---|---|
| Simplified model (level 2) | Finds software faults of level 1 | Needs a margin, so small errors stay hidden |
| Same code twice | Easy to build | The same software fault is in both |
| Value with complement | Finds a changed memory cell | Does not find a wrong calculation |
| ECC memory | Hardware corrects or reports bit errors | Does not know if the value makes sense |

**Related**
- [01 Three-level monitoring](01_three_level_monitoring_in_the_package.md), [07 Program-flow check](07_program_flow_check.md)
- [Processes and rasters](../../../09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md)
- [Linker file anatomy](../../../06_Compiler-and-Linker/01_learning/07_linker_file_anatomy.md)
- Package page: [Application supervisor (NeoMo)](../../../18_Package-Atlas/01_Application-Supervisor/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
