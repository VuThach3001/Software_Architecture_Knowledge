---
id: atlas-system-services-n-10-neosysa
title: "NeoSysA — adapters from system control to older names"
kind: package
packages: [NeoSysA, NeoSysB]
sources:
  spec:
    - { release: R19-11, document: SWS_ECUStateManager, section: "7.1" }
  code:
    - { package: NeoSysA, path: "NeoSysA" }
    - { package: NeoSysA, path: "NeoSysA/__NeoSysA" }
    - { package: NeoSysB, path: "NeoSysB/neo_T15" }
    - { package: NeoSysB, path: "NeoSysB/neo_MRly" }
    - { package: NeoSysB, path: "NeoSysB/neo_SyC_States" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSysA — adapters from system control to older names

### Cue Column
- Which package decides, and which one only translates?
- Why do many application packages still use the older names?
- Which adapter works in both directions?
- Which folder is not an adapter?

### Notes Section

#### 1. Essence
When a platform gets a new system control, the application does not change on the same day. An **adapter** offers the old names
and takes the values from the new module. Then both generations work in one ECU, and each user moves later or never. The state of
the ECU, for example its phases in AUTOSAR (SWS EcuM 7.1), is information that very many functions need. General topic:
[Mode Management](../../../../../02_Software/19_AUTOSAR/07_Mode-Management/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSysA` connects the system control in `NeoSysB` with functions that use older message and function names. "Older" means here:
names that existed before the present system control.

##### Position
Cluster *System Services*, directly above `NeoSysB`.

```mermaid
flowchart LR
  T["neo_T15<br/>in NeoSysB"] --> TA["Adapter for<br/>terminal 15"]
  M["neo_MRly<br/>in NeoSysB"] --> MA["Adapter for<br/>the main relay"]
  S["neo_SyC_States<br/>in NeoSysB"] <-->|"state, request"| SA["Adapter for<br/>system control"]
  S --> AR["Recorder for the time<br/>after ignition off"]
  SA --> AR
  TA --> APP["Application packages<br/>older names"]
  MA --> APP
  SA <--> APP
  AR --> NV["Memory stack"]
  classDef srv fill:#e6d9ff,color:#302448
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef app fill:#cfe8ff,color:#152f43
  class T,S,M,TA,SA,MA,AR cdd
  class APP app
  class NV srv
```
*Left: `NeoSysB` decides. Middle: `NeoSysA` translates. Only the adapter for system control works in both directions: it
also passes requests back.*

##### Folder tree
| Module folder | Role |
|---|---|
| Adapter for terminal 15 | State of terminal 15, the ignition signal, under its older name |
| Adapter for system control | State of the ECU under its older names, and older functions that lengthen or shorten the time after ignition off |
| Adapter for the main relay | State of the main relay under its older name |
| Recorder for the time after ignition off | Not an adapter: collects information about this time and stores it |
| Three header folders | Collector headers with the older names, one for each adapter |
| `__NeoSysA` | Package level: description |

The names of the three adapter folders share one ending, which contains a short form of "legacy". So you recognise an adapter in
the folder list. This page describes the folders in words.

##### Files by role
- **C code**: one small file per module folder, with an initialisation and a cyclic function.
- **Headers**: public (`_pub.h`), interface (`_inf.h`) and inline functions (`_inl.h`).
- **Descriptions**: `*_neoparvar.xml` define the older messages, so tools and the build know them.
- **ECUC fragment**: the adapter for system control has one. It registers the whole package as **one user** of `neo_SyC_States`.

##### Configuration and generated output
The package has no folder in `NeoConf` and no generator. The decision and its values are in `NeoSysB`. A few optional parts depend
on settings of the whole build. The build derives headers for the messages from the variable descriptions, as for each component.

> [!NOTE]
> If the state of terminal 15 is wrong, do not search the cause here. Look at `NeoConf/NeoSysB/neo_T15` and at the module
> `neo_T15`. The adapter takes the state from there.

> [!TIP]
> The report of `neo_SyC_States` shows `NeoSysA` as a reason to stay awake? Then a function with an older name made the request.
> The report cannot tell which one, because all of them share this user.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| In | `neo_T15`, `neo_SyC_States`, `neo_MRly` | Present states |
| Out | Application packages | The same states as older messages |
| In | Application packages | Older functions that ask for more or less time after ignition off |
| Out | `neo_SyC_States` | The same request in the new form |
| Out | Memory stack | Stored information about the time after ignition off, through the older EEPROM interface |

A new component should use the interface of `NeoSysB` directly. Otherwise the adapter gets one more user and can never be removed.

##### Scheduling
The cyclic functions run in a cyclic task, later than those of `NeoSysB` in the same task. So the older messages follow
in the same cycle. The main state of the ECU is an exception: `neo_OsShell` calls a hook of the adapter at each change of the
state, and the hook sets the older message. The initialisation is in the init tasks.

##### AUTOSAR mapping
AUTOSAR has no module for this. In a project with components, the RTE offers the mode of the ECU through a port, and an adapter
would be a small component between two port interfaces.

##### Related topics
- [Startup and Shutdown](../../../08_Startup-and-Shutdown/README.md): the states behind these messages
- [RTE and Legacy Processes](../../../10_RTE-and-Legacy-Processes/README.md): why old and new interfaces exist together
- [NeoSysB](11_NeoSysB.md): the package that decides

#### 4. Elsewhere
The same idea is known as the adapter pattern in software design: it keeps an old interface alive while the
implementation behind it changes.

### Summary Section
<!-- Written by me, from memory, after practising. -->
