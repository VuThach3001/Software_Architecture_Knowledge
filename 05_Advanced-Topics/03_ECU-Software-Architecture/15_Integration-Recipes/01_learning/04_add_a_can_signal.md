---
id: ecu-integration-recipes-n-04-add-a-can-signal
title: Add a CAN signal
kind: recipe
packages: [NeoComVeh, NeoComServices, configuration_output, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_COM, section: "7.2.2, 7.2.3, 10.1.14" }
  code:
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_NetMtrx" }
    - { package: configuration_output, path: "_neoout/Com_Model_Export.arxml" }
    - { package: configuration_output, path: "_neoout/Com_Cfg_SymbolicNames.h" }
    - { package: configuration_output, path: "_neoout/Com_PBcfg.c" }
    - { package: logs, path: "_neolog/neofw/project.log" }
status: reviewed
---

# Cornell Notes

## Topic: Add a CAN signal

### Cue Column
- Which three containers describe a signal on the network side?
- Which containers connect the network signal to an application variable?
- Which entries are missing if a signal arrives in Com but not in the application?
- In which order do I check the generated files?
- How do bit position, factor and offset give the physical value?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  F["CAN frame"] --> S["Com signal<br/>bits from the PDU"]
  S --> R["Raw value"]
  R --> C["Conversion<br/>factor, offset, checks"]
  C --> A["Application variable"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef cdd fill:#fff3b0,color:#4a4010
  classDef app fill:#cfe8ff,color:#17324d
  class F,S svc
  class R,C cdd
  class A app
```
*A received signal passes three stations. A new signal needs an entry for each of them.*

AUTOSAR Com takes the bits of a signal out of a PDU, puts them into the byte order of the CPU and extends the sign
(SWS_COM 7.2.3). It does not know that a raw value means percent or kelvin. Somebody above Com has to
scale it. So "add a signal" means two jobs: the network side and the application side.

General topic: [Communication Stack](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/README.md).

#### 2. In the Reference Package

The recipe follows received signals of a CAN sub-bus through all files. Their names are not shown here.
All inputs are in `NeoComVeh/NeoComScl_NetMtrx`: database files for the buses, and one large signal mapping. How the
tools work is in the topic [Com Services](../../11_Basic-Software/04_Com-Services/README.md).

##### What you need first

- The network matrix with the new signal: PDU, start bit, length, byte order, factor, offset, start value.
- The variable that the application wants, with its unit and its internal resolution.
- An agreement about failure: which value does the application see when the signal is missing or not
  valid?

##### The steps

| # | File | Change | Check |
|---|---|---|---|
| 1 | Database file of the bus | Import the new network matrix | The file contains the new signal |
| 2 | Same file, *signal* | Length, coding, scaling, limits, unit | Compare with the matrix |
| 3 | Same file, *signal instance* | Place in the PDU: bit position and byte order | No overlap with a neighbour |
| 4 | Same file, *network port* | This ECU receives the instance | The port exists for this ECU |
| 5 | Signal mapping, *application port* and *variable* | Data type, start value, name of the variable, its unit and conversion | The unit is the one the application wants |
| 6 | Signal mapping, *processing link* | Join network port and application port, with both scalings | Its condition is true in your variant |
| 7 | Signal mapping, *evaluation* | Which raw values mean "error", and what to do then | Reviewed with the owner of the function |
| 8 | – | Build | Follow the signal through the generated files |

Steps 2 to 4 are the content of the import, not manual work. The database is a copy of the network
matrix. If you correct a bit position by hand, the next import removes your change. A wrong matrix must be
corrected at its source.

Steps 5 to 7 are engineering work. Nobody can import the answer to "which variable gets this value".

The recipe has no schedule step. The receive functions of the signal layer already have their places in the tasks, and a new
signal in a known PDU uses them. A signal in a **new** PDU needs more: the PDU itself, its identifier filter and its route.
See [CAN Stack](../../11_Basic-Software/03_CAN-Stack/README.md).

##### What is generated

| Station | Generated file in `_neoout` | What to look for |
|---|---|---|
| Com | `Com_Model_Export.arxml` | One `ComSignal` with position and length |
| Com | `Com_Cfg_SymbolicNames.h`, `Com_PBcfg.c` | The symbolic name and the table row |
| Raw value | Raw signal file and receive copy file of the signal layer | A variable, and a call of `Com_ReceiveSignal` |
| Conversion | One file per PDU | The calculation with factor and offset |
| Start value | Init file of the signal layer | Your start value in the application's resolution |
| Description | A generated `_neoparvar.xml` | The variable is declared as a message, so the components can use it |

The last row closes the circle to [note 01](01_add_an_application_component.md). The signal layer sends
a normal message. `FanDemo` receives it like any other message and does not know that it came from a bus.

##### Verify from the end

Read the table above from the bottom to the top. Start with the application variable:

1. Is there a conversion that writes it? If yes, all stations before it probably work.
2. If not, is there a raw variable? Then the application side is missing.
3. If not, is there a `ComSignal`? Then the signal layer does not use the signal.
4. If not, the network side is missing. Look at the validation action of `neo_Nds` in the action log.

##### What to check

| Check | Why | Where |
|---|---|---|
| The condition of the processing link is true in your variant | Conversion and start value are generated only for an active link | The conversion file contains the signal |
| Bit position and byte order | A wrong order makes the value jump | Compare the raw value with a bus trace |
| Direction and unit of the factor | The value would be wrong by a constant factor | Conversion file |

More than half of the receive links in the mapping have a condition, so conditions are normal there. When you
copy an existing link as a pattern, you also copy its condition.

#### 3. Worked Example

`FanDemo` gets a request from another ECU: "run the fan with at least this duty". All names and numbers
are invented.

| Property | Network side | Application side |
|---|---|---|
| Name | `Demo_FanSpdReq` | `FanDemo_rReq` |
| Place | Byte 2 of an 8-byte PDU, 8 bits | – |
| Resolution | 0.5 % per bit, offset 0 | 0.1 % per bit |
| Range | 0 to 200, and 255 means "not available" | 0 to 1,000 |
| Start value | – | 300 (30 %) |

**One frame.** The bus trace shows `00 00 5A 00 00 00 00 00`.

1. Com takes byte 2: 5A hex = 90.
2. The physical value is 90 × 0.5 = 45 %.
3. The application value is 45 / 0.1 = **450**.

In one step: application value = raw × 0.5 / 0.1 = raw × 5. This factor 5 should be visible in the
conversion file in some form.

**A second frame** has FF in byte 2. Without step 7 the conversion gives 255 × 5 = 1,275, which is 127.5 %. With the
evaluation in place, the pattern means "not available" and the function uses its substitute value of 30 %.

**The search.** In the first build, `FanDemo_rReq` stays at 300, although the trace shows 90. The raw variable
shows 90 too. So Com and the copy are correct. The conversion file of the PDU does not contain the signal. The
developer had copied a link that is only active in another variant. After the correction the value is 450.

#### 4. Elsewhere

| Station | Reference package | AUTOSAR with RTE | Simple project with a DBC file |
|---|---|---|---|
| Source | Own database per bus | System description, ECU extract | DBC file |
| Raw to physical | Generated signal layer | RTE data conversion, or the component | Generated unpack function |
| Way to the application | Message | Port of a component | Global variable or function |

A DBC generator needs one step for the whole path. It has no place for "which variable" and "what if the value is not
valid", so the application code must answer these questions itself.

**Related**
- [Forwarding values between modules](../../03_Configuration-Process/01_learning/05_forwarding_values_between_modules.md) · [System constants and conditions](../../04_Description-Formats/01_learning/04_system_constants_and_conditions.md)
- [Message-based data exchange](../../10_RTE-and-Legacy-Processes/01_learning/07_message_based_data_exchange.md)
- Next: [Add an NV block](05_add_an_nv_block.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
