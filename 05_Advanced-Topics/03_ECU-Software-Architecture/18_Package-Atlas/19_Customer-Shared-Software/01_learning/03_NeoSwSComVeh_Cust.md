---
id: atlas-customer-shared-software-n-03-neoswscomveh-cust
title: "NeoSwSComVeh_Cust — the customer part of the vehicle communication"
kind: package
packages: [NeoSwSComVeh_Cust, NeoComVeh, NeoConf, Rte]
sources:
  code:
    - { package: NeoSwSComVeh_Cust, path: "NeoSwSComVeh_Cust" }
    - { package: NeoSwSComVeh_Cust, path: "NeoSwSComVeh_Cust/__NeoSwSComVeh_Cust" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSwSComVeh_Cust — the customer part of the vehicle communication

### Cue Column
- Why does the vehicle communication need a customer part?
- Which kinds of files does the package hold?
- Which package do I open for a normal bus signal?

### Notes Section

#### 1. Essence
In general, the vehicle manufacturer defines the networks of a vehicle and what is sent on them. The ECU supplier integrates the communication
software. So the configuration usually has a customer side. AUTOSAR describes it with a system description and with configuration values. General topic:
[Communication stack](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSwSComVeh_Cust` is the customer-specific part of the vehicle communication. It is mostly **configuration and mapping**, with only a
little code. The general vehicle communication stays in `NeoComVeh`.

##### Position
Cluster *Customer Shared Software*, layer: customer. The package feeds the configuration process and the RTE generator. It does not lie in the
path of a normal signal.

```mermaid
flowchart LR
    P["NeoSwSComVeh_Cust:<br/>values, mapping, variants"] --> CP["Configuration<br/>process"]
    N["NeoConf:<br/>values of the project"] --> CP
    CP --> B["Communication and<br/>memory modules"]
    P --> RG["RTE generator"]
    RG --> R["Rte"]
    V["NeoComVeh:<br/>general vehicle layer"] --> B
    classDef app fill:#cfe8ff,color:#152f43
    classDef lib fill:#fff3b0,color:#3d3510
    classDef os fill:#e0e0e0,color:#222222
    classDef svc fill:#e6d9ff,color:#302448
    classDef drv fill:#ffd6d6,color:#512321
    class P,V lib
    class N,CP,RG os
    class B svc
    class R app
```
*The package adds its values to those of the project. The modules that use them do not know where a value came from.*

##### Folder tree
There is one folder with configuration and mapping, one with variants and a schedule setting, and the frame folder `__NeoSwSComVeh_Cust` with the
common header of the package.

##### Files by role

| Kind of file | Role |
|---|---|
| `*_ecucvalues.arxml` | Configuration values for modules of the basic software |
| Mapping files (ARXML) | Connect a data element of a component with a signal of the network |
| Flat map and flat view (ARXML) | Give an element one unique name in the whole ECU, and show components and their connections without the hierarchy |
| Variant files (ARXML) | Name the variants that a project can select |
| C file | Small functions that protect data against a second access at the same time |
| Memory-map headers | Put the data and code into the right sections |

##### Configuration and generated output
The package *is* configuration. The files are input for the [configuration process](../../../03_Configuration-Process/README.md), in the same way as the
files in `NeoConf`. The results appear in the generated files of the modules, not under the name of this package.

> [!TIP]
> If a value in generated code differs from `NeoConf`, search in the customer packages too. AUTOSAR allows several files with values for the same module.

##### Interfaces in and out
- **In**: the header of the package includes the public header of `NeoComVeh`.
- **Out**: values for communication and memory modules, mappings for the RTE generator, and the protection functions for the component
  that uses them.

Real signals, messages and networks belong to a project and are not named here.

##### Scheduling
A small configuration file sets how often the connected function is started. The package brings no task of its own.

##### AUTOSAR mapping

| AUTOSAR term | Here |
|---|---|
| ECU configuration values | `*_ecucvalues.arxml` |
| System mapping of data to signals | Mapping files |
| Flat map | One ARXML file |
| Predefined variant | Variant files |

The terms are explained in [Methodology and templates](../../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/README.md).

##### Related topics
- The common mechanism: [README of this cluster](../README.md)
- [Communication packages](../../11_Communication-Stack/README.md): `NeoComVeh` and the modules below it
- [Description formats](../../../04_Description-Formats/README.md): the ARXML files

#### 4. Elsewhere
No product is named here, because no public source was checked for this page.

### Summary Section
<!-- Written by me, from memory, after practising. -->
