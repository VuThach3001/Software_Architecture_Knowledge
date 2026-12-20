---
id: ecu-configuration-process-n-05-forwarding-values-between-modules
title: Forwarding values between modules
kind: flow
packages: [Mem, NeoComServices, NeoIoExtDev, NeoIoSrv, NeoOs, forwarded_values]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.3, 2.7.4" }
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.3.7, 2.4.2.1" }
  code:
    - { package: forwarded_values, path: "_neofwd/ecuc_configuration_values_fwd.arxml" }
    - { package: Mem, path: "Mem/NvM/nvm/forward/NvMForwardServiceNeeds.java" }
    - { package: NeoComServices, path: "NeoComServices/ComM/ComM.neobam", symbols: [ComMForwarder] }
    - { package: NeoOs, path: "NeoOs/neo_OsArSchedExtn" }
status: reviewed
---

# Cornell Notes

## Topic: Forwarding values between modules

### Cue Column
- What does "forwarding" mean in the reference package, and which AUTOSAR ideas is it closest to?
- Where do forwarded values end up, and why are they not written into `NeoConf`?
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
activities read what other activities wrote (2.7.4, e.g. Com reading what configuring the RTE produced), and
**derived parameters** can carry a calculation formula over other values (TPS_ECUConfiguration
2.3.7). How a tool performs these derivations is left to the implementer. The reference
package's answer is **forwarding**: an action of one module writes values into the
configuration of the same or another module before anybody generates code. The data model
side — that several sources may add to one module's configuration — is the splitable merge
of TPS_ECUConfiguration 2.4.2.1, see [note 02](02_project_values_per_module.md).

#### 2. In the Reference Package

```mermaid
sequenceDiagram
    participant O as Other modules' actions
    participant NF as NvM_ForwardServiceNeeds
    participant M as Configuration model
    participant G as NvM_GenerateCode
    participant F as _neofwd file
    O->>M: add 55 NvM block descriptors (24 from the trap logger)
    NF->>M: one block per SWC NV block need (switch off here: none)
    G->>M: read merged NvM configuration
    Note over G: writes NvM_Cfg.c/.h with 79 blocks
    M->>F: at the end of the run: every forwarded value saved as one ARXML file
```
*Forwarders change the shared configuration model; generators read the merged model; the forwarded part is saved separately in `_neofwd` when the run ends.*

##### Where forwarded values go
`_neofwd/ecuc_configuration_values_fwd.arxml` (68 MB) holds **only** what forwarders produced:
132 module configurations (110 modules; a few, such as Crypto, appear more than once) with
28,496 containers, but none of the hand-written ones — NvM's common container from `NeoConf` is
not in it, its forwarded blocks are. Forwarded containers carry a `FWD_INFO` mark that names the
action which wrote them. The file is written at the end of the run (14:05, after
`BctEnd`); the software build does not read it — its file inventory `_neolog/neobuild/fileinfo.csv` has
no `_neofwd` row, and the framework's start action explicitly leaves this file out of its inputs
(`.buildframework/default/persistence/buildframework.cfg`). It is a record: the forwarded values
reach phase 2 through what the generators and exporters wrote into `_neoout`. The second file in
`_neofwd` (12 MB) is not a phase-1 result at all: the process-schedule converter writes it at
13:13, before phase 1 starts, as one module configuration of the OS scheduling extension
`NeoOs/neo_OsArSchedExtn`. Keeping forwarded values in their own file keeps `NeoConf` clean: what a
person wrote and what a tool derived never mix on disk
([Two phase build](../../02_Workspace-and-Build-Pipeline/01_learning/03_two_phase_build.md)).

Containers in the forwarded file can carry an administrative mark `FWD-STATE=DELETED` (61
times): a forwarder can also **remove** a container that some values file contributed. Five
of the eight sensor-gradient NvM blocks from `NeoConf/NeoDELib/NeoDELib_StdSens/daswcomps_stdsnsr_ecucvalues.arxml`
are marked this way by the device-encapsulation component action
(`neodaswcpt_multiinstnsrv_action`, `NeoDELib/__NeoDASwCpt/neodaswcpt.neobam`) and are missing from the
generated NvM configuration (to verify why these five).

##### Four kinds of forwarding

