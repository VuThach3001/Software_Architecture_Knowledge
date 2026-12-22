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
status: draft
---

# Cornell Notes

## Topic: Vehicle communication layers

### Cue Column
- What is the difference between the signal layer and the interface layer?
- How does core 5 notice that core 2 has changed a PDU during the copy?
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

The signal layer is mostly generated. `NeoComScl_Appl_SubSystemProc.c` holds its process shells:

| Process | Core | Conversion functions |
|---|---|---|
| Receive, FlexRay, every 5 ms | 5 | 45 |
| Receive, FlexRay, job 1 | 2 | 9 |
| Receive, CAN, every 5 ms | 5 | 4 |
| Receive, CAN, every 10 ms | 2 | 76 |
| Receive, LIN, every 10 ms | 2 | 1 |
| Send, FlexRay job 3, CAN 5 ms, LIN 10 ms | 2, 5, 2 | 26, 6, 1 |

That makes 135 receive and 33 send conversions, one per PDU.

##### Step one: copy and check

Most FlexRay PDUs arrive on core 2 and are converted on core 5. Com's multicore distribution (§7.17) is
switched off. The signal layer brings its own protection, and it uses no lock.

```mermaid
sequenceDiagram
  participant K as Coordinator, core 2
  participant W as Transfer counter
  participant S as Copy step, core 5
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
*The reader checks the counter before and after the copy. Two rounds are the limit.*

The counter has four bits. The writer increments it, and the reader keeps the last value it has used.
If both are equal, nothing new has arrived and the copy is skipped.

The copy step works **per PDU**, not per signal. One counter check covers all signals of the PDU. The 207
PDU copies move 1,068 single signals and 76 group signals into raw variables.

Not every raw variable is used. I checked the 1,068 single ones in the sources and in the cross-reference
table of the linker map. The conversions read 566 of them. The other 502 are referenced only by the copy
step.

##### Step two: one conversion per PDU

Look at the FlexRay process on core 5 as an example. Its shell mainly does three things, in this order:

1. Ask the interface layer which PDUs are switched on in this vehicle variant.
2. Run the copy step for the PDUs of this process.
3. Call the conversion functions, one per PDU.

A conversion function takes the raw values of its PDU one after the other. For each value it applies the
factor and the offset from the signal mapping and writes the result into an application variable. In
584 of the 691 places with a conversion no arithmetic is needed, because the network and the application use
the same scaling. Then the function only changes the type.

Each function has its own generated file, named after its PDU. So the PDU name from the network file leads
you directly to the right source file.

The send direction works the other way round. The conversion reads the application variable, scales it to
the raw number and calls `Com_SendSignal`. Before that, it asks Com whether the PDU goes out soon (note 02).

At the end of the task, the message send step publishes the application variables. Readers on other cores
get their copies from there (note 01).

##### The coordinator and the FlexRay clock

`NeoComScl_Coor` ties the software to the FlexRay cycle of 5 ms. A timer interrupt runs several times per
cycle and starts three job tasks. Job 1 mainly receives. Job 3 mainly sends.

What happens without a FlexRay clock? A 1 ms process on core 1 notices that the interrupts are missing.
After a waiting time it starts the same three tasks itself, every 5 ms. So Com and the functions in these
tasks keep their rhythm.

When the clock returns, the coordinator **writes directly into Com's private data**. It sets the period
counter of its periodic FlexRay PDUs, so that Com's requests fit the bus cycles again. AUTOSAR offers no
interface for that. It works, and it ties this package to one Com implementation.

| Question | The standard says | This package does |
|---|---|---|
| Access from another core | Main functions can be distributed (§7.17) | Own copy with a counter |
| Phase between Com and the FlexRay slot | No service | Coordinator sets Com's counter |

#### 3. Worked Example

A FlexRay PDU with four signals is received on core 2. The reader on core 5 starts its copy at the worst
moment. The numbers are invented.

| Time | Core 2 | Core 5 | Counter |
|---|---|---|---|
| start | PDU 1 is in the Com buffers | last used counter is 6 | 7 |
| +1 µs | | 7 ≠ 6, start the copy | 7 |
| +2 µs | | signals 1 and 2 copied from PDU 1 | 7 |
| +3 µs | Com unpacks PDU 2, coordinator counts | | 8 |
| +4 µs | | signals 3 and 4 copied from PDU 2 | 8 |
| +5 µs | | 8 ≠ 7, copy again | 8 |
| +8 µs | | all four signals from PDU 2 | 8 |
| +9 µs | | mark as new, last used counter is 8 | 8 |

Without the second check the application would get two old and two new signals. Here the check notices the
change, and the second round reads all four signals from PDU 2. PDU 1 is overwritten, as usual for a value
that is sent periodically.

**What the counter cannot tell.** Four bits give 16 different values. After exactly 16 receptions the
counter shows the same number again, and the reader would think that nothing has arrived. With a reader
every 5 ms and a PDU every 5 ms this needs a pause of 16 × 5 = **80 ms**. The normal difference is one.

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
