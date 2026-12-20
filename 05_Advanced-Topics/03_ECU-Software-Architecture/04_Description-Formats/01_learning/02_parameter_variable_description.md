---
id: ecu-description-formats-n-02-parameter-variable-description
title: Parameter variable description
kind: concept
packages: [NeoAirMod, NeoCmbEst, configuration_output, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "5.4.1, 5.5.1, 5.5.2, 5.5.3, 5.5.5" }
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "4.5" }
  code:
    - { package: NeoAirMod, path: "NeoAirMod/NeoCrCsV_Mon" }
    - { package: NeoCmbEst, path: "NeoCmbEst/NeoCmbPMdl_InjChartc" }
    - { package: configuration_output, path: "_neoout" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/data" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/data" }
    - { package: logs, path: "_neolog/neobuild/performanceLog.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Parameter variable description

### Cue Column
- What does a `*_neoparvar.xml` file describe, and in which XML dialect is it written?
- Which elements carry a measurement variable, a calibration parameter and a system constant?
- What do `SW-DATA-DEF-PROPS` say about a data object, and which AUTOSAR class inherited them?
- Which four data-stage actions read the descriptions, and what do they write?
- Why is the validation of these files the longest action of the software build?
- What are the generated `*_neoparvar.xml` and `*_neoparval.xml` files in `_neoout`?

### Notes Section

#### 1. Essence
Before AUTOSAR, the MSR consortium of German carmakers and suppliers defined XML formats for
exchanging software descriptions; MSR-SW is the one for software and its data. It describes
each **data object** — a variable the software measures, a parameter a calibration engineer
tunes, a constant that selects a variant — together with how to interpret its bits: base
type, conversion to physical values, unit, limits and memory layout of curves and maps.

AUTOSAR took these properties over almost unchanged. `SwDataDefProps` sits in the meta-model
package `MSR::DataDictionary`, and TPS_SoftwareComponentTemplate 5.4.1 lists what they express:
implementation aspects (base type, addressing method), access for the measurement and
calibration system (`swCalibrationAccess`), semantics (compu method, unit, data constraint) and
the record layout used for code generation. Compu methods, units, data constraints and record
layouts follow in 5.5.1, 5.5.2, 5.5.3 and 5.5.5. The same section says these properties feed the
generation of A2L files. So a parameter/variable description is the *source* of what later
appears in the A2L ([note 05](05_a2l.md)); the general side is in
[Measurement and Calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md).

#### 2. In the Reference Package

```mermaid
flowchart LR
    PV["*_neoparvar.xml<br/>1,555 files in 98 packages"] --> EOS["data.eos<br/>load all descriptions"]
    AUTO["_neoout/*_neoparvar.xml<br/>525 generated"] --> EOS
    EOS --> VAL["data.msrdatavalidate<br/>15 min, critical path"]
    EOS --> DD["data.data<br/>data code"]
    EOS --> A2["data.msra2lgen<br/>A2L parts"]
    DD --> H[("1,775 &lt;comp&gt;_dat.h")]
    DD --> C[("one merged data C file")]
    A2 --> PARTS[("A2L fragments for asap2")]
```
*One loader, then three consumers that run side by side: validation, C generation and A2L generation. The validation, not the generation, decides when the next stage may start.*

##### The files
The workspace holds **1,555 `*_neoparvar.xml`** files spread over 98 packages, one or more per
component. Each declares the MSR-SW DTD version 2.2.2 with a vendor extension; the root is
`MSRSW`. Around them sit 65 `*_confrules.xml` files (rules and templates for descriptions, for
example `NeoCmbEst/NeoCmbPMdl_InjChartc/…_neoparvar_tpl_confrules.xml`), 234 `.xt` templates of
descriptions, and the configuration process's own output: **525 `*_neoparvar.xml` in `_neoout`** (462
named `_auto_neoparvar`), descriptions of the data that generated modules own. Next to them sit 535
`*_neoparval.xml` files: lists of configuration items, not data descriptions, which a separate data
step (`data.neoparvalospgen`) reads.

##### What is inside
Counting element occurrences over all 1,555 package files (comments ignored):

| Element | Count | Meaning |
|---|---|---|
| `SW-VARIABLE` | 67,484 | Measurement variable (RAM signal) |
| `SW-CALPRM` | 14,412 | Calibration parameter (value, curve, map) |
| `SW-SYSTEMCONST` | 49,746 declared | Constant that selects a variant ([note 04](04_system_constants_and_conditions.md)) |
| `SW-COMPU-METHOD` | 22,721 | Conversion between stored and physical value |
| `SW-UNIT` / `SW-DATA-CONSTR` | 5,907 / 8,993 | Unit; limits |
| `SW-CLASS` / `SW-CLASS-INSTANCE` | 2,746 / 4,187 | Reusable data structures and their instances |
| `SW-SERVICE` | 21,492 | Library services a component calls |
| `SW-FEATURE` | 2,617 | The component (function) that owns the description |
| `SW-SYSCOND` | 128,764 | Condition under which a reference exists |

