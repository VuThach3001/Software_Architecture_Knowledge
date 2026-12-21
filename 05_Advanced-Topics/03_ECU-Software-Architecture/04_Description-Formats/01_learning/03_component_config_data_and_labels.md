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
    - { package: configuration_output, path: "_neoout/dsm_auto_cal_del_characteristics.txt" }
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
- What is a *label*, and why can the same label be in one A2L and not in another?
- How many characteristics does the delivered A2L lose compared with the internal one, and why?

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
measurement and calibration tool — the A2L name. It often equals the C symbol but need not:
generators create labels, and integrators hide labels from some deliverables. Whether a data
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
    DG --> DEL[("_neoout/dsm_auto_cal_del_characteristics.txt")]
    ADX --> A2L["asap2 stage"]
    DEL --> A2L
```
*Configuration items flow to the generators of the platform services; the diagnostic generator also decides which labels the A2L step maps and which it removes.*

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
  a list of labels to remove from the delivered A2L.

##### Labels in and out of the A2L
The `asap2` stage builds two A2L files from the same data: an internal one and the delivered
one ([note 05](05_a2l.md)). Three plain-text **deletion lists** decide the difference:
`_neoout/dsm_auto_cal_del_characteristics.txt` (4,722 labels, generated) and two project lists in
`NeoTOOLCONF/NeoMake` (6 characteristics, 20 measurements, written by hand). Together they are
exactly the 4,728 characteristics and 20 measurements that only the internal A2L has.

> [!NOTE]
> Hiding a label from the A2L does not remove the data from the hex: the parameter is still
> compiled, linked and flashed — the calibration tool simply cannot see it.

#### 3. Worked Example
**Why the delivered A2L is smaller.** The internal A2L in `_bin/neobuild` has 118,262
characteristics, the delivered one 113,534. The difference is 4,728. Comparing the two name
lists: every one of the 4,728 missing names is on a deletion list, and the delivered A2L
contains no name that the internal one lacks. For measurements the difference is 20 (78,964
against 78,944), matching the project's measurement list. So the deletion lists are the only
filter between the two files.

A self-written configuration item in the same style, asking for two processes:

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

Read it as "component Demo needs these two processes to exist in some task". It does not say
*which* task or rate: that is the schedule's job. The log shows the reverse check: a process that
the schedule names but no component requires is ignored with a warning (1,147 in this build).
What happens when a required process such as `Demo_Proc_10ms` is missing from the schedule is not
visible in the logs (to verify) — worth checking, because a process that is never scheduled
never runs.

#### 4. Elsewhere

| Need | Reference package | AUTOSAR | Open toolchain |
|---|---|---|---|
| "Schedule my process" | `NEO_PROCESS_REQUIRE` item | runnable + event, mapped to a task in the RTE configuration | a task table in the RTOS config (Zephyr, FreeRTOS) |
| Fault paths and inhibitions | `DSM` / NEOSPEC items | Dem events, FiM inhibition, diagnostic extract | hand-written fault table |
| Vendor extras | `CONF-ITEM` name-value pairs | special data `SDG` (GST 4.5) | YAML/JSON side files |
| Hide a label | deletion lists | — (A2L is outside AUTOSAR) | filter while generating the A2L |

**Related**
- General: [Diagnostic Stack](../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md) · [Measurement and Calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md)
- Specific: [OS and Scheduling](../../09_OS-and-Scheduling/README.md) · [Post-Build](../../07_Post-Build/README.md)
- This topic: [Parameter/variable description](02_parameter_variable_description.md) · [A2L](05_a2l.md) · [Address and value exchange files](08_address_and_value_exchange_files.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
