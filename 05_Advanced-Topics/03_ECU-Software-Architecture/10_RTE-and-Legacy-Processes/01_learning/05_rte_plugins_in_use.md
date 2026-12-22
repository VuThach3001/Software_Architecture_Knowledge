---
id: ecu-rte-and-legacy-processes-n-05-rte-plugins-in-use
title: RTE plugins in use
kind: concept
packages: [Rte, NeoConf, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "7.1, 7.2.1, 7.3.4.1" }
  code:
    - { package: Rte, path: "Rte/Rte_Rips" }
    - { package: Rte, path: "Rte/Rte_Rips_SRCom" }
    - { package: Rte, path: "Rte/Rte_Rips_SRCom/rteripssrcom/RteRipsSRComAction.java" }
    - { package: Rte, path: "Rte/Rte_Rips_CSSafety" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_Rte_Rips_Cfg.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_Rte_Rips_EcucValues.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_Rte_Rips_SRCom_Prot_EcucValues_4Rte.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_rte_ecucvalues.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/autosar_files_all.lst" }
    - { package: logs, path: "_neolog/neobuild/module/rtegen/rtegen.log" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte_Lib.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rips" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/objects" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_flatview_swcd.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: RTE plugins in use

### Cue Column
- How can you distinguish an available plugin from a selected one?
- Which evidence connects SRCom to an explicit write?
- Would an implicit read necessarily follow the same path?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  S["Available implementation plugins"] --> A["SRCom"]
  S --> B["CSSafety"]
  A --> C["Configuration selects SRCom"]
  C --> D["RTE read, write and feedback calls"]
  C --> E["Lifecycle calls"]
  B --> F["Inputs and templates present"]
  F -.-> Q["Use on a particular route needs more evidence"]
  classDef rte fill:#ffe4b3
  class S,A,B,C,D,E rte
```
*Both families appear among the inputs. The selected configuration and generated callers establish a concrete use of SRCom.*

An RTE implementation plugin supplies part of the runtime implementation behind an RTE interface. For
example, a generator can delegate work related to buffering or protection. The application still uses the
access defined for the component. To understand the cost or behavior of that access, the integrator may
have to follow it across the boundary between the core RTE and the extension.

SWS_RTE chapter 7 in R19-11 marks its plugin requirements as draft. Section 7.3.4.1 discusses selection
for a data communication graph. That scope is important. Confirming a plugin on one path gives no
guarantee that a second port, or even a different access mechanism on the same ECU, uses it.

A useful investigation answers three questions in order. What does the package supply? What did the
integrator select? Where does the resulting code call the extension?

#### 2. In the Reference Package

##### Identify what ships

Under `Rte/` the common `Rte_Rips` module supplies a BSW description, a header template and support code
including `Rte_Rips_MemCpy.c`. Two more directories contain their own metadata, configuration
descriptions, Java sources and FreeMarker templates.

| Family | Java files | FreeMarker templates | One place to start |
|---|---:|---:|---|
| `Rte_Rips_SRCom` | 21 | 11 | SRCom generator action |
| `Rte_Rips_CSSafety` | 22 | 15 | CSSafety generator action |

Open `Rte_Rips_SRCom/rteripssrcom/RteRipsSRComAction.java` and look for the loop over component
instances. In addition to the main implementation, callbacks and timers, the action processes a
pair of templates once per participating instance. `Rte_Rips_SRCom_SWCI_c.ftl` produces the
instance source and `Rte_Rips_SRCom_SWCI_h.ftl` its header. A template inventory counts that pair
once regardless of how many instances the generator visits.

The CSSafety action also refers to templates, including invocation handlers and IOC needs. To
establish which plugin handles a particular access, follow the configuration and generated callers.

Both families occur in `autosar_files_all.lst` and the RTE generation log. A text search across the log
thus gives two candidates. To tell which candidate answers a specific question, follow the configuration
references.

##### Resolve the selected configuration

Start in `NeoConf/__CONFIG/`. In `config_Rte_Rips_Cfg.arxml`, support is switched on and
`RteRipsPluginConfigurationRef` targets `SRCom`. In `config_Rte_Rips_EcucValues.arxml`, the corresponding
implementation reference selects `BSWIMPL_Rte_Rips_SRCom`. Keep the two links together. One identifies
the chosen configuration and the other names the implementation.

Now examine `config_Rte_Rips_SRCom_Prot_EcucValues_4Rte.arxml`. The capability for explicit read and
write is enabled. The capability for implicit read and write is disabled. This gives you a positive test
and a useful boundary. Look for an explicit access in the RTE source. Investigate an implicit access
separately instead of assuming it follows the same route.

##### Follow the selection back to a port

Start with the two plugin descriptors in [the flat map](03_ecu_extract_and_flat_map.md). For each
one, compare `ASSOCIATED-RTE-PLUGIN-REF` with the configuration target just resolved. Both point
to the selected SRCom configuration.

Now follow each descriptor's ECU-side port context into `config_ecu_flatview_swcd.arxml`.
One matches a provided outer port and the other a required outer port. Look up their
`OUTER-PORT-REF` values on the delegation connectors. Both inner contexts lead to the same component
prototype. This checks the association in the model. To establish what happens when code executes,
follow the generated calls next.

##### Inspect what the generated code requests

| Evidence under `_neogen/neobuild/filegroup/` | What it establishes |
|---|---|
| `src_files/rtegen/Rte.c` | A read, a write and a feedback path call the corresponding `Rte_Rips_SRCom_` functions |
| `src_files/rtegen/Rte_Lib.c` | Startup and shutdown invoke the SRCom lifecycle functions |
| `objects/` | Four SRCom objects cover the main implementation (`Rte_Rips_SRCom.o`), callbacks (`Rte_Rips_SRCom_Cbk.o`), timers (`Rte_Rips_SRCom_Timers.o`) and the component instance that owns both ports |
| `objects/Rte_Rips_MemCpy.o` | The common plugin support supplies this additional object |

In `config_ecu_rte_ecucvalues.arxml`, CSSafety has `RtePluginSupportsInterCoreWithoutTimeout`
set to false. That setting answers a question about one capability. Neither of the two runtime C files
above contains a CSSafety reference. The defensible conclusion is limited to these paths. There is direct
evidence for SRCom here. Establishing a CSSafety call elsewhere would require its own caller or another
resolved implementation path.

##### Decide what a missing file means

Both port paths lead to one prototype, so the instance loop accounts for one additional object in
this build. Match the suffix of that fourth SRCom object to the prototype reached through the two
delegation connectors. Counting the ports separately would predict an extra object.

In this snapshot `src_files/rips` is empty even though all four SRCom objects and the common
support object are present. To determine when and how each object was produced, inspect its
dependency records and compilation command.

The reverse error is also possible. Finding an old object can suggest that a feature is still active
after a configuration change. Require a matching call in the generated path under review and keep the
build identity with your observations.

#### 3. Worked Example

A developer sees the write return hook fire and concludes that SRCom accepted the value. Check the
order in `Rte.c` for the wrapper that delegates the explicit write to SRCom.

```mermaid
sequenceDiagram
  participant A as Caller
  participant R as RTE
  participant P as SRCom
  A->>R: Explicit write
  Note over R: Start hook, then return hook
  R->>P: Request the write
  P-->>R: Write result
  R-->>A: Forward result
  opt Caller later requests feedback
    A->>R: Feedback for the same access
    R->>P: Request feedback
    P-->>R: Feedback result
    R-->>A: Return feedback
  end
```
*The write wrapper reaches both hook sites before calling the plugin. Feedback has its own entry point.*

In this wrapper the return expression calls the plugin. Both hook sites occur before that expression.
A trace at the return hook can therefore precede even the start of the plugin write. To capture the
outcome, observe the plugin result or stop back in the caller after the write returns.

Match the suffix of the `Rte_Write_` operation to the corresponding `Rte_Feedback_` operation.
The feedback wrapper returns the plugin result directly. Its `_Return` hook follows that return
statement and is unreachable. A missing hook hit here tells you nothing about whether feedback
was requested. Trace the wrapper entry and inspect the result at its caller.

Repeat the exercise with an implicit access. The capability setting just examined gives a reason to
follow the generated expansion from scratch. Setting a breakpoint inside the explicit write path could
miss the operation completely.

When recording the result of this experiment, keep the full operation name with the component and the
access mode. A log entry that only says SRCom ran leaves a later reader unable to separate startup from
an actual transfer. A trace at the caller and at the plugin entry can distinguish a skipped call from a
call that ran and returned an error.

#### 4. Elsewhere

A different integration can keep buffering inside the core RTE. An application-facing API name alone will
look much the same in a source review. Compare the selected configuration and the generated
implementation together. To establish presence in a particular executable, add a link-map check. To
establish execution on a particular run, use a trace.

**Related**
- [RTE implementation plugins](../../../../02_Software/19_AUTOSAR/04_RTE/01_learning/07_rte_implementation_plugins.md)
- [AUTOSAR RTE](../../../../02_Software/19_AUTOSAR/04_RTE/README.md)
- [01 · RTE package tour](01_rte_package_tour.md)
- [04 · Generated RTE files](04_generated_rte_files.md)
- [12 · BSW scheduler headers](12_bsw_scheduler_headers.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