`CATEGORY` tells the shape: `VALUE` (88,135 uses), `VALUE_BLOCK` (5,646), `CURVE_INDIVIDUAL`
(3,346), `MAP_INDIVIDUAL` (2,245), `MAP_GROUPED` (970); compu methods are mostly `RAT_FUNC`
(18,587) or `TAB_VERB` (4,129, value-to-text tables). Each component also lists its feature
interfaces with category `EXPORT` or `IMPORT` (about 4,580 each): which data it offers to
others and which it only uses.

Every data object has its `SW-DATA-DEF-PROPS`: references to a base type, compu method, data
constraint, unit, addressing method, code syntax and — for curves and maps — axis descriptions;
plus a calibration-access flag. A sample file such as `NeoAirMod/NeoCrCsV_Mon/neocrcsv_mon_neoparvar.xml`
(about 200 KB) shows the pattern: about 150 data-definition blocks, most with base type,
compu method and data constraint.

##### Who writes them, who reads them
Function developers write them, mostly through their modelling tools: the `ADMIN-DATA` of 701
of the 1,555 files names the tool (675 ASCET, 25 MATLAB, one Simulink); the others name none.
In the software build the data stage reads them
([build stages](../../02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md)):

1. `data.eos` (2.5 min) loads the descriptions into one model: 1,396 of the package files (the
   other 159 are not on this build's list) and the 525 generated ones in `_neoout`.
2. `data.msrdatavalidate` (15 min) checks references, types and limits — the critical path of
   the build.
3. `data.data` (9 min) writes one `<component>_dat.h` per component (**1,775** headers in
   `_neogen/neobuild/filegroup/includes/data`) and one merged data C file (`_merged_dat.c`, about
   535,000 lines, 22 MB) with the definitions and initial values of the calibration data.
4. `data.msra2lgen` (11 min) writes the A2L parts that `asap2` later merges.

> [!TIP]
> When a calibration parameter is missing from the A2L, look first in the component's
> `*_neoparvar.xml` for its `SW-SYSCOND`: a condition that is false for this variant most likely
> removes the parameter from the data code *and* from the A2L (to verify on one case).

#### 3. Worked Example
**One temperature variable, from description to tool.** A self-written description in the
MSR-SW style:

```xml
<SW-VARIABLE>
  <SHORT-NAME>Demo_tCoolant</SHORT-NAME>
  <CATEGORY>VALUE</CATEGORY>
  <SW-DATA-DEF-PROPS>
    <SW-BASE-TYPE-REF>sint16</SW-BASE-TYPE-REF>
    <SW-COMPU-METHOD-REF>Demo_CM_Temp_0p1</SW-COMPU-METHOD-REF>
    <SW-DATA-CONSTR-REF>Demo_DC_Temp</SW-DATA-CONSTR-REF>
    <SW-CALIBRATION-ACCESS>READ-ONLY</SW-CALIBRATION-ACCESS>
  </SW-DATA-DEF-PROPS>
</SW-VARIABLE>
```

Read it like this: the C object is a signed 16-bit integer; the compu method (declared
elsewhere in the file) says one bit is 0.1 °C; the data constraint gives the valid range;
calibration tools may read but not write it. From this one block, `data.data` emits an
`extern` declaration in the component's `_dat.h` so that other components can import the
signal, and `data.msra2lgen` writes a `MEASUREMENT` with the same name, type, conversion and
limits. The address is still missing; it is filled in after the link. A raw value of 853 is
then shown as 85.3 °C.

#### 4. Elsewhere

| Need | Reference package | AUTOSAR | Open / public |
|---|---|---|---|
| Data object properties | MSR-SW `SW-DATA-DEF-PROPS` | `SwDataDefProps` (SWCT 5.4) | A2L blocks written by hand or by a script |
| Conversion | `SW-COMPU-METHOD` | `CompuMethod` (SWCT 5.5.1) | A2L `COMPU_METHOD` |
| Owner of the description | `SW-FEATURE` per component | `SwComponentType` / `BswModuleDescription` | none: one file per module by convention |
| Vendor extras | vendor DTD extension | special data `SDG` (GST 4.5) | free-form comments |

An open toolchain without MSR-SW can keep one YAML or JSON file per module listing variables
and parameters with type, scaling and limits, generate the C declarations and the A2L blocks
from it, and fill addresses from the ELF after the link. What must not be lost is the single
source: C and A2L generated from the same description cannot disagree.

**Related**
- General: [Measurement and Calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md) · [Methodology and Templates](../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/README.md)
- Next steps of the data: [Code Generation](../../05_Code-Generation/README.md) · [A2L](05_a2l.md) · [Address and value exchange files](08_address_and_value_exchange_files.md)
- This topic: [Component config data and labels](03_component_config_data_and_labels.md) · [System constants and conditions](04_system_constants_and_conditions.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
