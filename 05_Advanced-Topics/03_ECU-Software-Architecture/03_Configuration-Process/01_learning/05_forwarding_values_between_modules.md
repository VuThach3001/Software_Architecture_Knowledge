---
id: ecu-configuration-process-n-05-forwarding-values-between-modules
title: Forwarding values between modules
kind: flow
packages: [Mem, ComServices, IoExtDev, IoSrv, EbOs, forwarded_values]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.3, 2.7.4" }
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.3.7, 2.4.2.1" }
  code:
    - { package: forwarded_values, path: "_fwd/ecuc_configuration_values_fwd.arxml" }
    - { package: Mem, path: "Mem/NvM/nvm/forward/NvMForwardServiceNeeds.java" }
    - { package: ComServices, path: "ComServices/ComM/ComM.bamf", symbols: [ComMForwarder] }
    - { package: EbOs, path: "EbOs/rba_OsArSchedExtn" }
status: draft
---

# Cornell Notes

## Topic: Forwarding values between modules

### Cue Column
- What does "forwarding" mean in the reference package, and which AUTOSAR ideas is it closest to?
- Where do forwarded values end up, and why are they not written into `Conf`?
- How does NvM get blocks that nobody typed into NvM's configuration?
- What does ComM write into other modules, and what does an external I/O device driver write?
- What does the mark `FWD-STATE=DELETED` in the forwarded file mean?
- If a forwarded value is wrong, which file do you change?

### Notes Section

#### 1. Essence
In a real ECU many values of one module follow from another: a software component that
needs non-volatile storage implies an NvM block; a communication channel implies NM and
PDU routing entries; a timing requirement implies an OS task period. AUTOSAR covers part of
this: the base ECU configuration is created by implementing the **service needs** of
software components and BSW modules (TR_Methodology 2.7.3, TR_METH_01088), configuration
activities read what other activities wrote (2.7.4, e.g. DEM influencing NvM), and
**derived parameters** can carry a calculation formula over other values (TPS_ECUConfiguration
2.3.7). How a tool performs these derivations is left to the implementer. The reference
package's answer is **forwarding**: an action of one module writes values into the
configuration of the same or another module before anybody generates code. The data model
side — that several sources may add to one module's configuration — is the splitable merge
of TPS_ECUConfiguration 2.4.2.1, see [note 02](02_project_values_per_module.md).

#### 2. In the Reference Package

```mermaid
sequenceDiagram
    participant SWC as SWC descriptions
    participant CM as ComMForwarder
    participant NF as NvM_ForwardServiceNeeds
    participant M as Configuration model
    participant F as _fwd file
    participant G as NvM_GenerateCode
    CM->>M: NvM block length and RAM address for ComM's block
    SWC->>NF: NV block needs of components and services
    NF->>M: create one NvM block descriptor per need
    M->>F: forwarded values saved as one ARXML file
    G->>M: read merged NvM configuration
    Note over G: writes NvM_Cfg.c/.h with 79 blocks
```
*Forwarders change the shared configuration model; the forwarded part is saved separately in `_fwd`, and generators read the merged model.*

##### Where forwarded values go
`_fwd/ecuc_configuration_values_fwd.arxml` (68 MB) holds **only** what forwarders produced:
126 module configurations with 16,083 containers, but none of the hand-written ones — NvM's
common container from `Conf` is not in it, its forwarded blocks are. A second file (12 MB),
written from the converted process schedule, contains a single module configuration of the
OS scheduling extension `EbOs/rba_OsArSchedExtn`. Keeping forwarded values in their own file
keeps `Conf` clean: what a person wrote and what a tool derived never mix on disk, and phase 2
of the build reads both ([Two phase build](../../02_Workspace-and-Build-Pipeline/01_learning/03_two_phase_build.md)).

Containers in the forwarded file can carry an administrative mark `FWD-STATE=DELETED` (61
times): a forwarder can also **remove** a container that some values file contributed — five
NvM blocks of a sensor-diagnosis package are marked this way (to verify which forwarder
deletes them and why).