| Forwarder | Reads | Writes into |
|---|---|---|
| `NvM_ForwardServiceNeeds` (NvM itself) | NV block needs in software-component descriptions | NvM: one block descriptor per need |
| `ComMForwarder` (ComM) | ComM's general settings, NM partial-networking references, PDU routing paths | declared: NvM (block length, RAM address), Com (notification, callback header), the description generator (module entries, data types); in this run 124 description-generator entries and Com's callback header, nothing into NvM |
| `neo_IoExt<Device>_ForwardDevInfo` (external I/O devices) | the device driver's own configuration | I/O signal services: register as a diagnostic device, as an external DIO, PWM or timer device, as a power-monitoring device |
| `neo_OsArSchedExtn_OsTaskPeriod_Forward`, `…_Trigger_Forward` | converted process schedule | OS and scheduling values |

*From the manifests' created/input data, the `FWD_INFO` marks in `_neofwd` and the logged messages of one run.*

`NvM_ForwardServiceNeeds` (`Mem/NvM/nvm/forward/NvMForwardServiceNeeds.java`) shows the
pattern in detail. It runs only if a vendor switch in NvM's common container enables it. It
then walks all NV block descriptors of NV-block components and all service dependencies whose
needs are NV block needs, creates an NvM block descriptor for each, named like the NV block
descriptor or the service dependency it came from, and sets its parameters from the needs (management type, CRC, write protection,
auto-validation, …). A second need with the same block name is reported as an error instead
of silently overwriting the first. In this project the switch is not set (the parameter is in
no values file, and the code defaults to off), so the action runs for a second and creates
nothing: none of the forwarded NvM blocks carries its mark. The same module's
`NvM_ForwardWriteMon` adds the block of the optional write monitor (one block here).

In the Perl core log the variants are visible by name: `ForwardDevInfo` (8 modules),
`ForwardPresetData` (5), `ForwardToMcal` and `PreForward` (1 each), next to 59 plain Forward
steps — each a different kind of hand-over between core modules.

> [!WARNING]
> Never edit `_neofwd`. It is regenerated on every run of the configuration process. To change a
> forwarded value, change its **source** — the component description, the forwarding module's
> own values, or the switch that enables the forwarder — and run the configuration process again.

#### 3. Worked Example
**Who gave NvM its blocks?** Grouping the 55 NvM block descriptors in the forwarded file by the
action named in their `FWD_INFO` mark:

| Action that wrote the block | Blocks |
|---|---:|
| `neo_TrapLog_Generate`: registers, context and call stack, one per core and one common, plus three more | 24 |
| `neo_OsMeasmt_NvM_Forward`: multi-stack trace (6) and OS measurement (1) | 7 |
| `neodaswcpt_multiinstnsrv_action`: sensor-gradient counters (5 of them marked deleted) | 8 |
| `neo_SyC_…` forwarders: system states, observation counters, real-time clock | 6 |
| `neo_Reset_Generate`: reset history | 2 |
| One each: EcuM, crypto keys, main relay, real-time-clock signal, OS measurement, external I/O library, NvM write monitor; one without a mark | 8 |

*Own count from `_neofwd/ecuc_configuration_values_fwd.arxml`.*

So the trap logger's own generate action alone accounts for a block per core and kind of
record: if the number of cores changed, the forwarded set would change without anyone editing
NvM. That is the strength of forwarding — and the reason the final NvM configuration (79
blocks, see [note 02](02_project_values_per_module.md)) can only be read from generated output.

#### 4. Elsewhere
| | Reference package | AUTOSAR wording | Open toolchain |
|---|---|---|---|
| Derivation | forwarder actions writing into the model | service needs, derived parameters | a script that writes a generated config fragment |
| Storage | `_neofwd/*.arxml`, separate from `NeoConf` | (tool-specific) | `build/generated/*.yaml` |
| Ordering | manifest data relations ([note 04](04_action_phases_register_to_generate.md)) | not prescribed | build-graph edges |
| Visibility | merged output, reports | — | a "resolved config" dump |

**Related**
- [Project values per module](02_project_values_per_module.md) · [Action phases register to generate](04_action_phases_register_to_generate.md) · [Typed accessors](07_typed_accessors.md)
- General: [Parameter definition and values](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/01_learning/01_parameter_definition_and_values.md)
- [Workspace folders](../../02_Workspace-and-Build-Pipeline/01_learning/02_workspace_folders.md) — `_neofwd` among the outputs

### Summary Section
<!-- Written by me, from memory, after practising. -->
