---
id: ecu-bsw-com-services-n-07-vehicle-communication-layers
title: Vehicle communication layers
kind: concept
packages: [NeoComVeh, NeoComServices, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_COM, section: "7.17" }
  code:
    - { package: configuration_output, path: "_neoout/NeoComScl_Appl_SubSystemProc.c" }
    - { package: configuration_output, path: "_neoout/NeoComScl_NetMtrx_RxSignalCopy.c" }
    - { package: configuration_output, path: "_neoout/NeoComScl_NetMtrx_Scl_Tx.c" }
    - { package: configuration_output, path: "_neoout/NeoComScl_NetMtrx_RxSigGrpCopy.c" }
    - { package: configuration_output, path: "_neoout/neocomscl_coor_auto_fr.c" }
    - { package: configuration_output, path: "_neoout/neocomscl_coor_auto.c" }
    - { package: configuration_output, path: "_neoout/neocomscl_coor_pdu_cfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: Vehicle communication layers

### Cue Column
- What is the difference between the signal layer and the interface layer?
- How does a reader on one core notice that another core has changed a PDU during the copy?
- Which steps turn a raw number into an application value?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["Application values"]
  I["Interface layer: adapt, switch PDUs"]
  S["Signal layer: copy, convert"]
  R["Raw values"]
  K["Coordinator: counts receptions"]
  C["Com signal buffers"]
  A --- I
  A --- S
  I -->|"PDU enabled?"| S
  S --- R
  K -->|"new data?"| R
  R --- C
  classDef app fill:#cfe8ff
  classDef cdd fill:#fff3b0
  classDef srv fill:#e6d9ff,color:#302448
  class A app
  class I,S,R,K cdd
  class C srv
```
*The signal layer does the work per signal. The interface layer decides which PDUs are used and adapts values.*

Com delivers a raw number and says little about its meaning. An application needs a value in its own unit,
in its own variable and on its own core.

In the AUTOSAR picture the RTE and Com share this job. In the reference package a vehicle layer does it.
Most of it is generated from the network database (note 06).

#### 2. In the Reference Package

##### Two layers in one package

| Layer | Folders in `NeoComVeh` | Job |
|---|---|---|
| **Signal layer** | `NeoComScl_Appl`, `NeoComScl_NetMtrx`, `NeoComScl_Coor`, monitoring and helper folders | Copy and convert |
| **Interface layer** | five `NeoComCIL_*` folders | Adapt, switch PDUs on and off, collect data for diagnosis |

In the interface layer, the adapter part is hand-written. It gives the application a value even if this
vehicle variant has no such signal on the bus. The part that switches the PDUs is generated.

The signal layer is mostly generated. `NeoComScl_Appl_SubSystemProc.c` holds its process shells. There is a
process for each combination of direction, bus and task:

| Process | Runs in | Conversion functions in the invented project |
|---|---|---|
| Receive, FlexRay | The fast task | 1, for `Demo_Speed` |
| Receive, CAN | A task that fits the period of the PDU | 1 + 5 = 6, for `Demo_Level` and the parts of `Demo_Sensor` |
| Send, FlexRay | The sending job task | 1, for `Demo_Status` |
| Send, CAN | The task with Com's send main function | 1, for `Demo_Cmd` |

That makes 7 receive and 2 send conversions, one per PDU of Com.

##### Step one: copy and check

A PDU can arrive on one core and be converted on another. The signal layer has its own method for this step,
and it uses no lock.

```mermaid
sequenceDiagram
  participant K as Coordinator, receiving core
  participant W as Transfer counter
  participant S as Copy step, other core
  K->>W: PDU received and accepted, count + 1
  S->>W: counter different from last time?
  S->>S: copy all signals of the PDU
  S->>W: read the counter again
  alt counter unchanged
    S->>S: mark the PDU as new
  else counter moved
    S->>S: copy once more
  end
```
*The reader checks the counter before and after the copy.*

The writer increments the counter, and the reader keeps the last value it has used.
If both are equal, nothing new has arrived and the copy is skipped.

The copy step works **per PDU**, not per signal. One counter check covers all signals of the PDU. For
`Demo_Speed` one check protects four signals. The copy step moves every signal of the PDU into a raw variable.
A raw variable alone does not prove that somebody uses the value.

##### Step two: one conversion per PDU

Look at a FlexRay receive process as an example. Its shell mainly does three things, in this order:

1. Ask the interface layer which PDUs are switched on in this vehicle variant.
2. Run the copy step for the PDUs of this process.
3. Call the conversion functions, one per PDU.

A conversion function takes the raw values of its PDU one after the other. For each value it applies the
factor and the offset from the signal mapping and writes the result into an application variable. When the
network and the application use the same scaling, no arithmetic is needed. Then the function only changes the
type.

Each function has its own generated file, named after its PDU. So the PDU name from the network file leads
you directly to the right source file.

The send direction works the other way round. The conversion reads the application variable, scales it to
the raw number and calls `Com_SendSignal`. Before that, it asks Com whether the PDU goes out soon (note 02).

At the end of the task, the message send step publishes the application variables. Readers on other cores
get their copies from there (note 01).

##### The coordinator and the FlexRay clock

`NeoComScl_Coor` ties the software to the FlexRay cycle. A timer interrupt runs several times per
cycle and starts the job tasks. One of them mainly receives, another one mainly sends.

Why does the software need this tie? FlexRay gives each frame a fixed time slot. A PDU that is ready just
after its slot waits for a later one. When the job tasks follow the bus clock, the order is always the same:
convert, send through Com, fill the frame, slot. The age of the data on the bus then stays constant.

A task that follows only the clock of the ECU drifts slowly against the bus. For the general rules, see the
note on the [FlexRay stack](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/11_flexray_stack.md).

| Question | The standard says | This package does |
|---|---|---|
| Who moves a signal to another core? | The RTE, or distributed main functions of Com (§7.17) | The signal layer, with its own copy and a counter |
| Who scales the value? | The RTE or the application | A generated conversion function per PDU |

#### 3. Worked Example

`Demo_Speed` with its four signals is received on core A. The reader on core B starts its copy at the worst
moment. All numbers are invented.

| Time | Core A | Core B | Counter |
|---|---|---|---|
| start | PDU 1 is in the Com buffers | last used counter is 2 | 3 |
| +1 µs | | 3 ≠ 2, start the copy | 3 |
| +2 µs | | signals 1 and 2 copied from PDU 1 | 3 |
| +3 µs | Com unpacks PDU 2, coordinator counts | | 4 |
| +4 µs | | signals 3 and 4 copied from PDU 2 | 4 |
| +5 µs | | 4 ≠ 3, copy again | 4 |
| +8 µs | | all four signals from PDU 2 | 4 |
| +9 µs | | mark as new, last used counter is 4 | 4 |

Without the second check the application would get two old and two new signals. Here the check notices the
change, and the second round reads all four signals from PDU 2. PDU 1 is overwritten, as usual for a value
that is sent periodically.

**How wide must such a counter be?** Every counter wraps at some point. A counter with *n* bits shows the
same number again after 2ⁿ receptions. Take an invented counter with 3 bits and `Demo_Speed` with its 20 ms.
It repeats after 8 × 20 = **160 ms**. The reader runs far more often, so the difference it sees is normally
one. When you design a counter, compare the wrap time with the longest pause of the reader.

**Where to set a breakpoint.** To see one signal, use the conversion function of its PDU. Compare the raw
variable with the application variable. With the factor 0.5 and the offset −40, a raw value of 200 must give
200 × 0.5 − 40 = **60**. If the raw value is right and the result is not, look at the signal mapping (note 06).

#### 4. Elsewhere

The same jobs exist in every ECU. In an RTE-based project you find them as port settings, for example the
initial value and the scaling between two port types. The copy between cores is then also a job of the RTE
generator. The names differ, but you can ask the same three questions: who copies, who scales, and which
core does it?

**Related**
- [FlexRay stack](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/11_flexray_stack.md)
- [Cross-core communication](../../../10_RTE-and-Legacy-Processes/01_learning/11_cross_core_communication.md)
- [Other Buses](../../06_Other-Buses/README.md)
- [02 · Com](02_com.md)
- [06 · Network matrix to configuration](06_network_matrix_to_configuration.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
