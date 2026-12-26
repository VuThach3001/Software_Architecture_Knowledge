---
id: ecu-rte-and-legacy-processes-n-03-ecu-extract-and-flat-map
title: ECU extract and flat map
kind: concept
packages: [NeoConf, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: TPS_SystemTemplate, section: "5.1.1, 5.1.2, 12.2, 12.5.1" }
  code:
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_extr.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_flatmap.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_flatview_swcd.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/neortecfggen/NeoRteCfgGen_Ecu_Extract.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/neortecfggen/NeoRteCfgGen_FlatMap.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/neortecfggen/NeoRteCfgGen_FlatView_swcd.arxml" }
    - { package: logs, path: "_neolog/neobuild/module/rtegen/neortecfggen/neortecfggen.log" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/autosar_files_all.lst" }
status: reviewed
---

# Cornell Notes

## Topic: ECU extract and flat map

### Cue Column
- Which mapping locates a component, and which selects its implementation?
- Why can a flat map contain more descriptors than the ECU has components?
- What would an empty generated map tell you about the full set of inputs?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  D["Flat instance descriptor"] -.->|upstream reference when present| U["Upstream instance"]
  D -->|ECU extract reference| P["Prototype in ECU flat view"]
  M["Component to ECU mapping"] --> P
  M --> E["ECU instance"]
  I["Component to implementation mapping"] --> P
  I --> B["Implementation"]
  classDef app fill:#cfe8ff
  class P,U app
```
*Start at the prototype. Its deployment, implementation and upstream identity answer three different questions.*

An ECU extract describes the part of a system that an ECU integrator needs. If a reader asks where a
component runs, a component-to-ECU mapping is the useful starting point. If the question is which
implementation supplies the component, follow the implementation mapping. If someone hands you a name
from a hierarchical design and asks where it went, look at traceability through the flat map.

An instance reference can carry several levels of context. Consider a design with left and right
branches, each containing a sensor with the same local name. Both sensors can even use the same component
type. Matching on the final word loses the branch that makes the reference unique. Preserve the context
as you move between models.

#### 2. In the Reference Package

##### Pair each extract with its view

Open `NeoConf/__CONFIG/config_ecu_extr.arxml` and compare it with `NeoRteCfgGen_Ecu_Extract.arxml` under
`_neogen/neobuild/module/rtegen/neortecfggen/`. Both contain a `SYSTEM` with category `ECU_EXTRACT`. Both
have exactly one `SWC-TO-ECU-MAPPING`. That count is easy to misread. Inside each mapping there is a
collection of component instance references and a reference to the ECU. The numbers below belong to the
**invented** project of note 02.

| Count in one extract | Configured | Generated |
|---|---:|---:|
| Component references in the ECU mapping | 6 | 20 |
| Implementation mapping elements | 5 | 19 |
| Distinct component target paths in implementation mappings | 4 | 19 |

Reconstruct full paths for the prototypes in the two corresponding flat views from note 02. Compare them
as sets with `TARGET-COMPONENT-REF` values under the ECU mapping. The configured set of six matches the
configured view exactly. The generated set of 20 matches its generated view. Set equality is a
stronger test than equal totals. It catches a repeated entry that hides a missing instance.

Now restrict the same lookup to `SWC-TO-IMPL-MAPPING`. In the configured extract, three target paths occur
once and one target occurs twice. That gives 3 + 2 = 5 records but
just four distinct targets. Do the repeated records select competing implementations?

For a repeated target, compare its `CONTEXT-COMPOSITION-REF` and `COMPONENT-IMPLEMENTATION-REF`
across the group. In the example both references stay the same. Grouping by context, target and
implementation therefore yields four distinct combinations. Keep the original five records when checking
other properties. This comparison answers only which implementations the references name.

##### Read the descriptors by target kind

In the example, the configured `config_ecu_flatmap.arxml` contains 22 `FLAT-INSTANCE-DESCRIPTOR` elements. Classify them
by the `DEST` of the target inside `ECU-EXTRACT-REFERENCE-IREF`. Counting all target tags in the file
would mix the two sides of the trace.

| ECU-side target | Descriptors | With an upstream reference |
|---|---:|---:|
| Component prototype | 6 | 6 |
| Variable data prototype | 10 | 10 |
| Parameter data prototype | 5 | 2 |
| Mode declaration group prototype | 1 | 1 |

The component target paths match the same six configured prototypes. Most rows describe something smaller
than a component. The three parameter descriptors without an upstream reference are a useful test of a
reader or script. Keep the ECU-side result available even when the reverse lookup has no answer in this
file.

##### Reconcile two different coverage questions

For the configured extract, intersect the component targets of the implementation mappings with the six
targets placed on the ECU. All four distinct implementation targets are in the placement set. This leaves
two placed targets without a matching implementation target in this file. The same test on the generated
extract leaves one. These differences tell you where to continue reading. They do not prove that the
build lacks three linked functions. A mapping refers to a component instance, a component can contain
several functions, and the input list contains more than one contribution. Keep the unresolved paths with
the name of the file you checked.

#### 3. Worked Example

A build investigation starts with a surprising observation. The generated `NeoRteCfgGen_FlatMap.arxml`
has a named `FLAT-MAP` and zero descriptors. Did all 22 entries disappear?

Check `autosar_files_all.lst` under the RTE generation directory. Both the configured and generated
maps appear there. In `_neolog/neobuild/module/rtegen/neortecfggen/neortecfggen.log`, a `WARN` entry
reports that the inputs already contain a flat-map entry for one component prototype from the OS
scheduling extension. The next `INFO` entry names the map path the generator uses. It matches the
full path of the `FLAT-MAP` in `config_ecu_flatmap.arxml`.

The warning concerns one prototype. The configured file still supplies all 22 of its descriptors.
A viewer that keeps only the last file for each map path can therefore display an empty map.

There is one more contribution. Search the ARXML files in that list for
`ASSOCIATED-RTE-PLUGIN-REF` under `FLAT-INSTANCE-DESCRIPTOR`. In the example, a third file supplies two additional
descriptors under the same map path. Each targets a variable data prototype. The configured file
contains 22 descriptors, the generated file contributes zero and the combined input set contains
24 distinct descriptor paths. [Note 05](05_rte_plugins_in_use.md) shows how to follow such entries
to a plugin.

To test a specific component, take its full path from the configured flat view. Match it first inside the
ECU mapping and then inside the ECU-side component targets of the map. Only after those matches should
you follow the upstream context. This locates a broken reference much more precisely than comparing file
sizes.

For example, consider a small extract with two targets called Left and Right. If the placement list
contains Left twice, a count of two would look correct. Comparing unique paths reveals that Right is
missing. Now suppose that both paths are present but the implementation mapping for Left appears twice.
In that case the placement check passes, and it is the second relation that needs investigation. The same
separation keeps a large extract review manageable.

#### 4. Elsewhere

An exporter could deliver a merged extract instead of several contributions. Check the input list before
assuming either arrangement. The practical invariants are the resolved instance paths and the purpose of
each relation. The number of files, the split between configured and generated contributions and the raw
element counts belong to this particular build.

**Related**
- [System template and ECU extract](../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/01_learning/04_system_template_and_ecu_extract.md)
- [AUTOSAR Methodology and Templates](../../../../02_Software/19_AUTOSAR/02_Methodology-and-Templates/README.md)
- [02 · Top-level composition and flat view](02_top_level_composition_and_flat_view.md)
- [04 · Generated RTE files](04_generated_rte_files.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
