---
id: ecu-bsw-can-stack-n-07-configuration-generators
title: Configuration generators
kind: tool
packages: [NeoCanStack, configuration_output, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_CANStateManager, section: "10.2.3, 10.2.4" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf.neobam" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_Generate.oaw" }
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_Validate.chk" }
    - { package: NeoCanStack, path: "NeoCanStack/CanSM/CanSM.neobam" }
    - { package: NeoCanStack, path: "NeoCanStack/CanSM/CanSM_Generate_CfgC_StaticCode_c.xpt" }
    - { package: NeoCanStack, path: "NeoCanStack/CanSM/CanSM_Validate.chk" }
    - { package: NeoCanStack, path: "NeoCanStack/CanNm/CanNm_FullVariant.neobam" }
    - { package: NeoCanStack, path: "NeoCanStack/CanNm/cannm/CanNmGenerator.java" }
    - { package: NeoCanStack, path: "NeoCanStack/CanNm/cannm/templates/CanNm_Cfg_c.ftl" }
    - { package: NeoCanStack, path: "NeoCanStack/CanTrcv/CanTrcv.neobam" }
    - { package: NeoCanStack, path: "NeoCanStack/neo_Can/neo_CanMcan.neobam" }
    - { package: configuration_output, path: "_neoout/CanSM_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/NeoCanStack_Report.csv" }
status: reviewed
---

# Cornell Notes

## Topic: Configuration generators

### Cue Column
- Which two generator technologies live in this one package?
- What is the difference between a forwarder and a generator?
- Who may add values to the CanIf configuration?
- How does 0.2 s become the number 20 in C?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  N["Network description<br/>frames, timing"] --> F["Forwarders<br/>add missing values"]
  P["Project values"] --> F
  F --> M[("Merged<br/>configuration")]
  M --> V{"Validators"}
  V -->|"error"| S["Build stops"]
  V -->|"fine"| G["Generators"]
  G --> C["C files, headers,<br/>report"]
  classDef srv fill:#e6d9ff,color:#302448
  class F,V,G srv
```
*Forwarders change the configuration. Validators only read it. Generators write the code.*

The build runs small steps called **actions**. Each module lists its own in a manifest file. The general
mechanism is in
[Build action manifests](../../../03_Configuration-Process/01_learning/03_build_action_manifests.md).
This note shows what the CAN package does with it.

#### 2. In the Reference Package

**Two technologies in one package.** The five modules do not share one generator.

| | Xpand and Xtend | Java and FreeMarker |
|---|---|---|
| Modules | `neo_Can`, CanIf, CanSM | CanNm, CanTrcv |
| Templates | `.xpt` | `.ftl` |
| Logic | `.ext` functions | `.java` classes |
| Checks | `.chk` rules | A validator class |
| Started through | An `.oaw` workflow | The Java class |

The five manifests hold 23 actions:

| Module | Forward or prepare | Validate | Generate |
|---|---|---|---|
| `neo_Can` | 2 | 1 | 1 |
| CanIf | 2 | 1 | 2 |
| CanSM | 2 | 1 | 1 |
| CanNm | 2 | 1 | 2 |
| CanTrcv | 2 | 1 | 2 |

**Forwarders fill gaps.** One CanIf action does nothing but hand out numbers: ids for controllers,
transceivers, receive PDUs and transmit PDUs. The driver's forwarder can work out prescaler and
segments from a clock, a bit rate and a sample point. Note 02 does the same calculation by hand.

**Neighbours write into this package's configuration.** Two forwarder actions outside this package
create CanIf values. Both belong to the vehicle communication package: one brings in the network data, the
other sets the length check and its callback. PduR and Com only read CanIf values. The project folder
adds more. (Counted from the inputs and outputs that the action manifests declare.) So a wrong CanIf value often has its origin elsewhere. The CanIf workflow
also loads small extensions from CanTp, CanNm, PduR, CanTrcv and others.

**Validators protect the build.** The rule file of CanIf has about 200 rules, that of the driver about
350 and that of CanSM about 30, counted as `context` lines. One rule says, for example: if CanIf offers a change of the bit
rate, the driver must offer it too.

**The order from the build log.** These are the main steps. Clock times are shown as minutes after the first CAN action.

| Minute | Step |
|---|---|
| 0 to 1 | Prepare actions of CanTrcv, CanNm, CanSM |
| 20 | Network data goes to Can and CanIf |
| 28 | Driver prepares, then CanIf numbers its PDUs |
| 33 to 40 | Validators |
| 36 to 41 | Generators of CanSM, CanTrcv, CanIf, CanNm |
| 42 | Driver code, last |

The generated files show the result of all this work. `NeoCanStack_Report.csv` lists the driver and
interface settings in readable form. Open it first when you need one value.

#### 3. Worked Example

**From 0.2 seconds to 20 ticks.** Follow the short bus-off wait of the **invented** example ECU in
[note 04](04_can_state_manager_and_bus_off.md).

| Stage | Content |
|---|---|
| Network description | L1 time = 0.2 (seconds) |
| Project-wide CAN values | CanSM period = 0.01 (seconds) |
| Template `CanSM_…StaticCode_c.xpt` | (0.2 × 1000) / (0.01 × 1000) |
| `_neoout/CanSM_PBcfg.c` | `20u` |
| CanSM code | Compares the tick counter with 20 |

The configuration speaks in seconds, the code in ticks. So a change of the task period needs no change of
the times. Suppose somebody changes the period from 10 ms to 20 ms. The time in seconds stays 0.2. The
generator now writes 10 ticks, which is right.

**Rounding.** A tick count is a whole number. A time that is not a multiple of the period must be
rounded: 0.205 s with a 10 ms period gives 20.5 ticks. Integer division makes 20 of it, which is 0.2 s. This
holds for every generator that converts times. Two habits help:

- Configure times as multiples of the period.
- Compare the generated tick count with your own calculation after each change of a period.

**How much of the build is CAN?** The 23 action logs report about 20 seconds of run time together. The
first and the last action are more than 42 minutes apart. So the CAN generators themselves are cheap.
Most of the time belongs to the actions of other modules in between.

#### 4. Elsewhere

Many projects use a commercial configuration tool with one generator per module. The user presses a
button and never sees the steps in between. A hand-written project may use one Python script that reads
a network file and prints a C table. That is easy to understand. What it usually lacks is the
middle step: a set of rules that stops a bad configuration before the compiler sees it.

**Related**
- [01 · CAN package tour](01_can_package_tour.md)
- [04 · CAN state manager and bus off](04_can_state_manager_and_bus_off.md)
- [Forwarding values between modules](../../../03_Configuration-Process/01_learning/05_forwarding_values_between_modules.md)
- [Generators and templates](../../../03_Configuration-Process/01_learning/06_generators_and_templates.md)
- [Generated configuration code and reports](../../../03_Configuration-Process/01_learning/08_generated_configuration_code_and_reports.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
