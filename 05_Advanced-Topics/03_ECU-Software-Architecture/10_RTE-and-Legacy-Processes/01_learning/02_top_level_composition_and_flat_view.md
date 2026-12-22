---
id: ecu-rte-and-legacy-processes-n-02-top-level-composition-and-flat-view
title: Top-level composition and flat view
kind: concept
packages: [NeoConf, generated_intermediates, configuration_output]
sources:
  spec:
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "3.3.2, 3.3.3" }
    - { release: R19-11, document: EXP_VFB, section: "3.4, 3.5" }
    - { release: R19-11, document: TPS_SystemTemplate, section: "12.2, 12.2.1" }
  code:
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_toplvlcomposition_swcd.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_flatview_swcd.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/neortecfggen/NeoRteCfgGen_FlatView_swcd.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/autosar_files_all.lst" }
    - { package: configuration_output, path: "_neoout/neodaswcpt_toplevelcomposition_SWCD.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Top-level composition and flat view

### Cue Column
- Why does a port name alone leave the endpoint ambiguous?
- How do assembly and delegation connectors differ?
- Where do the providers of the generated connectors live?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  subgraph C["Configured ECU flat view"]
    P["Provider prototype"]
    R["Requester prototype"]
  end
  subgraph G["Generated flat view"]
    A["Assembly connector"]
    B["Assembly connector"]
    Q["Requester prototype"]
  end
  A -->|provider| P
  A -->|requester| Q
  B -->|provider| P
  B -->|requester| R
  classDef app fill:#cfe8ff
  class P,R,Q app
```
*Two patterns from the generated file. The arrows follow model references, and a connector can identify both endpoints in a different file.*

A component type describes a reusable design. A prototype gives that design a particular place in a
composition. Imagine two temperature sensors built from the same type. Each offers a port called
`Reading`. To connect the cooler inlet to a controller, you need both the port and the identity of the
inlet sensor. The type and port alone leave two candidates.

An assembly connector pairs endpoints inside a composition. A delegation connector reaches between an
outer port and an inner endpoint. In a hierarchical design, finding the final consumer can take several
steps through boundaries. An ECU flat view brings instances to a common level so that an integrator can
work with the endpoints on this ECU. Even a flat view can have ports on its outer boundary.

The configured and generated ECU flat views in the reference package declare prototypes under the
same composition path in two different files. Follow the full reference path to resolve a connector
whose endpoint lives in the other file.

#### 2. In the Reference Package

##### Identify which view you opened

Start with the three entries in `_neogen/neobuild/module/rtegen/autosar_files_all.lst` below. The first
two live under `NeoConf/__CONFIG/`. The third comes from `neortecfggen/` beside the input list. Each file
contains one `COMPOSITION-SW-COMPONENT-TYPE`. Count its child prototypes and connectors separately.

| File | Prototypes | Assembly | Delegation |
|---|---:|---:|---:|
| `config_toplvlcomposition_swcd.arxml` | 63 | 200 | 0 |
| `config_ecu_flatview_swcd.arxml` | 91 | 292 | 3 |
| `NeoRteCfgGen_FlatView_swcd.arxml` | 1,077 | 817 | 0 |

These are counts of XML elements in individual files. For example, 19 top-level assembly connectors and
33 configured flat-view assembly connectors carry a direct `VARIATION-POINT`. Keep those conditions with
a connection when deciding whether it applies to a particular build. A count of all connector elements
alone cannot tell you how many paths execute.

Group the prototypes by the `DEST` attribute of each `TYPE-TREF`. The configured flat view has 28
more prototypes than the top-level file. It has 19 more application prototypes (35 versus 16) and
nine more complex-driver prototypes (22 versus 13). Both files have 22 service and 12 ECU-abstraction
prototypes. Use the flat map to match individual instances between views.

##### Resolve one connection

1. Read the connector’s `PROVIDER-IREF`. Its `CONTEXT-COMPONENT-REF` selects a prototype. Its `TARGET-P-PORT-REF` selects the provided port.
2. Follow the context to the prototype and its type reference. Use the type to check which port the connector names.
3. Repeat on the `REQUESTER-IREF` side with `TARGET-R-PORT-REF`. Keep the two contexts separate even when their port names look alike.
4. For a delegation connector, inspect the outer port as well. In the configured flat view two outer references point to required ports and one points to a provided port.

A useful check is to build an index of full prototype paths from the named ARXML ancestors and the
prototype’s short name. Compare each endpoint context with this index. All 292 provider contexts and all
292 requester contexts of the configured assembly connectors resolve within that file. This gives a
simple test case before attempting the generated view.

##### Keep the surrounding composition in the lookup

The top-level file gives a useful test of a viewer that loads one file at a time. Start with
`config_toplvlcomposition_swcd.arxml`. For each of its 200 assembly connectors, look up the full
provider and requester context paths. Add the other inputs from `autosar_files_all.lst` one at a time.

| Prototype declarations loaded so far | Provider contexts still missing | Requester contexts still missing |
|---|---:|---:|
| Top-level file alone | 1 | 17 |
| Add the configured ECU flat view | 0 | 16 |
| Add `_neoout/neodaswcpt_toplevelcomposition_SWCD.arxml` | 0 | 0 |

The last file contributes to the same top-level composition path. Its ten referenced prototypes
are themselves instances of compositions. Several connectors can address one prototype, so a report
of 16 unresolved requester references calls for ten distinct path lookups here. Resolving a context
still leaves the port and its interface to check.

#### 3. Worked Example

Suppose a viewer reports 817 missing providers when it loads the generated flat view. That file contains
1,077 application prototypes. It is tempting to conclude that generation lost a group of components.

Compare the full paths of the two flat-view composition types. They match. The two files contribute
disjoint sets of prototypes to that path, so a viewer that replaces the first contribution with the
second will lose valid endpoints. Index both sets together, keeping the source file for each of the
1,168 distinct prototype paths.

Repeat the lookup. All 817 provider contexts match
paths there. On the requester side, 810 match the generated view and seven match the configured view.
Those seven connectors have both contexts outside the file that stores the connector. The provider total
and requester total now agree.

This checks the component part of each endpoint. A full connection check still has to resolve the ports,
compare their interfaces and evaluate applicable variation points. If a viewer continues to flag a port,
keep the resolved context and inspect the port target next.

#### 4. Elsewhere

A tool that exports a single self-contained model may hide this file boundary. A tool that displays
several partial contributions together may also make them look like one tree. The same test works in
either case. Record the full path of each endpoint and the source of its declaration before comparing two
exports.

**Related**
- [Compositions and connectors](../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/01_learning/08_compositions_and_connectors.md)
- [AUTOSAR Software Components and VFB](../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/README.md)
- [03 · ECU extract and flat map](03_ecu_extract_and_flat_map.md)
- [09 · Processes wrapped as runnables](09_processes_wrapped_as_runnables.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
