---
id: ecu-bsw-com-services-n-06-network-matrix-to-configuration
title: Network matrix to configuration
kind: tool
packages: [NeoComVeh, NeoComServices, forwarded_values, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_COM, section: "7.3.5, 7.4" }
  code:
    - { package: NeoComVeh, path: "NeoComScl_NetMtrx/neocomscl_netmtrx_signal_mapping_ecucvalues.arxml" }
    - { package: NeoComVeh, path: "neo_Nds/neo_Nds.neobam" }
    - { package: NeoComVeh, path: "neo_NeoComScl/neo_NeoComScl.neobam" }
    - { package: forwarded_values, path: "_neofwd/ecuc_configuration_values_fwd.arxml" }
    - { package: configuration_output, path: "_neoout/Com_Model_Export.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Network matrix to configuration

### Cue Column
- Where does a signal exist before it is a Com signal?
- Which tool fills Com, PduR, CanIf and FrIf from one source?
- A signal is missing in the program. At which stage do you start to search?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  N["Network files, one per bus"]
  M["Signal mapping"]
  F["neo_Nds: forwarders"]
  G["neo_NeoComScl: signal-layer generator"]
  E["Values for Com, PduR, CanIf, FrIf, LinIf, IpduM"]
  T["Module generators"]
  O1["Com and PduR tables"]
  O2["Copy and conversion code"]
  N --> F
  F --> E
  E --> T
  T --> O1
  N --> G
  M --> G
  G --> O2
  G -->|"callouts, timeouts"| E
  classDef cdd fill:#fff3b0
  classDef srv fill:#e6d9ff,color:#302448
  class N,M,F,G cdd
  class E,T,O1,O2 srv
```
*Two tools read the same network files. One feeds the AUTOSAR modules, the other writes the vehicle layer.*

The car maker describes a network in a large table, the **network matrix**. It says which node sends
which frame, how often, and where each signal sits. The software supplier must turn that table into the
configuration of about ten modules.

Nobody does that by hand. If one signal moves by a bit, Com, the conversion code and the test
description must all follow. So the matrix is imported once and everything else is derived.

#### 2. In the Reference Package

##### The database

The imported data sits in `NeoComVeh/NeoComScl_NetMtrx`. There is one main file per bus and one file for the
signal mapping. Each kind of file counts something different:

| File | What one entry describes | In the invented project |
|---|---|---|
| Network file of a bus | A PDU or a signal that some node on this bus sends | More than this ECU uses |
| Signal mapping | One link between a network signal and an application value | One per signal that is used |
| Com model export | One `ComSignal` or `ComIPdu` of this ECU | 32 signals, 9 PDUs (note 02) |

*So the numbers never match one to one. A network file also holds what other nodes exchange, and what a
variant does not use.*

These files are ECU configuration values. They use the normal ARXML form, but the parameters are the
tool's own. A network signal there is **not yet** a `ComSignal`.

The **signal mapping** is the biggest file and the most interesting one. It answers the question that no
network matrix answers: which application value belongs to which network signal? It names the variable,
the unit conversion and the start value.

Smaller files hold what the matrix cannot know: overrides for single PDUs, a hand-written list of gateway
routes, and general settings. One general file also allocates the work to tasks. It defines the receive and
transmit processes of the signal layer.

##### Tool one: from database to AUTOSAR modules

`neo_Nds` contains no code for the target. Its build manifest `neo_Nds.neobam` lists 29 actions:

| Kind | Actions | Task |
|---|---|---|
| Validate | 1 | Check the database before anyone uses it |
| Forward | 25 | Derive values for other modules |
| Generate | 3 | Documentation pictures and pages |

Each **forwarder** has one target. One derives the CanIf PDUs, one the Com signals, one the PduR paths
for CAN, one the FrIf values and so on. The tool is written for many projects, so a project does not need
every forwarder.

The idea behind forwarding is described in the configuration process topic. The result lands in one file,
`ecuc_configuration_values_fwd.arxml`, together with the forwarded values of all other modules.
**Do not count signals in it.** Several forwarders contribute to the same container, so a
simple text match counts it more than once. Count in `Com_Model_Export.arxml`, where Com has merged its
input.

##### Tool two: from database to signal layer

`neo_NeoComScl` reads the same network files plus the signal mapping. It has two directions:

- **It generates code**: the raw values, the copy functions and one conversion function per PDU.
- **It forwards settings back to Com**: which PDUs get a callout, which get a timeout, and the header with
  the function names.

That is why a PDU can have a callout (note 02) although no network matrix contains the word. The
signal layer needs it, so its tool writes it into the Com configuration.

##### The order

The order follows from the data flow. I read it from the action log of one build:

1. Validate the network database.
2. Run its forwarders: PDUs, Com, PduR, CanIf, FrIf, LinIf.
3. Forward callouts and timeouts from the signal layer into Com.
4. Validate Com, export its merged model, generate `Com_Cfg` files.
5. Generate the signal layer.
6. Validate PduR and generate its tables.

Steps 4 and 5 must work on the same model. The generated copy functions use the symbolic names that
the Com generator defines. If one side is old, the compiler reports an unknown name.

| Question | The standard says | This package does |
|---|---|---|
| Source of the communication configuration | A system description or ECU extract | A database of its own, imported per bus |
| Derived values in Com, PduR, CanIf | Tool matter | One forwarder per target module |
| Scaling between network and application | RTE or application | Signal mapping, generated into the vehicle layer |

#### 3. Worked Example

A new matrix version makes one signal of the invented PDU `Demo_Level` wider, from 8 to 10 bits. The
application value stays the same. Follow the change.

| Stage | Is there a change? | Why |
|---|---|---|
| Network file of the bus | Yes | Length of the signal, and its value range |
| Signal mapping | Check | The application type must be wide enough |
| Forwarded Com values | Yes, by tool | Bit length of the `ComSignal` |
| PduR tables | No | The PDU id and length stay the same |
| Raw value in the signal layer | Yes, by tool | 10 bits need a 16-bit type instead of an 8-bit type |
| Conversion function | Yes, by tool | Type of the raw value |
| Application code | No | Same variable, same scaling |

The largest raw value was 2⁸ − 1 = 255. Now it is 2¹⁰ − 1 = **1,023**. The length and the value range are
two entries in the network file, and both must follow the new matrix. A generator cannot see that one of
them is still old. So compare both after an import, not only the length.

**A signal is missing. Where do I start?** Go against the flow and stop at the first stage where the
signal exists:

1. Is the raw value in the generated copy function? If yes, look at the conversion.
2. Is there a `ComSignal` in `Com_Model_Export.arxml`? If yes, the mapping is missing.
3. Is the signal in the network file? If yes, look at the forwarder log and the overrides.
4. If it is not there either, the matrix or its import is the cause.

Each step cuts the search in half and takes one text search.

#### 4. Elsewhere

Many projects import a DBC, FIBEX, LDF or ARXML system description directly into the vendor's
configuration tool. That tool then derives the modules, often in the same way. The names differ and the
three layers remain: network description, module configuration, generated code. Ask in every project which
file is edited by people. All others are results, and an edit there is lost with the next build.

**Related**
- [Forwarding values between modules](../../../03_Configuration-Process/01_learning/05_forwarding_values_between_modules.md)
- [Build action manifests](../../../03_Configuration-Process/01_learning/03_build_action_manifests.md)
- [02 · Com](02_com.md)
- [03 · PDU router](03_pdu_router.md)
- [07 · Vehicle communication layers](07_vehicle_communication_layers.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
