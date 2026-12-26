---
id: ar-software-components-and-vfb-n-01-virtual-functional-bus
title: Virtual functional bus
kind: concept
packages: [NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_VFB, section: "2, 3.4, 3.6" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "3.1, 3.2.1, 3.3.2, 3.3.3" }
  code:
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_toplvlcomposition_swcd.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_extr.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_flatview_swcd.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Virtual functional bus

### Cue Column
- What can you check before deciding where software runs?
- How can one sender reach both a local and a remote receiver?
- Which part of a design tells you where to look for a network frame?
- How could moving a display change the age of its input?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  subgraph V["Logical connections"]
    S["Speed estimate"] -->|speed| L["Limiter"]
    S -->|speed| D["Display"]
  end
  subgraph P["One possible deployment"]
    A["ECU A · Estimate and limiter"] ---|network| B["ECU B · Display"]
  end
  S -.-> A
  L -.-> A
  D -.-> B
  classDef app fill:#cfe8ff,color:#142d46
  class S,L,D app
```
*Follow the dotted lines to the ECUs. Only the display connection crosses the network in this deployment.*

A speed estimator publishes one value. A limiter uses it to make a decision, and a display shows it to
the driver. To review that design, you can start by asking whether both consumers receive the intended
quantity in the right units. You can answer a surprising number of questions before anyone chooses where
to put the display software.

The **virtual functional bus** (VFB) is the AUTOSAR view of how software components interact across a
system. A component exposes ports. A port interface describes what can pass through a port, and
connectors identify the partners in a particular assembly. Together they let you follow the speed value
from its source to both consumers. The word *bus* can be misleading here. Drawing the two connections
commits the design to two communication relationships. The number of network frames is still open.

##### Read the design in two passes

First, follow the application. Start at the display's required port and look up its interface. For a
sender–receiver connection, identify the data element it expects. Then follow the connector to the
provider and check that the offered data satisfies the receiver's contract. The port names can differ. An
input called `RoadSpeed` can connect to an output called `Estimate` if the ports and their communication
properties are compatible.

A useful review goes one step further. Suppose two estimators publish values with identical types and
units. One measures the speed of a particular wheel, the other estimates vehicle speed. The connector
identifies which estimate reaches the display. A type check alone cannot tell you which one the driver
should see.

Second, follow the deployment. The system designer assigns the atomic component instances to electronic
control units (ECUs). The endpoints of each connection now have locations. On each ECU the runtime
environment (RTE) provides the component-facing interface. It can handle local exchanges and route remote
data through the communication services of the basic software. A bus trace becomes useful once you know a
particular connection crosses the ECU boundary.

| Question | Evidence to inspect |
|---|---|
| What value can the display read? | Port interface and data element |
| Which estimator supplies it? | Connector and component instance references |
| Does the value leave this ECU? | Placement of the two endpoints |
| When can a new value appear on screen? | Actual transfer and sampling times |

##### What changes when a component moves?

Move the display to the estimator's ECU and keep its port contract and connector. The diagram of
application partners can stay the same. The integrator now needs a local route to the display. A search
for the old network frame might turn up nothing even while the display works correctly. Conversely,
another remote consumer might keep that frame in use after the move.

This separation also helps when testing a component in isolation. A test provider can offer the expected
speed through a compatible port. Feed the display values just below and above its rounding threshold and
check the digits. That test exercises the display logic. To establish how old the displayed value can
get, repeat the check with the actual deployment and timing.

> [!TIP]
> When reporting a stale input, record the producer, consumer, sample time and observation time. Add a frame identifier only after locating the network route.

#### 2. In the Reference Package

In the reference package, open `config_toplvlcomposition_swcd.arxml` under `NeoConf/__CONFIG/`. Its
assembly connectors describe pairs of endpoints before variant selection. To check placement, switch to
`config_ecu_extr.arxml`. Its single `SWC-TO-ECU-MAPPING` contains the component references and one ECU
reference.

Compare those component target paths with the prototype paths in `config_ecu_flatview_swcd.arxml`. Both
sets must contain the same paths. That check connects the extract to its configured flat view. Dividing the
connector count in the first file by the placement count in the second would mix two views and two
different units.

#### 3. Worked Example

A speed sample is taken at 40 ms. Assume it becomes available locally at 41 ms and reaches a remote
receiver at 47 ms. Both receivers sample their inputs at 45 ms and again at 55 ms. There are no later
publications during this interval.

| Read time | Local limiter | Remote display |
|---|---|---|
| 45 ms | Sees the new sample | Still sees the previous sample |
| 55 ms | Sees the same sample again | Sees the sample taken at 40 ms |

At its first successful observation of the new sample, the display reads a value that is 15 ms old. Only
7 ms elapsed between measurement and remote availability. The remaining 8 ms came from waiting for the
next read. Speeding up the transfer by 1 ms would still miss the 45 ms read. Getting the sample there by
44 ms would let the display use it a full read period sooner.

These are assumed times for one example. To use the result in a design review, obtain the corresponding
timestamps for the deployed route and account for variation across cycles.

#### 4. Elsewhere

In a desktop simulation, a test harness could deliver the sample immediately each time the estimator
runs. That makes a useful test of the logical connections. To test the timing failure above in the same
harness, let the producer and consumer advance on separate schedules and delay delivery until 47 ms. The
two tests answer different questions about the same application.

**Related**
- [02 · Component types](02_component_types.md)
- [08 · Compositions and connectors](08_compositions_and_connectors.md)
- [RTE · RTE role and generation phases](../../04_RTE/01_learning/01_rte_role_and_generation_phases.md)
- [Reference package · ECU extract and flat map](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/03_ecu_extract_and_flat_map.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
