---
id: ar-rte-n-08-measurement-and-calibration-support
title: Measurement and calibration support
kind: concept
packages: [Rte, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SRS_RTE, section: "4.1.6, 4.1.10" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.1, 4.2.9.2, 4.2.9.3, 4.2.9.3.5.1, 4.2.9.4, 5.6.16" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/Rte_McSupportData.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/iocNeeds.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/corepost/Rte_McSupportData_updated.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_neoesc_tasklink.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte.c" }
status: reviewed
---

# Cornell Notes

## Topic: Measurement and calibration support

### Cue Column
- How do you decide where to measure an input?
- What does `Rte_CData` tell the application about parameter storage?
- Why can a measurement increase memory use?
- What does the exported description contribute to a calibration tool?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  S["Measured temperature"] --> C["Component decision"]
  P["Calibrated threshold"] -->|parameter access| C
  C --> D["Cooling request"]
  S -.-> M["Measurement observations"]
  D -.-> M
  M --> T["Engineer compares runs"]
  T -->|select next setting| P
  classDef app fill:#cfe8ff
  classDef rte fill:#ffe4b3
  class C,D app
  class P,M rte
```
*The solid path through the component shows one decision. The dashed paths let an engineer observe the input and result before choosing a setting for another run.*

A cooling request comes on at an unexpected temperature. Record the temperature seen by the controller
and the request it produces. Then identify the threshold the controller actually uses. The first two
observations describe what happened. Changing the threshold for a later experiment changes the behavior
you expect. These are the two jobs of measurement and calibration.

##### Choose the observation point

A quantity can occur in several places. A producer may calculate a sample, publish it through a port and
leave a receiver to read it later. The receiver may work with a copy that remains constant during its
calculation. An instrument watching the latest published value could show a newer sample than the one the
receiver used. Choose the point that answers the question and record when the observation was made.

`SRS_Rte_00153` asks the RTE to make internal data available for measurement. An external reader can sample
a value independently of the runnable that produced it. If the compiler or generator reuses the storage
for an unrelated calculation between calls, the reader could report a plausible but meaningless number.
Providing a stable observation point can therefore cost RAM. Stability here means the storage continues
to represent the intended quantity. Its value can still change with each update.

SWS_RTE 4.2.9.2 describes which objects can be measured. For sender-receiver communication, check the
data element, its use at a port and the requested calibration access. Also check the generator's
measurement support setting. Under `SWS_Rte_05120` the combination of enabled support and read-only or
read-write calibration access for the specified port data leads to an exported measurement description. A
port name alone cannot show whether this information exists.

##### Separate a parameter from its storage

A calibration parameter can be internal to one component type or provided to other components through a
parameter component. Within a type, two instances may share a setting or have distinct values. To
investigate a discrepancy between the left and right controllers, determine whether both refer to the
same setting before changing either one.

For an internal parameter, the component can read through `Rte_CData`. The component gets read-only
access through this API. That tells us how the algorithm consumes the setting. The means by which a
calibration tool changes the active value is a separate integration question. `SRS_Rte_00155` keeps the
application's access independent of the selected storage method.

| Approach | How the experiment changes a setting |
|---|---|
| Offline calibration | Collect measurements, prepare a revised data set and install it between runs |
| Online calibration with hardware support | Hardware can redirect accesses to memory containing modified values |
| Online calibration with a single pointer table | A RAM table can redirect access to a replacement group of parameters |

For the last approach, imagine a threshold and a correction factor grouped together. A calibration tool
can prepare the complete replacement group in another RAM area before redirecting the table entry.
SWS_RTE 4.2.9.3.5.1 illustrates this arrangement. If a calculation reads the threshold before a change
and the correction factor afterward, ask how the integration keeps the pair consistent across the
calculation. A diagram of the memory layout alone cannot answer that timing question.

##### Follow the description to the implementation

During generation the RTE generator supplies `McSupportData` as part of the RTE implementation
description. It associates model objects with information about their representation in the
implementation. A downstream tool can use this intermediate description when preparing an A2L file. The
RTE specification leaves the transport of values between the ECU and an external calibration tool to the
surrounding system.

One `McDataInstance` can contain others. For example, an exported record can have entries for its
individual fields. Count the direct children of the parameter and variable collections to compare their
top-level populations. A recursive count also includes nested elements and answers a different question.

#### 2. In the Reference Package

Under `_neogen/neobuild/module`, open `rtegen/Rte_McSupportData.arxml`. Count only direct
`MC-DATA-INSTANCE` children. There are 128 under `MC-PARAMETER-INSTANCES` and 1,163 under
`MC-VARIABLE-INSTANCES`.

Compare `rtegen/iocNeeds.arxml` with `corepost/Rte_McSupportData_updated.arxml`. The IOC input has 12
measurement descriptor references. The updated description contains 12 `Os_Ioc_` symbols absent from the
original. This gives a concrete reason to check which generation stage supplied the file.

For the component's perspective, look under `_neogen/neobuild/filegroup/includes/rtegen`. The application
header `Rte_neoesc_tasklink.h` defines six `Rte_CData_` macros. Follow the expansions into the generated
`Rte.c` to investigate how the component obtains its settings.

#### 3. Worked Example

Assume a controller requests cooling whenever its sampled temperature is at least the threshold. For this
example it has no filtering, delay or hysteresis. Replay the same samples of 78, 81 and 83 degrees
Celsius in two runs.

With a threshold of 82 degrees, only the third sample produces a request. With a threshold of 80 degrees,
the second and third do. If both runs produce identical requests, check the active parameter instance and
the controller's actual samples before blaming the comparison. A tool could have changed the other
controller's setting, or the recorded samples could come from a different observation point.

#### 4. Elsewhere

Another system might expose a small set of variables through a debugger and load constants only between
runs. Keep the same experiment record in either setting. Identify the build, parameter set, component
instance, units and sampling point. Without them, two traces that appear to show the same quantity can
describe different decisions.

**Related**
- [01 · RTE role and generation phases](01_rte_role_and_generation_phases.md)
- [02 · RTE API](02_rte_api.md)
- [Reference package · A2L parts and merge](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build/01_learning/03_a2l_parts_and_merge.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
