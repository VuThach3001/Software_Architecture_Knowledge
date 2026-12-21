---
id: ar-software-components-and-vfb-n-03-ports-and-interfaces
title: Ports and interfaces
kind: concept
packages: [NeoESC, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: EXP_VFB, section: "3.2, 3.3, 3.4" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "3.2.2, 3.3.3, 3.4, 4.2.2, 4.2.3, 4.3.1, 4.5, 4.5.1, 4.5.2" }
  code:
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_neoesc_stack.h" }
status: draft
---

# Cornell Notes

## Topic: Ports and interfaces

### Cue Column
- What belongs to a port and what belongs to its interface?
- Can two different ports use the same interface?
- How does a connector identify the intended source?
- What does a communication specification add?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  I["WheelSpeed interface<br/>Speed in km/h"]
  subgraph L["Left sensor instance"]
    P["Provided port · Reading"]
  end
  subgraph D["Display component"]
    A["Required port · LeftWheel"]
    B["Required port · RightWheel"]
  end
  subgraph R["Right sensor instance"]
    Q["Provided port · Reading"]
  end
  P -->|assembly connector| A
  Q -->|assembly connector| B
  P -.->|typed by| I
  Q -.->|typed by| I
  A -.->|typed by| I
  B -.->|typed by| I
  classDef app fill:#cfe8ff,color:#142d46
  class P,Q,A,B app
```
*Four port occurrences share one interface. Only the solid connections tell the display which reading belongs on each side.*

A display has two inputs for wheel speed. The values use the same unit, have the same range and arrive in
the same format. Even a perfect type check could miss a left wheel connected to the right side of the
display. To find that mistake, you need to distinguish three pieces of the model.

A **port** gives a component a named point of interaction. A **port interface** defines what can be
exchanged there. A **connector** in a composition identifies the endpoints that participate in a
particular exchange. In the example the display can call its inputs `LeftWheel` and `RightWheel` while
both sensor instances offer a port called `Reading`.

##### Start with the component type

A software component type owns its port declarations. AUTOSAR calls each declaration a `PortPrototype`.
When a composition uses the same component type twice, both occurrences have the ports declared by that
type. Suppose the sensor type declares just one port. The left sensor's `Reading` and the right sensor's
`Reading` then come from the same declaration. To refer to one of them inside the composition, identify
the component instance as well as the port.

The kind of port tells you which role the component plays. Read the direction from the perspective of the
component that owns the port.

| Port declaration | Sender-receiver example | Client-server example |
|---|---|---|
| `PPortPrototype` | Publishes speed | Offers a calculation |
| `RPortPrototype` | Receives speed | Requests the calculation |
| `PRPortPrototype` | Can provide and require data | Can take both roles where supported |

A port has one interface. A combined provided and required port still references a single interface.
Check the rules for the specific kind of exchange before using a combined port. For instance, the
Software Component Template excludes queued data elements on a `PRPortPrototype`.

##### Follow the interface reference

In ARXML, start at a required port and follow `REQUIRED-INTERFACE-TREF`. On a provided port follow
`PROVIDED-INTERFACE-TREF`. Read the destination kind as well as the referenced path. A sender-receiver
interface contains data elements. A client-server interface contains operations. This distinction tells
you whether to look for the type of a sample or the arguments of a request.

Two ports can refer to the same interface even when they have different local names. Conversely, seeing
`Speed` on two ports tells you little until you resolve the references. One component could publish a
speed value. Another could expose an operation that calculates a speed from two inputs. The two designs
require different interactions.

##### Check the connection and the local behavior

For a simple assembly connection between two components, follow the provider and requester references.
For ordinary sender-receiver data, check that each element the receiver requires has a compatible
counterpart. By default, the elements match by short name. If the connector references an explicit
interface mapping, that mapping takes precedence. Check the data types and the communication policy as
well. A consumer that expects an ordered sequence of events needs a different guarantee from a consumer
sampling the latest value.

A communication specification, or `ComSpec`, captures further details at the port. A queued receiver can
specify how many events it can hold. A receiver of a current value can specify an initial value and a
timeout for monitoring updates. Keeping these settings at the endpoint lets two consumers share an
interface while making different choices about how to handle their inputs.

> [!TIP]
> When reviewing a connection, record the instance, port, interface and selected element on each side. Include the port's communication settings when the expected behavior depends on them.

#### 2. In the Reference Package

The reference package contains one application component type in
`NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml`. Count declarations before evaluating variation points.
There are 15 provided ports and 24 required ports. Of the required ports, six reference sender-receiver
interfaces, two reference client-server interfaces and sixteen reference trigger interfaces. The
generated `Rte_neoesc_stack.h` exposes accessors for a particular build. Its list of callable names
answers a different question from the count of modeled ports.

#### 3. Worked Example

The workshop spins only the left wheel. The left sensor reports 12 km/h and the right sensor reports
zero. The display shows zero on the left and 12 on the right.

Trace `LeftWheel` from the display back through its assembly connector. If the provider reference selects
the right sensor instance, the interface can still match perfectly. Check the other connector before
changing either. In this example the correction is to restore each connector's intended provider
instance. The shared speed definition can stay unchanged.

Repeat the test with the right wheel moving alone. Then try equal speeds on both sides. Equal test inputs
would have concealed the original fault, which explains why an apparently correct straight-line test gave
little evidence about the connections.

#### 4. Elsewhere

The same reasoning applies to two temperature probes wired to an instrument. The measurement
specification defines how to interpret a reading. The terminal label identifies where a lead is
connected. Applying a different temperature to each probe checks that the labels and physical sources
agree.

**Related**
- [04 · Sender–receiver communication](04_sender_receiver.md)
- [05 · Client–server communication](05_client_server.md)
- [06 · Mode, parameter, NV-data and trigger interfaces](06_mode_parameter_nv_trigger_interfaces.md)
- [RTE · RTE API](../../04_RTE/01_learning/02_rte_api.md)
- [Reference package · Top-level composition and flat view](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/02_top_level_composition_and_flat_view.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
