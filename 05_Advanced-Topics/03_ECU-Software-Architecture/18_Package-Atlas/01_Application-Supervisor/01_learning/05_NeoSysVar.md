---
id: atlas-application-supervisor-n-05-neosysvar
title: "NeoSysVar — software switches at run time"
kind: package
packages: [NeoSysVar, NeoConf, Mem, NeoGConf]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.7.2.7" }
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "7.6.4" }
  code:
    - { package: NeoSysVar, path: "NeoSysVar/NeoSSwtS" }
    - { package: NeoSysVar, path: "NeoSysVar/NeoSSwtS_CbF" }
    - { package: NeoConf, path: "NeoConf/NeoSysVar/NeoSSwtS/neosswts_confdata.xml" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSysVar — software switches at run time

### Cue Column
- What is the difference between this package and `NeoGConf`?
- Who defines a switch, and who gives it a place in memory?
- How does a switch value select a variant?
- Which file do you open to see where each switch is stored?
- Where does the value come from when the memory block is not usable?

### Notes Section

#### 1. Essence
One software often serves several products. A difference can be fixed when the code is built, or it can stay open until the
program runs. AUTOSAR groups these moments into *PreBuild* and *PostBuild* binding times (TPS_GenericStructureTemplate 7.6.4).
If the decision is late, the binary must contain all variants and choose with normal C statements (SWS_RTE 4.7.2.7).
General topic: [ECU configuration](../../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSysVar` manages **software switches**. A software switch is a small number that a function asks for at run time. The
package stores the switches, reads and writes them, and hides where the value comes from.

It does **not** contain the switches that remove code. Those are system constants. The global ones live in `NeoGConf`, and some
components add constants of their own:

| | System constant | Software switch |
|---|---|---|
| Package | `NeoGConf` for the global ones | `NeoSysVar` |
| Decided | Before or during the build | In the data set or in the memory of one ECU |
| Variant that is not wanted | Is not in the binary | Is in the binary, but is not taken |
| Change | New build | New data |

##### Position
Cluster *Application Supervisor*, layer: application. It is a service for all domains, and it uses the memory stack below.

```mermaid
flowchart LR
    DEF["Definition of a switch,<br/>in the user's component"] --> GEN["NeoSSwtS:<br/>generator"]
    ORD["Order of the switches,<br/>in NeoConf"] --> GEN
    GEN --> TAB["Ids and table"]
    TAB --> RD["Read function"]
    DS["Calibration<br/>data set"] --> RD
    NV["Memory block"] --> RD
    RD --> FN["Application function:<br/>if switch = …"]
    FN --> VA["Variant A"]
    FN --> VB["Variant B"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef os fill:#e0e0e0,color:#222222
    classDef svc fill:#e6d9ff,color:#302448
    class RD,FN,VA,VB app
    class DEF,ORD,GEN,TAB os
    class DS,NV svc
```
*Left: the build gives each switch an id and a place. Right: the running function asks for the value and takes one of two
paths.*

##### Folder tree

| Module folder | Role |
|---|---|
| `NeoSSwtS` | The switches: read function, write function, generator with its templates and rules |
| `NeoSSwtS_CbF` | A callback of the memory block: it can copy values of the data set into the block |
| `__NeoSysVar` | Description of the package |

##### Files by role
- **Static C**: `neosswts_getswt.c` reads a switch, `neosswts_setswt.c` writes one, `neosswts_cbf.c` is the callback.
- **Generator**: the Perl scripts `neosswts_process.pm` and `neosswts_generator.pm`, started by a build-action manifest
  (`*.neobam`).
- **Templates** for the C file, the header and the XML description, and a rule file that defines which entries are legal.
- **Descriptions**: `*_neoparvar.xml`.

##### Configuration and generated output
Two parties configure:

1. The **component that needs a switch** defines it: id, description, size in bits, calibration label and its value.
2. The **project** lists the switches in `NeoConf/NeoSysVar/NeoSSwtS/neosswts_confdata.xml`. The order of this list decides the
   place of each switch in the memory block. The file also holds the properties of the block.

| Output in `_neoout` | Content |
|---|---|
| `neosswts_auto_conf.h` and `.c` | One id for each switch, table with byte, bit and size |
| `neosswts_auto_neoparvar.xml` and label files | Calibration data for the data set, with texts in several languages |
| `neosswts_report.txt` | The place of every switch in readable form |

The generator also passes the definition of the memory block to the memory stack. Start with the report when you want to know
where a switch is stored.

##### Interfaces in and out
- **In**: an id from the caller, the data set, the memory block through an adapter in `Mem`.
- **Out**: the value and an error status.

One calibration parameter selects the source for all switches: data set or memory block. If the memory block is selected but is
not valid, the reader gets the value of the data set. The same holds for a switch that has no place in the block.

The caller selects the variant with an ordinary `if` or `switch`. It should also handle values that have no meaning, because a
field of two bits can hold four values even when only three are defined.

##### Scheduling
The package has no periodic task. The read and write functions run in the task of the caller. The callback runs when the
memory stack asks for it.

##### AUTOSAR mapping

| Part | AUTOSAR view |
|---|---|
| Software switch | Similar in time to post-build variability, but made with own data and not with a variant in the configuration |
| Memory block | A block of the memory stack |
| Read function | A plain C function, no port |

##### Related topics
- [Multicore and variants](../../../14_Multicore-and-Variants/README.md): packing, gaps and an example
- [Application architecture](../../../12_Application-Software/01_Application-Architecture/README.md): how to choose the kind of switch
- [Memory stack](../../../11_Basic-Software/02_Memory-Stack/README.md): blocks and callbacks
- [Tool and software configuration](../../18_Software-and-Tool-Configuration/README.md): `NeoGConf`

#### 4. Elsewhere
The U-Boot boot loader has a similar pair: Kconfig options decide at build time, and environment variables in non-volatile
memory decide at run time. If the stored environment is erased by accident, U-Boot provides a default environment.

### Summary Section
<!-- Written by me, from memory, after practising. -->
