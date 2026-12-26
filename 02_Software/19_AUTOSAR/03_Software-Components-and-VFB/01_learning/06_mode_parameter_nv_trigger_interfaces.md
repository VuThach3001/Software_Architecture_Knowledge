---
id: ar-software-components-and-vfb-n-06-mode-parameter-nv-trigger-interfaces
title: Mode, parameter, NV-data and trigger interfaces
kind: concept
packages: [configuration_output, NeoESC]
sources:
  spec:
    - { release: R19-11, document: EXP_VFB, section: "8.2, 8.3, 8.4, 8.5, 10.1.1" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "2.2.3.1, 2.2.3.2, 4.2.4, 4.2.5, 4.2.6, 4.5.3, 4.5.4, 4.5.5, 13.2.4" }
  code:
    - { package: configuration_output, path: "_neoout/WdgM_Cfg_SWCD.arxml" }
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml" }
    - { package: NeoESC, path: "NeoESC/NeoESC_TaskLink/neoesc_tasklink_SWCD.arxml" }
    - { package: configuration_output, path: "_neoout/NvM_General_Cfg_SWCD.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Mode, parameter, NV-data and trigger interfaces

### Cue Column
- How does a mode request differ from a switch?
- Where can two components obtain the same calibration setting?
- Which model element supplies an initial NV value for an unconnected required port?
- What can a trigger tell a receiver about a new sample?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["What does the consumer need?"]
  A --> M["Which operating state applies?"]
  A --> P["Which setting should I use?"]
  A --> N["Which retained data should I access?"]
  A --> T["When should I react?"]
  M --> MS["ModeSwitchInterface"]
  P --> PA["ParameterInterface"]
  N --> NV["NvDataInterface"]
  T --> TR["TriggerInterface"]
  classDef app fill:#cfe8ff,color:#142d46
  class MS,PA,NV,TR app
```
*A controller can need all four contracts at once. Follow one question from the controller to the interface that answers it.*

Imagine a controller that adjusts a seat. It can move only in an enabled mode, uses a calibrated travel
limit, remembers a preferred position and reacts when a new position sample becomes available. All four
requirements could involve small integers in C. Choosing a port interface by the size of those integers
would hide what each one means.

##### Who decides the operating mode?

A mode manager decides which mode applies. A client might ask for the enabled mode while the manager
still has a reason to keep the seat disabled. Model that request through a sender-receiver interface. The
manager communicates the resulting switch through a `ModeSwitchInterface`. The client can then react to
the actual change. Acting on the request alone would let the requester bypass the decision.

A mode switch interface contains a mode group prototype. Follow its type reference to the
`ModeDeclarationGroup` that defines the possible modes. A client can use the distinction between entering
and leaving a mode to decide which work to start or stop. To investigate a missing response, check the
selected mode group and the transition the client expects. A switch may also have an acknowledgement
configured on the sender side.

This distinction has a deployment consequence. Under `constr_4000`, mode switch ports connect within one
ECU. A request carried by sender-receiver communication can cross an ECU boundary. If the requester moves
to another ECU, trace the request to the responsible manager and then examine the local switch
separately.

##### Where does the setting come from?

A `ParameterInterface` exposes one or more parameter data prototypes. For example, two controllers can
require the same travel limit from a parameter component. The component that supplies the values has a
provided port. Each consumer has a required port with a compatible interface. A parameter component needs
no runnable to publish its values at intervals.

A connector in this model establishes access to a setting. It does not imply periodic network traffic.
The same arrangement can expose fixed values or calibration parameters. To investigate an unexpected
initial setting, inspect the communication specifications on the relevant ports.
`ParameterProvideComSpec` and `ParameterRequireComSpec` can carry initial values. Keep the port context
when comparing two uses of the same interface.

##### Which value must survive a restart?

The preferred position changes when the occupant saves a new setting. Model access to that retained data
with an `NvDataInterface`. An NV block component can manage the associated memory block. The application
sees a data element through its port. A separate client-server model can expose operations of the
nonvolatile memory manager.

Start with the connection when tracing an unexpected position after startup. For a required port that
remains unconnected, an `NvRequireComSpec` can supply an initial value. On the providing side, an
`NvProvideComSpec` can describe initial values for the corresponding RAM and ROM blocks. An observed
initial value is therefore weak evidence of a successful restore. Check the connection and the block
handling before concluding that a previous save reached storage.

##### What starts the work?

A `TriggerInterface` names occurrences to which connected sinks can react. For example, the sensing
component can issue a trigger when a new sample is ready. The seat controller still needs a way to obtain
the position. Give it a separate data access and specify when the producer makes the sample available
relative to the trigger.

A trigger can have a period expressed in time or angle. Its processing policy can also select queued
handling. These are separate decisions. The period describes recurrence. A queue holds pending
occurrences when work arrives faster than a sink processes it. Check the final RTE configuration for the
queue size and any override of the modeled policy.

> [!TIP]
> Check both the trigger and the data path. Even a queue of pending triggers cannot reconstruct earlier positions from a single location holding only the most recent sample.

#### 2. In the Reference Package

In the reference package, `_neoout/WdgM_Cfg_SWCD.arxml` declares mode switch interfaces. Follow each
`MODE-GROUP` to its type reference. In `NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml`, some required ports
refer to trigger interfaces, and the file also contains external trigger events. A port and an event are
different model elements, so their counts can differ.

The parameter and NV examples above are illustrative. In
`NeoESC/NeoESC_TaskLink/neoesc_tasklink_SWCD.arxml`, the parameter prototypes sit under
`SHARED-PARAMETERS`. In `_neoout/NvM_General_Cfg_SWCD.arxml`, client-server interfaces describe
operations. Check the owning element and the interface type before classifying either file by its name.

#### 3. Worked Example

A sensor publishes positions of 12, 14 and 17 mm, issuing one trigger after each update. Assume all three
occurrences are queued successfully and the consumer runs only after the third publication. Each handler
reads the same latest-value location. No other updates occur.

Assume one invocation per queued occurrence. The handler runs three times and reads 17 mm each time. That
is one distinct position. If the controller needs all three samples, give the data path enough capacity
to preserve the sequence and define how each execution consumes a sample. If it only needs the newest
position, repeated work may be unnecessary. Decide which behavior the controller requires before sizing a
queue.

#### 4. Elsewhere

A small standalone controller might use a state variable, a table of constants, a saved record and a
callback. Review who owns each value, what happens at startup and whether a late consumer can recover
missed samples. The AUTOSAR port model makes those questions visible at component boundaries.

**Related**
- [03 · Ports and interfaces](03_ports_and_interfaces.md)
- [07 · Three levels of data types](07_data_types_three_levels.md)
- [RTE · Measurement and calibration support](../../04_RTE/01_learning/08_measurement_and_calibration_support.md)
- [Reference package · Processes wrapped as runnables](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/09_processes_wrapped_as_runnables.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
