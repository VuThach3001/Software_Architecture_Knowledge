---
id: atlas-customer-shared-software-n-07-neoswscust
title: "NeoSwSCust — the delivered library and its descriptions"
kind: package
packages: [NeoSwSCust, NeoSwSACust, NeoConf, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "3.1.1" }
    - { release: R19-11, document: TR_Methodology, section: "3.4.2.12" }
  code:
    - { package: NeoSwSCust, path: "NeoSwSCust" }
    - { package: NeoSwSCust, path: "NeoSwSCust/NeoSwSCust_Common" }
    - { package: NeoConf, path: "NeoConf/NeoOSPCust" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSwSCust — the delivered library and its descriptions

### Cue Column
- What must come with an object archive so that a build can use it?
- Which stage of the build reads which file?
- Where are the switches that choose the producer of a signal?
- What do I check when a new delivery arrives?

### Notes Section

#### 1. Essence
An archive with object code contains no information about units, rasters or variants. The build needs this information as files beside the archive. AUTOSAR also knows the delivery of a component as object code: the partner compiles it
against a header from the contract phase (SWS_RTE 3.1.1, TR_Methodology 3.4.2.12). General topic: [Software components and VFB](../../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSwSCust` holds the delivery of the customer: a **prebuilt library** and what the build must know about it. A few small files connect the library with common services. Which functions are inside is project
information.

##### Position
Cluster *Customer Shared Software*, layer: customer. The package has nearly no source code. It feeds four stages of the build.

```mermaid
flowchart LR
    subgraph P["NeoSwSCust"]
        A["Object archive"]
        V["Variables and<br/>system constants"]
        F["Fault events"]
        M["A2L part and<br/>address lists"]
    end
    F --> C["Configuration<br/>process"]
    V --> D["Data stage"]
    A --> L["Linker"]
    M --> B["Post-build:<br/>A2L merge"]
    D -->|"#if values"| AD["Adapters in<br/>NeoSwSACust"]
    AD --> L
    L --> B
    classDef app fill:#cfe8ff,color:#152f43
    classDef lib fill:#fff3b0,color:#3d3510
    classDef os fill:#e0e0e0,color:#222222
    classDef svc fill:#e6d9ff,color:#302448
    classDef drv fill:#ffd6d6,color:#512321
    class A,V,F,M lib
    class C,D,L,B,AD os
```
*Each part of the delivery is read by another stage. If one part is from an older delivery, the mistake may show late or not at all.*

##### Folder tree

| Group of module folders | Role |
|---|---|
| `NeoSwSCust_Common` | The main archive with its A2L file, address lists, system constants and a document with the versions inside |
| Interface data | Description of the processes and variables of the library, with a schedule |
| Connection to common services | Configuration values, and a linker header with names |
| Additions | More system constants, and small parts beside the main library |

##### Files by role

| File | Read by | Question |
|---|---|---|
| `*.a` | Linker | Where is the code? |
| `*_neoparvar.xml` | Data stage | Which variables exist, and who produces them? |
| `*_confdata.xml`, `*_ecucvalues.arxml` | Configuration process | What does the library need from common services? |
| Linker header `*.h` | Linker | Which names mean the same thing? |
| A2L file and address lists | [Post-build](../../../07_Post-Build/README.md) | How does a tool find and show the variables? |

##### Configuration and generated output
**The replacement switches are here.** The system constants in `NeoSwSCust_Common` have one entry for each exchange value. The entry says whether the
library produces it, whether it reads it, or whether it is not exchanged. The adapters test these constants with `#if`.

The supplier has a part too: `NeoConf/NeoOSPCust` holds templates and definitions for the memory classes and the code style that the library variables use.

##### Interfaces in and out
- **Values**: through [NeoSwSACust](01_NeoSwSACust.md) in both directions.
- **Fault events**: the library uses its own names. The linker header sets each name to the value of the event in the ECU.
- **Undefined symbols of the archive**: everything the library calls but does not contain. The project must supply it, otherwise the link stops.

In general, a new delivery is taken over in this order:

1. Replace all files of the delivery together, never only the archive.
2. Run the data stage. Look for unknown names and changed types.
3. Compile the adapters. A missing constant usually stops here.
4. Link. An unresolved symbol shows a missing service.
5. Check one value in the A2L file with a measurement tool.

##### Scheduling
The library has processes but no tasks. Its interface data names the raster that each process needs. The integrator enters the processes in the schedule in `NeoConf/NeoOsShell`,
between the *In* and the *Out* adapters.

##### AUTOSAR mapping
The main library is not an AUTOSAR component: it has global names and an XML description in a format of its own. A delivery with an ARXML component description is closer to the standard. Both ways can exist in
one ECU.

##### Related topics
- The common mechanism: [README of this cluster](../README.md)
- [Multicore and variants](../../../14_Multicore-and-Variants/README.md): a replacement switch at four moments of the build
- [Compiler and linker](../../../06_Compiler-and-Linker/README.md): how the archive gets into the link
- [NeoSwSCust_SIL](08_NeoSwSCust_SIL.md): the same delivery for the PC

#### 4. Elsewhere
No product is named here, because no public source was checked for this page.

### Summary Section
<!-- Written by me, from memory, after practising. -->
