---
id: ecu-configuration-process-n-04-action-phases-register-to-generate
title: Action phases register to generate
kind: flow
packages: [Mem, NeoComServices, build_framework_state, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.3, 2.7.4, 2.7.7" }
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "10.2" }
  code:
    - { package: build_framework_state, path: ".buildframework/default/actionLogging" }
    - { package: logs, path: "_neolog/bsw/ConfProcessLog.txt" }
    - { package: logs, path: "_neolog/problems_bak.log" }
    - { package: Mem, path: "Mem/NvM/NvM_NEOBAM.arxml" }
    - { package: NeoComServices, path: "NeoComServices/ComM/ComM.neobam" }
status: reviewed
---

# Cornell Notes

## Topic: Action phases register to generate

### Cue Column
- Name the phase names of the configuration process and what each kind of action does.
- Do all Register actions run before the first Generate action? What do the logs show?
- What decides the real order, and where does the phase order still hold?
- Which actions bracket the run, and what does the last one write?
- Follow ComM and NvM through one run: which action of which module comes when?
- Why can a Forward action run before the same module's Prepare action?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    P["Prepare ECU configuration<br/>2.7.3"] --> C["Configure BSW and RTE<br/>2.7.4 · no fixed order"]
    C --> G["Generate BSW and RTE<br/>2.7.7 · checks, then code"]
    C -.->|"activities read and<br/>write the configuration"| C
```
*AUTOSAR fixes the activities but not the order of configuration steps inside them; that order comes from who writes what another reads.*

AUTOSAR's methodology has the integrator prepare a base ECU configuration (TR_Methodology
2.7.3), then configure BSW and RTE in steps whose order is **not prescribed**: one
configuration activity may produce a description another reads, e.g. configuring the RTE
produces a description that configuring Com reads (2.7.4, TR_METH_01089). Generation follows: each generator
reads its parameters, checks them for errors, consistency and completeness, and writes code
(2.7.7, TR_METH_01092). The build action manifest makes the order computable: start actions,
then dynamic actions ordered by their data, then tear-down actions (TPS_GenericStructureTemplate
10.2). The reference package names its steps by **phase**; this note shows what the names mean
and what really decides the order. The run as a whole is in
[Two phase build](../../02_Workspace-and-Build-Pipeline/01_learning/03_two_phase_build.md).

#### 2. In the Reference Package

![One configuration run: bars for each phase name spanning almost the whole run, and the ComM and NvM actions lighting up in run order](assets/04_action_phases_register_to_generate-nvm-chain.svg)

*Animated: the chain below lights up step by step and its dot appears on the phase lane above.
As a still picture: every phase bar spans almost the whole run, so phases are roles, not
stages; the chain shows the order that the data imposes.*

##### The phase names
Action names end in a phase, and the older Perl core scripts log the same names per module
in `_neolog/bsw/ConfProcessLog.txt` (109,746 lines; "Register phase for module …"):

| Phase | What an action of this kind does (own reading) | Example |
|---|---|---|
| Register | announces a module and what it provides | `Dem_Register`, `NeoCoEng_Register` |
| SetGlobals | sets project-wide switches | core scripts, 30 modules |
| Prepare | collects and pre-processes inputs, assigns ids | `ComMPreparator` (channel and user ids) |
| Forward (DevInfo, PresetData, ToMcal) | writes values into its own or another module's configuration | `ComMForwarder`, `neo_IoExt…_ForwardDevInfo` |
| Validate | checks values, reports errors and warnings | `Com_Validate`, `ComMValidator` |
| Generate | writes C, headers, descriptions, reports | `NvM_GenerateCode`, `ComMGenerator` |
| Export | hands finished values to later tools | `NvM_Export`, `Com_Export` |

Action counts and times per phase are in
[Two phase build](../../02_Workspace-and-Build-Pipeline/01_learning/03_two_phase_build.md).

##### Phases interleave
Sorting the 752 action logs of one run by their start time shows that the phase names are
**not** stages that follow each other:

| Phase name in the action | First start | Last start |
|---|---|---|
| Register | 13:17:11 | 13:59:37 |
| Prepare | 13:17:18 | 13:57:02 |
| Forward | 13:17:21 | 14:02:29 |
| Validate | 13:17:20 | 14:02:10 |
| Generate | 13:17:17 | 14:02:38 |
| Export | 13:18:22 | 14:00:57 |

*Own tally by substring of the action name; the run starts with `Setup` at 13:16:33.*

The first Generate action (`Bfx_Generate`, a library that needs nothing from anyone) starts
44 seconds after `Setup`; the last Register action starts 42 minutes later. As far as the
logs show, the order comes from the data declared in the manifests
([note 03](03_build_action_manifests.md)): an action starts once every action that creates
something it reads has finished, as TPS_GST 10.2 prescribes. In the log,
actions that became ready together appear in alphabetical order (13:17:11 to 13:17:34:
`BasSvr…`, `Bfx…`, `NeoCB_Check…`, `CanTp…`, `ComMPreparator`, …), which suggests the framework
runs one "wave" of ready actions at a time (to verify).

##### Where the phase order still holds
Inside one module the order follows the phases, because each step reads what the one before
wrote: ComM runs `ComMPreparator` (13:17:19) → `ComMForwarder` (13:43:32) → `ComMValidator`
(13:56:24) → `ComMGenerator` (13:56:51). Not always, though: `PduR_Forward` starts at
13:17:30, forty minutes **before** `PduR_Prepare` (13:57:02) — PduR's forwarder reads nothing
its own preparator writes, so nothing holds it back. Com even exports before it forwards
(`Com_Export` 13:44:24, `Com_Forward` 13:44:27). A phase name is a statement about the
*kind* of work, not a promise about its time.

##### The brackets
`Setup` (13:16:33) and `BctStart` open the run; `BctEnd` (14:04:03, 50 s) closes it with a
validation of the whole project. Its findings go to `_neolog/problems_bak.log` — 12,975 lines in
this run, with 1,843 entries marked as errors and 7,667 as warnings. The largest warning groups
are one project-validation code (3,127), the openArchitectureWare checks (2,522) and the Java
validators (1,025); most errors carry the configuration tool's own codes (two codes alone
account for 1,135). The run nevertheless completed and phase 2
started; which findings would stop the build is not visible in the log (to verify).

#### 3. Worked Example
**The ComM → NvM chain.** ComM's manifest declares that its forwarder creates the length and
RAM address of an NvM block (ComM's own block, when ComM references one). NvM's code generator
reads the whole NvM module, so the framework must run it after `ComMForwarder` — the
declaration alone sets the order. In this project ComM references no NvM block: the forwarder's
action log shows it reaching the NvM step and writing nothing there.

```mermaid
gantt
    title ComM and NvM actions in one run (start times)
    dateFormat HH:mm:ss
    axisFormat %H:%M
    ComMPreparator          :p, 13:17:19, 1s
    ComMForwarder           :crit, f, 13:43:32, 2s
    NvM_ForwardServiceNeeds :n1, 13:56:21, 1s
    NvM_ForwardWriteMon     :n2, 13:56:22, 1s
    ComMValidator           :v, 13:56:24, 3s
    NvM_GenerateArxml       :g1, 13:56:28, 3s
    NvM_GenerateCode        :crit, g2, 13:56:31, 5s
    ComMGenerator           :g3, 13:56:51, 2s
    NvM_Export              :e, 13:57:01, 1s
