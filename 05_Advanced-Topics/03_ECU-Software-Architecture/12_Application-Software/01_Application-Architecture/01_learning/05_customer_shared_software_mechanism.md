---
id: ecu-asw-application-architecture-n-05-customer-shared-software-mechanism
title: Customer shared software mechanism
kind: concept
packages: [NeoSwSCust, NeoSwSACust, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "3.1.1, 5.1.2.1" }
    - { release: R19-11, document: TR_Methodology, section: "3.4.2.12" }
  code:
    - { package: NeoSwSCust, path: "NeoSwSCust" }
    - { package: NeoSwSACust, path: "NeoSwSACust" }
    - { package: NeoConf, path: "NeoConf/NeoOSPCust" }
status: reviewed
---

# Cornell Notes

## Topic: Customer shared software mechanism

### Cue Column
- What does "shared software" mean, and why do two companies build one binary?
- Which files must come together with an object library?
- What does an adapter do, and why is there one for each direction?
- How can a build decide for each signal who produces it?
- In which order do own functions, adapters and library functions run?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  subgraph OWN["Own software"]
    A["Own function<br/>writes own name"]
    B["Own function<br/>reads own name"]
  end
  IN["In adapter<br/>own to library name"]
  OUT["Out adapter<br/>library to own name"]
  subgraph LIB["Library of the partner"]
    L["Functions as<br/>object code"]
  end
  A --> IN --> L --> OUT --> B
  classDef app fill:#cfe8ff,color:#152f43
  classDef lib fill:#fff3b0,color:#3d3510
  classDef os fill:#e0e0e0,color:#222222
  class A,B app
  class L lib
  class IN,OUT os
```
*Neither side knows the names of the other side. The adapters in the middle translate.*

**Shared software** means that a customer develops some functions for the control unit, and the
supplier integrates them into the complete software. Both parts end up in one binary. The customer keeps
its own knowledge, and the supplier stays responsible for the integration.

A partner can deliver the functions in two forms:

| Form | Advantage | Price |
|---|---|---|
| Source code | Compiler options, memory sections and variants can still be chosen | The partner shows how the function works |
| Object code | The content stays private | Processor, compiler, options and data types must be agreed before |

Object code is only useful with an **interface agreement**. It says which values are exchanged, with which data type, unit
and scaling, and how often each function must run.

This note describes the mechanism only. In these notes the customer is called `Cust`. Which functions are
exchanged is project information and is not part of this note.

#### 2. In the Reference Package

##### What a delivery needs
An archive with object code is not enough. Every stage of the build needs something:

| Part of the delivery | Used by |
|---|---|
| Object archive (`.a`) | Linker |
| If wanted, a second archive for a computer simulation | Simulation build |
| Interface description: services, variables, wanted raster | Data stage and schedule |
| Agreed system constants for the exchange | Adapters and conditions |
| Calibration description (A2L) | Merge of the A2L files, addresses are inserted after the link |

The interface description is brought into the same kind of file that own components use. After this
step the data stage can treat a library variable like any other variable. The
file kinds are explained in
[Parameter and variable description](../../../04_Description-Formats/01_learning/02_parameter_variable_description.md).

A partner function can also come as source code with an AUTOSAR description. Then it follows the normal path of a
component.

##### One decision per signal
The exchange can be decided at build time, and **for each signal** instead of for a whole package. A system constant answers one
question: who produces this signal?

| Answer | Effect |
|---|---|
| The library | An *Out* adapter copies the value to the own name |
| The own software | An *In* adapter gives the value to the library, if the library needs it |
| Nobody exchanges it | No adapter code is built |

A project chooses the values. The preprocessor reads the constants. If the code checks that each constant exists, a missing one
stops the build with an error, and nobody has to discover later that a signal was never connected. General rules
for such constants are in [note 06](06_system_variability_switches.md).

##### The adapters
The package `NeoSwSACust` contains adapters. An adapter is a small process, either for *In* or for *Out*. For each signal it does up
to three things:

1. Read the value under the name of one side.
2. Convert the unit or the scaling.
3. Write the value under the name of the other side.

No control function belongs into an adapter. When a signal is wrong, you can then look at the value before and after the
adapter and know which side has to search.

##### Replacing an own function
The library may bring a function that also exists in the own software. Then two components would write the same variable. The mechanism avoids this:

1. A system constant says that the library produces the signal.
2. The own producer is left out of the build or bypassed. System constants control this too.
3. The *Out* adapter writes the own variable name.
4. All readers stay as they are. They do not notice that the producer has changed.

This works because readers depend on a name and not on a component, see rule 4 in [note 01](01_domain_structure.md).

##### The order inside a task

```mermaid
sequenceDiagram
  participant O as Own functions
  participant I as In adapters
  participant L as Library functions
  participant U as Out adapters
  O->>I: own values are ready
  I->>L: values under library names
  L->>U: results under library names
  U->>O: results under own names
