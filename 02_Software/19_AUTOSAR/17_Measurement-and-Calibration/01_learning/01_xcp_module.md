---
id: ar-measurement-and-calibration-n-01-xcp-module
title: XCP module
kind: concept
packages: [NeoComPtc, NeoCalSup, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_XCP, section: "1, 4.1, 5, 7, 7.1, 7.2, 7.3, 8.4, 8.5.1, 10.2.4, 10.2.5, 10.2.6, 10.2.7, 10.2.8" }
  code:
    - { package: configuration_output, path: "_neoout/Xcp_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Xcp_Cfg.c" }
    - { package: configuration_output, path: "_neoout/Xcp_A2L.a2l" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Cfg.c" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/Xcp.c" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/Xcp_EventChannel.c" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/Xcp_DaqEvent.c" }
    - { package: NeoComPtc, path: "NeoComPtc/Xcp/Xcp_Transmit.c" }
status: draft
---

# Cornell Notes

## Topic: XCP module

### Cue Column
- Why does an XCP slave need no list of the variables you will measure?
- What are a DAQ list, an ODT and an event channel?
- Which moment does a sample belong to: the event or the frame on the bus?
- What happens to a sample when the bus is too slow?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  T["Calibration tool · XCP master"] <-->|"commands and data"| B["Bus interface · FrIf, CanIf or SoAd"]
  B <--> X["Xcp module · slave"]
  O["Task raster · event channel"] -->|"sample now"| X
  X -->|"read"| V["Variables in RAM"]
  X -->|"write"| P["Calibration parameters"]
  classDef app fill:#cfe8ff,color:#17324d
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef os fill:#e0e0e0,color:#2b2b2b
  class T,V,P app
  class X svc
  class B ecu
  class O os
```
*The tool asks through the bus. The task raster decides when a sample is taken.*

XCP is an ASAM protocol between a **master** (the tool) and a **slave** (the ECU). It reads and
writes memory while the software runs. The slave knows addresses and lengths, not names. The tool
takes names, addresses and units from the A2L file ([note
03](03_a2l_generation_from_descriptions.md)). So the engineer can pick any described variable
without a new build.

The AUTOSAR module `Xcp` is the slave. It sits above FrIf and CanIf, and above SoAd for Ethernet. An
application component has no direct RTE call to it, and it is not specified for LIN.

##### Two kinds of traffic

| Traffic | Example | Timing |
|---|---|---|
| Command and response | connect, read a block, write a parameter, switch the page | when the tool asks |
| Data acquisition (DAQ) | send speed and torque every 10 ms | when the ECU event occurs |

Polling with commands is simple, but two answers can come from two different calculation cycles. DAQ
solves this: the tool configures the lists once, and then the ECU samples by itself.

##### The DAQ words

- An **ODT entry** is one address and one length.
- An **ODT** (object descriptor table) is the set of entries that fills one frame.
- A **DAQ list** is a group of ODTs that are sampled together.
- An **event channel** is a moment in the software, for example the end of the 10 ms task.
- The **prescaler** uses only every n-th event.

Lists can be fixed in the configuration, or allocated by the tool at run time (dynamic DAQ).
**Stimulation** uses the same lists in the other direction: the tool writes values into the ECU at
an event. Bypassing builds on this.

##### Sampling is not sending

The copy takes place at the event. The frame leaves later, when the bus is free, because the module
waits for the transmit confirmation after each frame. So a time stamp must belong to the event, not
to the arrival. A queue between the two steps absorbs short delays. If it is full, samples get lost.

All features are optional, and access to them can be restricted. The standard also lists the "seed
and key" feature for this.

#### 2. In the Reference Package

| Question | R19-11 says | This package does |
|---|---|---|
| Which protocol version? | ASAM XCP 1.1, and 1.2 for CAN | reports 1.3 |
| Which bus? | FlexRay, CAN or Ethernet | only the FlexRay layer is switched on |
| How many DAQ lists per event? | configurable maximum per event channel | one, for each announced event |
| Stimulation? | optional feature | off in the module |

Five details are worth knowing:

1. **The time events sit in the end hook of a task.** Code generated for the OS extension calls the
   event function after the task body, when the RTE has written its implicit copies back. So a 10 ms
   sample shows the results of the finished cycle. The 10 ms event is called by the normal 10 ms
   task on core 2, and on core 0 by the 10 ms task of the calibration wake-up mode. The 100 ms event
   comes from the 100 ms task on core 0.
2. **Five event channels exist, three are used.** Segment, 10 ms and 100 ms events have callers in
   the linked software. The 5 ms and 1000 ms functions have none, and the generated A2L part does
   not offer them.
3. **One list per event is a hard rule.** `Xcp_EventChannel` stops at the first running list that
   belongs to the event. A second list would stay silent. The A2L part announces the same limit, so
   a tool puts all signals of a raster into one list.
4. **A sample is complete or missing.** `Xcp_DaqEvent` copies all ODTs into the ring queue of the list and moves
   the write position only at the end. If one ODT does not fit, the whole sample is dropped and the
   master can be told with an event packet.
5. **Responses go first.** After a confirmation the module looks for a response, then an event
   packet, a service request, DAQ data, and at last the rest of a block upload.

The time stamp has a resolution of 100 µs and stands only in the first ODT.

#### 3. Worked Example

Invented values. A list has three ODTs, so one sample needs three frames. The event comes every 10
ms and the prescaler is 5. The queue can hold six frames.

- Sample period: 5 × 10 ms = 50 ms.
- Load: 20 samples per second × 3 frames = 60 frames per second.

The bus stops just before 0 ms and works again from 120 ms.

![Four cards show a frame queue at 0, 50, 100 and 150 ms. It holds three and then six frames, refuses the sample at 100 ms, and accepts the sample at 150 ms.](assets/01_xcp_module-daq-queue.svg)
*A full queue loses the newest sample as a whole. The samples already stored stay valid.*

| Time | Queue before | Result |
|---|---|---|
| 0 ms | 0 frames | sample stored, 3 frames wait |
| 50 ms | 3 frames | sample stored, 6 frames wait |
| 100 ms | 6 frames | first ODT does not fit, sample dropped |
| 120 ms | 6 frames | bus is back, the queue is sent |
| 150 ms | 0 frames | sample stored |

The tool receives the time stamps 0, 50 and 150 ms. The arrival times say little: the first two
samples arrive almost together after 120 ms. The time stamps show the true distance and the gap.

#### 4. Elsewhere

A debugger also reads memory, but it may stop the core, and it needs a debug connection. A trace
unit records every access without software, but needs special pins and tools. UDS can read data by
identifier, but only what the diagnostic design foresees. XCP costs RAM and run time inside the ECU,
and works on a bus that already exists.

**Related**

- [Calibration parameters in components](02_calibration_parameters_in_components.md): where the written values go.
- [A2L generation from descriptions](03_a2l_generation_from_descriptions.md): where names and addresses come from.
- [XCP topic](../../../../03_Interfaces-and-Protocols/05_Automotive/06_XCP/README.md): the protocol itself.
- [Transport and measurement protocols](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/05_Transport-and-Measurement-Protocols/README.md): the package view.

### Summary Section

<!-- Written by me, from memory, after practising. -->
