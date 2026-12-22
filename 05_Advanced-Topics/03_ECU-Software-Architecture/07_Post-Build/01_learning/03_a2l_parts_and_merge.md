---
id: ecu-post-build-n-03-a2l-parts-and-merge
title: A2L parts and merge
kind: flow
packages: [Rte, NeoCalSup, NeoSwSCust, NeoTOOLCONF, generated_intermediates, binaries, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "3.6.1.20, 3.6.1.29" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.4" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/asap2" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_lists" }
    - { package: NeoCalSup, path: "NeoConf/NeoCalSup/neo_BypAdapt" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/AGI" }
    - { package: binaries, path: "_bin/neobuild" }
    - { package: logs, path: "_neolog/neobuild/module/asap2" }
status: reviewed
---

# Cornell Notes

## Topic: A2L parts and merge

### Cue Column
- Which inputs does AUTOSAR's task "Generate A2L" take?
- Name the five kinds of A2L parts in the reference package and where each comes from.
- Why does the big A2L part from the data stage contain no addresses?
- What does `asap2.ara2lgen` read, and what does it write?
- What happens in the three parts of `asap2.a2lmerge`?
- About 6,700 merge warnings: what are they about, and why does the build still pass?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    RTE["RTE MC support data"] --> GEN["Generate A2L"]
    LOC["Local MC support data<br/>(BSW, SWC internals)"] --> GEN
    DRV["MC driver support data<br/>(XCP, emulation interface)"] --> GEN
    MAP["Map of the ECU executable"] --> GEN
    FLAT["Flat map, alias names"] --> GEN
    GEN --> A2L[("A2L file")]
```
*AUTOSAR's view: one task, many inputs. In practice each input becomes an A2L part, and a merge puts the parts together.*

An A2L file (ASAM MCD-2 MC) describes everything a calibration tool may see: measurements,
calibration parameters with their conversions and record layouts, functions that group
them, memory segments and interface data for the access hardware. No single generator
knows all of it. AUTOSAR's task "Generate A2L" (TR_Methodology 3.6.1.29) lists the
inputs: the RTE's measurement and calibration support data (written by the RTE
generator, SWS_RTE 4.2.9.4), the local MC support data of BSW modules and components
(TR_Methodology 3.6.1.20), the MC driver support data, the map of the executable, the
flat map and alias names. In a real build each source yields an **A2L part**, and a
merge step combines them, resolves duplicates and fills in addresses. The format is
covered in [Description Formats](../../04_Description-Formats/README.md) (note 05); this
note follows the parts.

#### 2. In the Reference Package

```mermaid
flowchart TB
    subgraph EARLY["Written before the link"]
        TPL["A2L template of the data stage<br/>text template, 86 MB<br/>94,877 CHAR, 71,087 MEAS, no addresses"]
        NEOMSGCP["measurement-copy part<br/>data/neomsgcp/neomsgcp.a2l"]
        AGI["interface parts<br/>one set per access path"]
    end
    subgraph POST["asap2 stage, after the link"]
        ARA["asap2.ara2lgen, 20 s<br/>RTE MC support data to ar_a2lgen.a2l"]
        ADC["asap2.adc.greenhills<br/>final ADX (note 02)"]
        M["asap2.a2lmerge, 64 s"]
    end
    CUST["2 A2L snippets<br/>asap2_files.lst"]
    TPL --> M
    NEOMSGCP --> M
    AGI --> M
    ARA --> M
    ADC --> M
    CUST --> M
    M --> ORG[("_bin/neobuild/&lt;project&gt;_internal_org.a2l")]
    M --> MER[("_neogen/neobuild/module/asap2/&lt;project&gt;_merged.a2l")]
```
*Three parts exist before the link, one is made right after it, two snippets come from packages; the merge turns them into one file.*

##### The parts
1. **The A2L template of the data stage.** `data.msra2lgen` turns the parameter and
   variable descriptions of the application and many BSW packages into one template file
   (`*.a2ltpl`, 86 MB) in `_neogen/neobuild/module/asap2`. It is a text template: where an
   address belongs, it holds a placeholder call that looks the object's name up in the
   address table. It holds 94,877 `CHARACTERISTIC` and 71,087 `MEASUREMENT` blocks.
2. **The RTE part.** `asap2.ara2lgen` (20.5 s) loads the RTE's MC support data, writes an
   updated copy (`mc_support_update/Rte_McSupportData_updated.arxml`, 87 MB), validates
   units, conversion methods, record layouts and every MC data instance, and writes
   `ar_a2lgen.a2l` (2.5 MB, ASAM version 1.6, German as the description language) plus
   the name mapping `ar_a2lgen_mapping.adx`. Its log has many "missing long name"
   warnings and a few errors for instances without a short name, which are skipped.
3. **The measurement-copy part.** `_neogen/neobuild/module/data/neomsgcp/neomsgcp.a2l`, listed together
   with the RTE part in `neomsgcp_ara2lgen_combined_files.lst`.
4. **Interface parts.** An access path is one way for a tool to reach the data in the ECU, for
   example XCP on a bus. For each path the data stage copies a template from `NeoTOOLCONF/AGI`
   and generates address maps and parameters into `_neogen/neobuild/module/asap2/agi`. In the A2L
   each path becomes `IF_DATA` blocks of its own type: one block for the whole module describes
   the connection, and small blocks inside the single objects say how to measure them. A tool
   reads the blocks whose type it knows and ignores the others, so one A2L can serve several
   tools.
5. **Snippets.** `_neogen/neobuild/filegroup/src_lists/asap2_files.lst` names two hand-written
   A2L files: one from the customer shared software (`NeoSwSCust/NeoSwSCust_Common`) and one
   bypass-adaptation snippet in `NeoConf/NeoCalSup/neo_BypAdapt`.

##### The merge, in three parts
`asap2.a2lmerge` takes 64 seconds; its options are in
`_neogen/neobuild/module/asap2/opt/a2lmerger_internal.opt` and the A2L header template lives in
`NeoTOOLCONF/A2LmergerTmplt`.
1. **ADX processing** builds the final address table ([note 02](02_address_calculation.md)).
2. **Header and template rendering** fills every placeholder of the template with its
   address and writes `_bin/neobuild/<project>_internal_org.a2l` (76.5 MB). Objects without
   an address are skipped (option "skip elements with missing address").
3. **Merging** adds the RTE and measurement-copy parts, the interface data and the
   snippets, combines multiple `MODULE`s into one and writes
   `_neogen/neobuild/module/asap2/<project>_merged.a2l` (93.7 MB). The mode is "productive" and
   the ASAM version is checked.

| Block | `_internal_org.a2l` | after the merge (`_internal.a2l`) |
|---|---|---|
| `CHARACTERISTIC` | 94,877 | 118,262 |
| `MEASUREMENT` | 71,087 | 78,964 |
| `FUNCTION` | 2,831 | 3,068 |
| `COMPU_METHOD` | 5,783 | 6,780 |
| `RECORD_LAYOUT` | 113 | 212 |
| `MEMORY_SEGMENT` | 73 | 73 |

The counts after the merge are read from `_internal.a2l`, which the next step writes
from the merged file after adding only two system constants
([note 04](04_a2l_extension.md)). To repeat the count, search for `/begin`, then any number of
spaces, then the block name: the parts do not all use the same spacing, and a search with exactly
one space misses the 997 conversion methods that the other parts add.

##### Duplicates
When an object exists in a platform part *and* in the customer snippet, the merger
compares them and warns on differences. In this build: 4,560 measurements with a
different upper limit, 758 with a different lower limit, 310 with different conversion
coefficients and 1,056 functions with a different version, 6,684 in total; an option
(`deactivate_specific_dupmeas_warnings`) turns off some further duplicate-measurement
warnings. They are warnings, not errors. In the cases checked, the merged A2L keeps one
copy of the measurement with the snippet's limits and the address from the ADX; whether
that holds for every kind of duplicate is not stated in the inputs (to verify). All of it
is in `_neolog/neobuild/module/asap2/a2lmerger.log`.

> [!WARNING]
> Read a few of the limit warnings before judging them. The ones checked here are only
> rounding: the platform part writes a limit with three decimals, the snippet the exact
> binary value (for example 199.994 against 199.9939…). A real mismatch would matter,
> because a calibration tool enforces the A2L's limits.

#### 3. Worked Example
**Follow one RTE measurement.** A component writes a value that the RTE buffers in a
global variable inside `Rte.c`.
1. The RTE generator describes the buffer as an MC data instance in
   `Rte_McSupportData.arxml`, with its symbol name and data type.
2. `asap2.ara2lgen` validates it and writes a `MEASUREMENT` into `ar_a2lgen.a2l`, plus a
   mapping entry from the A2L name to the C symbol.
3. The address calculator finds the C symbol in the ELF; the ADX processing attaches the
   mapping name.
4. The merge adds the measurement to the internal A2L with the address from the ADX.

**Counting the parts.** 118,262 − 94,877 = 23,385 characteristics and
78,964 − 71,087 = 7,877 measurements are not in the data-stage template; they come from
the RTE and measurement-copy parts and the two snippets.

#### 4. Elsewhere

| Need | Reference package | Common alternatives |
|---|---|---|
| A2L from AUTOSAR MC data | RTE part generator | Vector and ETAS RTE tools export A2L parts (to verify) |
| Template with address placeholders | data-stage template | Generator writes `ECU_ADDRESS 0`; a later updater patches addresses |
| Merge of parts | A2L merger with duplicate checks | Vector ASAP2 Merger, ETAS ASAP2 tools, `a2ltool --merge` (to verify) |
| Header and `MOD_PAR` | template in `NeoTOOLCONF` | a hand-written master A2L that includes parts with `/include` |

The ASAM format allows `/include` of other A2L files, which is the simplest merge;
dedicated mergers add what `/include` cannot: duplicate detection, limit checks and
one consistent `MODULE`.

**Related**
- [Address calculation](02_address_calculation.md) · [A2L extension](04_a2l_extension.md) · [Calibration data patching](05_calibration_data_patching.md)
- [Code Generation](../../05_Code-Generation/README.md) (the data stage) · [Calibration and Measurement](../../11_Basic-Software/15_Calibration-and-Measurement/README.md)
- General: [AUTOSAR measurement and calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md) · [XCP](../../../../03_Interfaces-and-Protocols/05_Automotive/06_XCP/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
