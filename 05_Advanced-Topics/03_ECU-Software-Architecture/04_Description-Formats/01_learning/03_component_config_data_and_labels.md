---
id: ecu-description-formats-n-03-component-config-data-and-labels
title: Component config data and labels
kind: concept
packages: [NeoAirMod, NeoConf, NeoOs, NeoDSMApl, NeoTOOLCONF, configuration_output, binaries, logs]
sources:
  spec:
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "4.5" }
    - { release: R19-11, document: TPS_DiagnosticExtractTemplate }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "5.4.1" }
  code:
    - { package: NeoAirMod, path: "NeoAirMod/NeoEGRClgLP_MonEta" }
    - { package: NeoConf, path: "NeoConf/NeoDSMApl" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched" }
    - { package: NeoOs, path: "NeoOs/neo_OsArSchedExtn" }
    - { package: configuration_output, path: "_neoout" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake" }
    - { package: logs, path: "_neolog/neofw/project.log" }
status: reviewed
---

# Cornell Notes

## Topic: Component config data and labels

### Cue Column
- What does a component declare in its `*_confdata.xml` that its parameter/variable description cannot say?
- Which domains do the configuration items belong to, and which one is by far the most common?
- Who reads the OS items, and what happens to a required process that is not scheduled?
- What are the `_neospecdata`, `_neospecdoc` and `_xdd*` files?
- What is a *label*, and why does it often differ from the name that the linker knows?
- How does a tool get from a label to an address?

### Notes Section

#### 1. Essence
A component needs more from the platform than memory for its data. It needs its
processes scheduled, its fault paths and function inhibitions registered with diagnostics,
non-volatile blocks reserved, diagnostic signals published. AUTOSAR models these needs in
several places: runnables and their events in the internal behaviour of a component, service
needs and diagnostic events in its description, the diagnostic extract for the diagnostic
view (TPS_DiagnosticExtractTemplate). Vendor data that has no standard home goes into
**special data** — named groups of name-value pairs (`SDG`/`SD`, TPS_GenericStructureTemplate
4.5).

A **label** is the name under which a calibration parameter or measurement appears to the
measurement and calibration tool — the A2L name. It often equals the C symbol but need not: a
parameter can be a member of a structure, or an element of an array, and then only a generated
label gives it a readable name. Whether a data
object may be read or written by the tool is its calibration access
(TPS_SoftwareComponentTemplate 5.4.1).

#### 2. In the Reference Package

```mermaid
flowchart LR
    CD["*_confdata.xml<br/>1,330 files"] --> OS["OS items<br/>process requirements"]
    CD --> DSM["DSM items<br/>fault paths, inhibitions"]
    CD --> OTH["EEP, SIGNALS, BYP, …"]
    NEOSPEC["*_neospecdata / *_neospecdoc / *_xdd*<br/>1,156 files"] --> DSM
    OS --> SE["NeoOs/neo_OsArSchedExtn<br/>generator, phase 1"]
    TS["NeoConf/NeoOsShell/…schedcfg.neosched<br/>task schedule"] --> SE
    SE --> OSV[("OS values in _neofwd")]
    DSM --> DG["diagnostic generators<br/>phase 1"]
    DG --> ADX[("_neoout/*_auto.adx<br/>label → symbol")]
    DG --> COD[("C code and data<br/>descriptions in _neoout")]
    ADX --> A2L["asap2 stage"]
```
*Configuration items flow to the generators of the platform services. The diagnostic generators also write label maps, so that the A2L can show readable names for generated data.*

##### Configuration data: one container, many domains
The package holds **1,330 `*_confdata.xml`** files (1,241 in the function packages, 89 under
`NeoConf`). They use the same MSR-SW dialect as the parameter/variable descriptions
([note 02](02_parameter_variable_description.md)), but their body is a `CONF-SPEC`: nested
**configuration items**, each a `SHORT-NAME` with a text value (`VT`, about 150,000 of them)
or a number (`VF`, about 16,800). The top-level item names the domain (files counted once per
domain they contain):

| Domain | Files | Most common items |
|---|---|---|
| `OS` | 869 | `NEO_PROCESS_REQUIRE` (11,431): a process this component needs scheduled |
| `DSM` | 288 | function-identifier additions (11,606), element names, inhibitions |
| `EEP` | 87 | non-volatile data needs |
| `SIGNALS` | 51 | diagnostic signals: limits, PID elements (2,722 PID entries) |
| `BYP` | 52 | bypass support |
| others | fewer each | `AVS`, `ATS`, `NEOINJSET`, `NEOCOENG`, `DIO`, `ADC`, … |

The file name tells the origin: 439 end in `_ascet_confdata.xml`, a few in `_matlab_confdata.xml`
— their `ADMIN-DATA` names the modelling tool that wrote them. A small example is
`NeoAirMod/NeoEGRClgLP_MonEta/neoegrclglp_moneta_ascet_confdata.xml` (3 KB): three
`NEO_PROCESS_REQUIRE` items, one per process of that monitor (initialisation, cyclic, clear).

Diagnostic descriptions use the same item structure in separate files: 515 `*_neospecdata.xml`
and 512 `*_neospecdoc.xml` (domains `DSM_NEOSPEC`, `DIANEOSPEC`: which fault path inhibits which function,
with about 12,450 inhibition entries; names, enables and limp-home settings of fault paths),
and 129 `*_xdd*.xml` files (`_xddgq`, `_xddbq`, `_xddcarb`, `_xddsic`) with the diagnostic data of
individual monitors.

##### Who reads them
- **OS items.** The OS scheduling extension's generator (`NeoOs/neo_OsArSchedExtn`) matches the
  processes of the task schedule (`NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched`) against
  the `NEO_PROCESS_REQUIRE` items. A scheduled process that no component requires is ignored
  with a warning — `_neolog/neofw/project.log` has 1,147 such warnings, most likely schedule entries
  of functions that this variant does not contain (to verify). The converted schedule
  reaches the OS as forwarded values in `_neofwd`.
- **DSM and NEOSPEC items.** The diagnostic generators of phase 1 read them; `_neolog/bsw/ConfProcessLog.txt`
  shows the largest inputs are under `NeoConf/NeoDSMApl` (fault-inhibition data, thousands of log
  lines each). They write C code, **15 label-to-symbol files** `_neoout/*.adx` (for example
  `neodfc_auto.adx` with 4,197 entries; see [note 08](08_address_and_value_exchange_files.md)) and
  data descriptions for the generated parameters and variables.

##### Labels: from the linker's name to the engineer's name
The linker knows symbols. The calibration engineer wants names from the function description.
An `.adx` file connects the two: each entry holds the name that the linker knows (`LABEL-NAME`)
and the name in the A2L (`MAP-LABEL-NAME`). The largest map, `mapping_h_c.adx` of the data stage,
has 93,155 entries:

| Kind of entry | Entries | Why a map is needed |
|---|---:|---|
| both names are equal | 26,310 | a plain variable: the entry only confirms the name |
| the linker name is a member of a structure | 65,783 | the data of a unit is grouped in structures; most labels leave out the name of the structure |
| other forms | 1,062 | mostly file-local variables |

The diagnostic generators need maps because they put the states of all fault checks into one
array: the linker knows element 5, the A2L shows the name of the fault check. The `asap2` stage
joins all maps with the addresses from the ELF ([note 05](05_a2l.md)). A project can deliver a
reduced A2L.

#### 3. Worked Example
**One unit, from its configuration data to its labels.** The unit `Demo` and all numbers are
invented. Its `demo_confdata.xml` asks for two processes:

```xml
<CONF-ITEM>
  <SHORT-NAME>OS</SHORT-NAME>
  <CONF-ITEMS>
    <CONF-ITEM>
      <SHORT-NAME>NEO_PROCESS_REQUIRE</SHORT-NAME>
      <VT>Demo_Proc_Ini</VT>
    </CONF-ITEM>
    <CONF-ITEM>
      <SHORT-NAME>NEO_PROCESS_REQUIRE</SHORT-NAME>
      <VT>Demo_Proc_10ms</VT>
    </CONF-ITEM>
  </CONF-ITEMS>
</CONF-ITEM>
```

**Step 1: the processes.** The items say that the processes must exist in some task. They do not
say *which* task: that is the job of the schedule. The generator compares both sides:

| Process | Required by a unit | In the schedule | Result |
|---|---|---|---|
| `Demo_Proc_Ini` | yes | yes | scheduled |
| `Demo_Proc_10ms` | yes | yes | scheduled |
| `Demo_Proc_100ms` | no | yes | ignored, with a warning |

The third line can appear after a unit was removed: the schedule still has the old entry. Check
the other direction too: a process that is required but not scheduled never runs.

**Step 2: the labels.** `Demo` has two parameters. The generated code keeps them in one structure
at `0x80001000`: first `_Demo_tMax_C` (`sint16`), then `_Demo_facGain_C` (`float32`). A `float32`
starts at a multiple of 4, so the compiler leaves 2 bytes free after the first member. The
offsets are 0 and 4. The label map says:

```xml
<MEMORY-ELEMENT>
  <LABEL-NAME>DATA_Demo._Demo_facGain_C</LABEL-NAME>
  <MAP-LABEL-NAME>Demo_facGain_C</MAP-LABEL-NAME>
</MEMORY-ELEMENT>
```

**Step 3: the address.** The unit's fault check `Demo_SigMax` got number 5 in the array `Demo_st` of
`uint16` elements at `0x70002000`. Now every label has an address:

| Linker name | Label in the A2L | Address |
|---|---|---|
| `DATA_Demo._Demo_tMax_C` | `Demo_tMax_C` | `0x80001000` |
| `DATA_Demo._Demo_facGain_C` | `Demo_facGain_C` | `0x80001000` + 4 = `0x80001004` |
| `Demo_st[5]` | `Demo_st.Demo_SigMax` | `0x70002000` + 5 · 2 = `0x7000200A` |

If the next version adds a fault check before `Demo_SigMax`, its number becomes 6 and its address
`0x7000200C`. The label stays the same, so the engineer's measurement setup still works with the
new A2L.

#### 4. Elsewhere

| Need | Reference package | AUTOSAR | Open toolchain |
|---|---|---|---|
| "Schedule my process" | `NEO_PROCESS_REQUIRE` item | runnable + event, mapped to a task in the RTE configuration | a task table in the RTOS config (Zephyr, FreeRTOS) |
| Fault paths and inhibitions | `DSM` / NEOSPEC items | Dem events, FiM inhibition, diagnostic extract | hand-written fault table |
| Vendor extras | `CONF-ITEM` name-value pairs | special data `SDG` (GST 4.5) | YAML/JSON side files |
| Readable label for a C object | `.adx` label map | symbol name in the RTE's McSupportData | name from the ELF debug information, or a mapping table |

**Related**
- General: [Diagnostic Stack](../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md) · [Measurement and Calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md)
- Specific: [OS and Scheduling](../../09_OS-and-Scheduling/README.md) · [Post-Build](../../07_Post-Build/README.md)
- This topic: [Parameter/variable description](02_parameter_variable_description.md) · [A2L](05_a2l.md) · [Address and value exchange files](08_address_and_value_exchange_files.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