```
*The useful order inside one task. A later own function already sees the new result.*

The schedule fixes this order, and it is part of the interface agreement. If an *In* adapter ran after the library, the library would work with values from the last cycle.

##### Differences to the AUTOSAR way
AUTOSAR also supports a component as object code. The partner compiles it against an application header, which is generated in the **contract
phase** from the component description (SWS_RTE 3.1.1). Later the object code is linked with the RTE of the project. A *compatibility mode* fixes the
data structures, so that generators of different vendors fit together (5.1.2.1). The methodology names this delivery as an own work product
(TR_Methodology 3.4.2.12).

| | AUTOSAR object-code component | Reference package |
|---|---|---|
| Agreement | Component description with ports | Interface description with global variables |
| Header for the partner | Application header from the contract phase | None from the RTE. The library uses the agreed global names |
| Connection | Connectors, generated by the RTE | Adapters and system constants |
| Unit conversion | Can be part of a data mapping | In the adapter |
| Call | RTE event of a runnable | Entry in the schedule |

#### 3. Worked Example
All names and numbers are invented. The library calculates a fan demand and needs the coolant temperature.

| Signal | Own name | Library name | Constant and value |
|---|---|---|---|
| Coolant temperature | `TempCool`, 0.1 °C per bit | `lib_tcool`, 1 °C per bit, offset −40 °C | `TCOOL_SRC_SY = SRC_OWN` |
| Fan demand | `FanDem`, 0.01 % per bit | `lib_fan`, 0.5 % per bit | `FAN_SRC_SY = SRC_LIB` |

```c
#if (TCOOL_SRC_SY == SRC_OWN)   /* library reads it: In adapter */
void Demo_Proc_In_100ms(void)
{   /* tenth degrees to full degrees, offset -40 */
    lib_tcool = (uint8)((TempCool + 400) / 10);
}
#endif
#if (FAN_SRC_SY == SRC_LIB)     /* library makes it: Out adapter */
void Demo_Proc_Out_100ms(void)
{   /* 0.5 percent steps to 0.01 percent steps */
    FanDem = (sint16)(lib_fan * 50);
}
#endif
```

Follow one cycle at 87.0 °C:

1. The own value is `TempCool` = 870.
2. The *In* adapter calculates (870 + 400) / 10 = **127**. Check: 127 − 40 = 87 °C.
3. The library decides for 40 % and writes `lib_fan` = 80.
4. The *Out* adapter calculates 80 × 50 = **4,000**, which is 40.00 % under the own name.

If the adapter forgot the offset, the library would receive 870 / 10 = 87, which it reads as 47 °C. The fan would start much too late. Such an
error compiles without a warning. A test that compares both sides of the adapter finds it.

#### 4. Elsewhere

| | Shared library with adapters | Functional mock-up unit (FMU) | Plug-in in a PC program |
|---|---|---|---|
| Content stays private | Yes, object code | Yes, binary with a description file | Yes, dynamic library |
| Interface description | Exchange format, checked at build time | XML file in the package | Header or interface definition |
| Joined | At link time | When the simulation loads it | At run time |
| Typical use | Series control unit | Simulation between companies | Extensible desktop software |

A mock-up unit is easier to exchange, but it is made for simulation. In a series control unit the link step has the advantage that a missing
symbol is found before the software reaches a vehicle.

**Related**
- General: [Component types](../../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/01_learning/02_component_types.md) · [RTE](../../../../../02_Software/19_AUTOSAR/04_RTE/README.md)
- Specific: [Assemble, compile, archive](../../../06_Compiler-and-Linker/01_learning/05_assemble_compile_archive.md) · [Three-step link](../../../06_Compiler-and-Linker/01_learning/09_three_step_link.md) · [Address and value exchange files](../../../04_Description-Formats/01_learning/08_address_and_value_exchange_files.md)
- This topic: [System variability switches](06_system_variability_switches.md) · [Domain structure](01_domain_structure.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
