---
id: ar-software-components-and-vfb-n-02-component-types
title: Component types
kind: concept
packages: [NeoConf, NeoESC]
sources:
  spec:
    - { release: R19-11, document: EXP_VFB, section: "3.5, 3.7, 6.3, 6.4, 6.5" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "3.2.1, 3.2.3, 3.2.4, 3.3.1, 3.3.2" }
  code:
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_flatview_swcd.arxml" }
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml" }
status: draft
---

# Cornell Notes

## Topic: Component types

### Cue Column
- What does atomic mean for an AUTOSAR component?
- Where would you put a sensor's conversion curve?
- Can a composition own its own control algorithm?
- How can two uses of a type have different connections?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  T["Software component type"] --> A["Atomic type"]
  T --> C["Composition type"]
  T --> P["Parameter type"]
  A --> X["Application"]
  A --> Y["Sensor / actuator"]
  A --> Z["Service"]
  A --> Q["ECU abstraction"]
  A --> D["Complex driver"]
  classDef app fill:#cfe8ff,color:#142d46
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef driver fill:#fff3b0,color:#423616
  class X,Y app
  class Z svc
  class Q ecu
  class D driver
```
*The R19-11 template gives software component types three direct branches. The bottom row shows a selection of atomic specializations.*

A controller reads a temperature in degrees Celsius. Somewhere, a sensor produces a voltage, an input
circuit measures it and software converts the result using a characteristic curve. If the sensor changes,
which part of the design should you expect to revisit? The answer depends on the responsibilities
assigned to the components.

A **software component type** describes a reusable design, including the ports through which it interacts
with the rest of the system. Two distinctions help when reading a model. First, find out what the type
can contain. Then identify the role it plays in this system.

##### Read the structure first

An **atomic** software component type is a leaf in the component hierarchy. You can describe its internal
behavior, including the runnable entities that perform its work. A team can agree on the external ports
before supplying that behavior. If you have only an early description of the ports, the missing runnable
list tells you little about how much work the finished component will do.

A **composition** groups component prototypes and connects their ports. It can expose selected ports at
its own boundary. You can then use that composition inside a larger one. The grouping contributes no
executable algorithm of its own. If a design needs a new calculation between two children, identify an
atomic component that will perform it and describe the connections to that component.

A **parameter** component supplies parameter values through provided ports. It has no runnable behavior.
An example would be a set of thresholds that several controllers read. When the requirement changes from
supplying a threshold to computing a new threshold from live inputs, you need to locate the calculation
in a component with behavior.

The distinction matters when reading the two AUTOSAR documents together. The VFB explanation introduces
the contrast between a hierarchy and its atomic parts. For the precise list of subtypes in the R19-11
model, use the Software Component Template, sections 3.2.1, 3.2.3 and 3.2.4. In particular,
`ParameterSwComponentType` has its own branch.

##### Choose the role of an atomic component

| Component role | Question it can answer in an example design |
|---|---|
| Application | Should the fan run given the temperature and requested cooling? |
| Sensor/actuator | What temperature does this sensor's measured voltage represent? |
| ECU abstraction | How can software obtain an electrical measurement on this board? |
| Service | How can a client use a standardized basic software service? |
| Complex driver | Where can hardware-specific processing with direct peripheral access live? |

Follow the temperature path from the board upwards. The ECU abstraction can hide how this board acquires
the electrical value. The sensor component understands the particular part and converts the measurement
into a physical quantity. The application decides what to do with that quantity. A change to the input
circuit and a change to the sensor curve now lead to different review tasks.

The decision to use a complex driver needs a reason of its own, such as a peripheral that needs
specialized interrupt handling. Seeing a physical quantity in application code is perfectly ordinary. It
does not imply that the application reads the peripheral directly.

##### Separate a type from its use

A `SwComponentPrototype` gives a type a role inside a particular composition. A cooling module may
contain `Inlet` and `Outlet` prototypes that both reference a type called `TemperatureReader`. Each can
connect to a different measurement source. Changing the type's interface requires checking both uses.
Changing the source connected to `Inlet` can leave `Outlet` untouched.

Modeling those two uses raises a separate implementation question. If the reader remembers a previous
sample, where does each instance keep its history? A test that feeds different temperatures to the two
channels can reveal accidental sharing even when both sets of ports are connected correctly.

#### 2. In the Reference Package

Read the `TYPE-TREF` destination on each prototype in `NeoConf/__CONFIG/config_ecu_flatview_swcd.arxml`.
In this file, 35 reference application types, 22 service types, 22 complex driver types and 12 ECU
abstraction types. These four counts cover all 91 prototypes in the file.

One application reference resolves to the type declared in `NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml`.
That type has 19 runnable declarations before variant selection. It is a useful check on the meaning of
atomicity. A single leaf in the hierarchy can offer many entry points.

#### 3. Worked Example

Suppose a cooling assembly contains the two temperature readers above and a single `FanDecision`
application. A connector takes each reader's output to a different required port of the decision
component. Assume both readers are valid instances of the same type.

There are three child prototypes and two distinct child types. Adding a third reader of the existing type
would change the first count to four while the second stays at two. The enclosing composition is outside
both counts.

Now replace only the inlet sensor with a part that needs a different conversion. If the reader already
accepts a calibration curve for each instance, check the inlet's data and retest its output. With a fixed
curve built into the implementation, the change could require a different reader type. In either case,
check units, range and failure behavior before deciding whether `FanDecision` can stay as it is.

#### 4. Elsewhere

A small hand-written controller might keep the input driver, conversion and decision in a single source
file. To find the same boundaries, ask which lines would change for a different board, a different sensor
and a different cooling policy. Those three questions help identify useful interfaces before splitting
the file.

**Related**
- [03 · Ports and interfaces](03_ports_and_interfaces.md)
- [08 · Compositions and connectors](08_compositions_and_connectors.md)
- [RTE · RTE role and generation phases](../../04_RTE/01_learning/01_rte_role_and_generation_phases.md)
- [Reference package · Native component vs legacy process](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/10_native_component_vs_legacy_process.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