```
*Each action takes seconds; the waiting between them is for other modules' actions that create what they read. The two red bars are the declared ComM write into NvM and the NvM code generation that must follow it.*

Read it from the logs: `.buildframework/default/actionLogging/ComMForwarder.txt` shows the
start; the NvM forwarders follow 13 minutes later. Matching the manifests explains the wait:
nine actions declare outputs that overlap what `NvM_ForwardServiceNeeds` reads, and the last
of them, `neo_NvmAdpr_Forward`, starts at 13:56:19, two seconds before it. The NvM code is
generated at 13:56:31, ten seconds after the first NvM forwarder; 20 actions in all (NvM's
own two forwarders included) declare that they write into NvM's configuration, and `NvM_Export` waits for the generator by an
explicit predecessor link. A late NvM generator is therefore not slow (5 s); it is **last in
line** because so many modules contribute blocks
([note 05](05_forwarding_values_between_modules.md)).

#### 4. Elsewhere
| | Phase-named actions (reference package) | Strict stages | Plain build graph |
|---|---|---|---|
| Order | data relations, phase names as hints | all of stage *n* before stage *n+1* | data relations only |
| Benefit | names tell the kind of work | easy to reason about | maximal parallelism |
| Risk | names suggest an order that is not there | a slow module delays every stage | hidden dependencies |

In an open toolchain the same structure appears when each module's generator is split into
small steps (collect → contribute to others → check → generate) and a build graph orders them
by their inputs; the phase names are then just labels in the step names.

**Related**
- [Build action manifests](03_build_action_manifests.md) · [Forwarding values between modules](05_forwarding_values_between_modules.md) · [Generators and templates](06_generators_and_templates.md)
- [Build logs and failure triage](../../02_Workspace-and-Build-Pipeline/01_learning/05_build_logs_and_failure_triage.md)
- General: [Dependency driven builds](../../../../02_Software/05_Build-System/02_Make-CMake/01_learning/01_dependency_driven_builds.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
