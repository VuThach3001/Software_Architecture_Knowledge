---
id: ar-measurement-and-calibration-n-02-calibration-parameters-in-components
title: Calibration parameters in components
kind: concept
packages: [Rte, NeoCalSup, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "2.2.2, 2.2.3.1, 2.2.3.2, 2.2.3.3, 3.2.4, 5.2.4.1.3, 5.4.3, 5.7.4" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.3.1, 4.2.9.3.3, 4.2.9.3.4, 4.2.9.3.5, 4.2.9.3.5.1, 4.2.9.3.5.2, 4.2.9.3.5.3, 4.2.9.3.5.7, 4.2.9.3.6, 5.6.16, 5.6.17" }
  code:
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_rte_ecucvalues.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_flatview_swcd.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/Rte_McSupportData.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/ar_input_arxml_files.lst" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_Write.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_WriteSub.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_Ovl.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme_SetCalpage.c" }
status: reviewed
---

# Cornell Notes

## Topic: Calibration parameters in components

### Cue Column
- Two instances of a component: when do they share a value?
- Who allocates the memory of a parameter, the component or the RTE?
- How can a constant in flash change while the engine runs?
- What does each method cost in RAM?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  S["sharedParameter<br/>one value per component type"] -->|"Rte_CData"| R["Runnable reads the value"]
  I["perInstanceParameter<br/>one value per instance"] -->|"Rte_CData"| R
  C["constantMemory<br/>one value, owned by the component"] -->|"direct access"| R
  P["Parameter component<br/>values for many components"] -->|"port, Rte_Prm"| R
  classDef app fill:#cfe8ff,color:#17324d
  classDef rte fill:#ffe4b3,color:#4a3310
  class R,C app
  class S,I,P rte
```
*Four places for a parameter. They differ in who shares the value and who allocates it.*

For the running software a calibration parameter is a constant: the code only reads it. For the
engineer it is a knob. The component design answers a first question: **who shares the knob?**

| Kind | Shared by | Memory from | Access |
|---|---|---|---|
| `sharedParameter` | all instances of one component type | RTE | `Rte_CData` |
| `perInstanceParameter` | nobody, each instance has its own | RTE | `Rte_CData` |
| `constantMemory` | all instances of one component type | the component | direct |
| parameter component with a `ParameterInterface` | every connected component | RTE | `Rte_Prm` |

A parameter component has no code. It owns only provide ports. `constantMemory` avoids the detour
through the RTE, for example in object code. The price: the RTE cannot redirect it and does not list
it in its support data. The A2L step must learn about it in another way.

A parameter can be a single value, a block of values, a curve or a map. Its start value comes from
the prototype. A separate set of calibration values can replace it for one instance, for example
with the result of an earlier calibration.

##### Three settings decide what the tool may do

`swCalibrationAccess` is `notAccessible`, `readOnly` or `readWrite`. The default is `notAccessible`.
`swImplPolicy` must fit: only `standard` allows `readWrite`. A `fixed` parameter may become a
preprocessor define, so there is no memory to change. `swAddrMethod` selects the memory section.

##### Changing a constant at run time

The RTE specification calls this **data emulation**: the software reads a modified value and does
not notice it. The RTE supports one software method per build.

| Method | How the read works | RAM needed |
|---|---|---|
| none (direct access) | flash address, hardware may redirect it | outside the RTE |
| single pointered | table in RAM, then the group | table, plus the replaced groups |
| double pointered | base pointer in RAM, table, then the group | base pointer, plus a table copy and the replaced groups while calibrating |
| initRam | RAM copy made at startup | a copy of every supported parameter |

A **group** holds the parameters of one instance (or one type, for shared ones) with the same
`swAddrMethod`. The table redirects a whole group, never one value.

#### 2. In the Reference Package

The RTE does not take part in calibration here. Its configuration sets the calibration support to
`NONE`. The generated `Rte.c` holds 128 parameters as `volatile const` objects: 31 belong to six
software components (one of them a complex driver), 97 to basic software modules. Each of the 31 `Rte_CData` functions reads its
object directly. `volatile` matters: without it the compiler could use the start value and skip the
read.

The input descriptions contain more: 291 per-instance and 11 shared parameters, but no parameter
component. A description alone allocates nothing:

| Step | Parameters |
|---|---:|
| Described: 97 in basic software, 205 in component types | 302 |
| In component types without an instance in the ECU | −168 |
| Switched off by a variation point | −6 |
| Allocated in `Rte.c` | 128 |

About 95,000 more parameters come from the package's own description format and not from AUTOSAR.

When calibration is enabled, the redirection is the job of `neo_Dme` in `NeoCalSup`. It uses overlay
hardware of the microcontroller and two pages: page 0 is the **reference page** in flash, page 1 is
the **working page**.

```mermaid
flowchart LR
  W["Write to page 1"] --> Q{"Block already<br/>in RAM?"}
  Q -->|"no"| D{"Differs from<br/>flash?"}
  D -->|"no"| E["Done, no RAM used"]
  D -->|"yes"| A["Take a RAM block,<br/>copy flash, redirect"]
  Q -->|"yes"| N["Write new bytes"]
  A --> N
  classDef drv fill:#fff3b0,color:#4a4010
  class W,Q,D,E,A,N drv
```
*RAM is spent only for blocks that really differ. Without a free RAM block or redirection entry the request
fails with "out of RAM".*

- A write to page 0 is rejected.
- The page of the ECU and the page of the XCP tool are two separate values. The tool can prepare
  page 1 while the ECU still runs on page 0.
- A page switch covers all data. The XCP segment number is ignored.
- The only page copy allowed is 0 to 1. It drops all redirections, so page 1 equals flash again.

#### 3. Worked Example

Invented values. A software has 20 groups of 500 bytes each, so 10,000 bytes of parameters. A
pointer needs 4 bytes. An engineer tunes parameters of one group.

| Method | RAM without a change | RAM with one changed group |
|---|---:|---:|
| initRam | 10,000 bytes | 10,000 bytes |
| single pointered | 20 × 4 = 80 bytes | 80 + 500 = 580 bytes |
| double pointered | 4 bytes | 4 + 80 + 500 = 584 bytes |

The double pointered method has a second advantage: the last step is one write to the base pointer,
so many prepared groups become active together. With a single pointer each group is switched on its
own. The price is one more read for each access.

Now add instances. A fan component is used twice. `fanOnTemp` is per instance, `fanMinTime` is
shared. Memory holds two objects for the first and one for the second. If the tool changes
`fanMinTime`, both fans react.

#### 4. Elsewhere

A small ECU can keep a few parameters in non-volatile memory and change them with a diagnostic
service. The RTE specification describes this case too. A desktop simulation can simply load a
parameter file at start. Both work without overlay hardware. Neither lets you turn a knob on
thousands of parameters in a running engine.

**Related**

- [Measurement and calibration support](../../04_RTE/01_learning/08_measurement_and_calibration_support.md): the RTE view and a single pointered example.
- [XCP module](01_xcp_module.md): how the write command arrives.
- [A2L generation from descriptions](03_a2l_generation_from_descriptions.md): how the tool finds the parameter.
- [A2L parts and merge](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build/01_learning/03_a2l_parts_and_merge.md): the parameters from the other format.
- [Calibration and measurement](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/15_Calibration-and-Measurement/README.md): the package topic.

### Summary Section

<!-- Written by me, from memory, after practising. -->