##### Four kinds of forwarding

| Forwarder | Reads | Writes into |
|---|---|---|
| `NvM_ForwardServiceNeeds` (NvM itself) | NV block needs in software-component descriptions | NvM: one block descriptor per need |
| `ComMForwarder` (ComM) | ComM's general settings, NM partial-networking references, PDU routing paths | NvM (block length, RAM address), Com (notification, callback header), the description generator (module entries, data types) |
| `rba_IoExt<Device>_ForwardDevInfo` (external I/O devices) | the device driver's own configuration | I/O signal services: register as a diagnostic device, as an external DIO, PWM or timer device, as a power-monitoring device |
| `rba_OsArSchedExtn_OsTaskPeriod_Forward`, `…_Trigger_Forward` | converted process schedule | OS and scheduling values |

*From the manifests' created/input data and the logged messages of one run.*

`NvM_ForwardServiceNeeds` (`Mem/NvM/nvm/forward/NvMForwardServiceNeeds.java`) shows the
pattern in detail. It runs only if a vendor switch in NvM's common container enables it. It
then walks all NV block descriptors of NV-block components and all service dependencies whose
needs are NV block needs, creates an NvM block descriptor for each, named like the NV block
descriptor or the service dependency it came from, and sets its parameters from the needs (management type, CRC, write protection,
auto-validation, …). A second need with the same block name is reported as an error instead
of silently overwriting the first. The same module's `NvM_ForwardWriteMon` adds blocks for an
optional write monitor.

In the Perl core log the variants are visible by name: `ForwardDevInfo` (8 modules),
`ForwardPresetData` (5), `ForwardToMcal` and `PreForward` (1 each), next to 59 plain Forward
steps — each a different kind of hand-over between core modules.

> [!WARNING]
> Never edit `_fwd`. It is regenerated on every run of the configuration process. To change a
> forwarded value, change its **source** — the component description, the forwarding module's
> own values, or the switch that enables the forwarder — and run the configuration process again.

#### 3. Worked Example
**Who gave NvM its blocks?** Grouping the NvM block descriptors in the forwarded file by name:

| Contributor (by block name prefix) | Blocks |
|---|---:|
| Trap logging (`rba_TrapLog_…`): registers, context, call stack, one per core and one common | 24 |
| Multi-stack trace (`rba_MSTrace_…`) | 6 |
| System-control states and observation counters (`rba_SyC_…`) | 6 |
| Crypto key storage, reset history, OS measurement, main relay, others | ~14 |
| Marked as deleted | 5 |

*Own grouping of the 55 NvM block descriptors in `_fwd`; numbers by name prefix, approximate.*

So the trap logger alone accounts for a block per core and kind of record: if the number of
cores changed, the forwarded set would change without anyone editing NvM (to verify whether
these come from the trap logger's own forwarder or from its component's service needs). That is the
strength of forwarding — and the reason the final NvM configuration (79 blocks, see
[note 02](02_project_values_per_module.md)) can only be read from generated output.

#### 4. Elsewhere
| | Reference package | AUTOSAR wording | Open toolchain |
|---|---|---|---|
| Derivation | forwarder actions writing into the model | service needs, derived parameters | a script that writes a generated config fragment |
| Storage | `_fwd/*.arxml`, separate from `Conf` | (tool-specific) | `build/generated/*.yaml` |
| Ordering | manifest data relations ([note 04](04_action_phases_register_to_generate.md)) | not prescribed | build-graph edges |
| Visibility | merged output, reports | — | a "resolved config" dump |

**Related**
- [Project values per module](02_project_values_per_module.md) · [Action phases register to generate](04_action_phases_register_to_generate.md) · [Typed accessors](07_typed_accessors.md)
- General: [Parameter definition and values](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/01_learning/01_parameter_definition_and_values.md)
- [Workspace folders](../../02_Workspace-and-Build-Pipeline/01_learning/02_workspace_folders.md) — `_fwd` among the outputs

### Summary Section
<!-- Written by me, from memory, after practising. -->
