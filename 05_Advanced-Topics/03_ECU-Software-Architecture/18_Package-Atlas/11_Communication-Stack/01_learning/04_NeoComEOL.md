---
id: atlas-communication-stack-n-04-neocomeol
title: "NeoComEOL — end-of-line and workshop test sequences"
kind: package
packages: [NeoComEOL, NeoComDia, NeoDiaApl, NeoDiaBas, NeoDSMBas, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.5.2.15" }
  code:
    - { package: NeoComEOL, path: "NeoComEOL" }
    - { package: NeoComEOL, path: "NeoComEOL/NeoBasSvrAppl_St/neobassvrappl_st.c" }
    - { package: NeoComEOL, path: "NeoComEOL/NeoBasSvrAppl_StLib/neobassvrappl_stlib.c" }
    - { package: NeoComEOL, path: "NeoComEOL/NeoBasSvrAppl_StSdT/neobassvrappl_stsdt.c" }
    - { package: NeoComEOL, path: "NeoComEOL/NeoBasSvrAppl_StSdTSel" }
    - { package: NeoConf, path: "NeoConf/NeoComDia" }
    - { package: configuration_output, path: "_neoout/neobassvrappl_stsdtsel_auto_conf.c" }
status: reviewed
---

# Cornell Notes

## Topic: NeoComEOL — end-of-line and workshop test sequences

### Cue Column
- What does "EOL" mean here, and why is this package not a protocol?
- Which folder runs the tests, and which folder decides which tests exist?
- Where is the list of tests configured?
- How does a new test become reachable for the sequence?

### Notes Section

#### 1. Essence
At the end of the assembly line (*end of line*, EOL) and later in the workshop, the ECU can test parts of the engine by
itself: it moves an actuator, waits for a reaction and judges the result. The tester starts such a test with the UDS service
RoutineControl (SWS 7.5.2.15). AUTOSAR defines the service, not the test. General topic:
[UDS and OBD](../../../../../03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoComEOL` contains the test sequences and the state machine that runs them. In spite of its name it holds **no
communication protocol**. Dcm receives the request, and this package does the work behind it. The tests are application
code that happens to be started by diagnosis.

##### Position
Cluster *Communication Stack*. It sits above the diagnostic packages and beside the application functions.

```mermaid
flowchart TB
  T["Tester"] --> D["NeoComDia<br/>RoutineControl"]
  D --> A["NeoDiaApl<br/>start, stop, result"]
  A --> L["NeoBasSvrAppl_StLib<br/>requests, state, results"]
  L --- S["NeoBasSvrAppl_St<br/>test sequence"]
  G["Generated table of tests"] --> S
  S --> N["Numbered and<br/>special tests"]
  N --> ST["NeoBasSvrAppl_StSdT<br/>standard tests"]
  N --> B["NeoDiaBas, NeoDSMBas<br/>actuators, faults"]
  classDef srv fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef gen fill:#e0e0e0,color:#222222
  class D srv
  class A,L,S,N,ST app
  class B cdd
  class T,G gen
```
*A request ends in the library. The sequence picks it up later and finds the test function in a generated table.*

##### Folder tree
All modules share the prefix `NeoBasSvrAppl_`. The package has 70 folders in a few groups:

| Folder or group | Role |
|---|---|
| `…_St` | Sequence: the state machine that runs one test after another |
| `…_StLib` | Library: shared state, requests and results |
| `…_StSdT` | Standard tests: ready-made test functions with parameters |
| `…_StSdTSel` | Selection: generator for the table of tests |
| `…_StT<n>` | Numbered tests, one C file each |
| `…_StTLb`, `…_StTStd` and others with a letter code | Helper functions and special tests |
| `…_Ifc` | Interface to other application functions |
| `__NeoComEOL` | Package level description |

If you look for one test, start with the generated table. It names the function, and the function name leads to the
folder.

##### Files by role
- **Static C**: almost every folder has one C file with headers for its own use (`_priv.h`), for the package (`_inf.h`) and
  for others (`_pub.h`).
- **Descriptions**: one XML file per module with its variables, parameters and processes (`*_neoparvar.xml`).
- **Generator**: only the selection has one. It is a Perl module (`.pm`) with its own templates and one `.neobam` manifest.

##### Configuration and generated output
There is no folder `NeoConf/NeoComEOL`. The project's list of tests is in `NeoConf/NeoComDia`, next to the configuration
of Dcm. A second list with general entries comes with the module `NeoBasSvrAppl_StSdTSel`.

The generator merges both lists into `_neoout/neobassvrappl_stsdtsel_auto_conf.c` and `.h`. The table connects a
routine with a function. Several rows may use the same function with other parameters. How long a test waits and which
result is good are calibration parameters of the test.

To add a test, a project needs three things: a function with the common interface, an entry in the list, and its
parameters. The sequence itself does not change.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | `NeoDiaApl` | Start, stop and result functions that Dcm calls for a range of routines |
| Out | `NeoDiaBas` | Move an actuator, read a signal, use an adjustment value |
| Out | `NeoDSMBas` | Questions to the fault management |
| Out | Application functions | Demands of a running test |

##### Scheduling
The start function runs with Dcm in its task. The sequence and the tests run in a slower task, which can be on another
core. A positive answer to the start request therefore only means "accepted". The tester asks for the result later.

##### AUTOSAR mapping
| AUTOSAR | In the package |
|---|---|
| RoutineControl (SWS 7.5.2.15) | in `NeoComDia/DcmDspUDS_RC`, not here |
| Callbacks for start, stop and result | in `NeoDiaApl`, with help from `NeoBasSvrAppl_StLib` |
| No standard module | the sequence, the table and the tests |

##### Related topics
- [Diagnostic Communication](../../../11_Basic-Software/08_Diagnostic-Communication/README.md): end-of-line services
- [Fault Management](../../../11_Basic-Software/09_Fault-Management/README.md)

#### 4. Elsewhere
Many projects put the sequence into the tester and let the ECU offer only simple steps: move an actuator, read a signal.
Then the ECU needs no such package, but each tester must know the correct order.

### Summary Section
<!-- Written by me, from memory, after practising. -->
