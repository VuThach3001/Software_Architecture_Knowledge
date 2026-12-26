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
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/autosar_files_all.lst" }
    - { package: logs, path: "_neolog/neobuild/module/rtegen/rtegen.log" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte_Lib.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/objects" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_flatview_swcd.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: RTE plugins in use

### Cue Column
- How can you distinguish an available plugin from a selected one?
- Which evidence connects a plugin to an explicit write?
- Would an implicit read necessarily follow the same path?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  S["Available implementation plugins"] --> A["SRCom"]
  S --> B["CSSafety"]
  A --> C["Does the configuration select it?"]
  B --> C
  C -->|yes| D["Find its read, write and feedback calls"]
  C -->|yes| E["Find its lifecycle calls"]
  C -->|no| F["Only inputs and templates are present"]
  classDef rte fill:#ffe4b3
  class S,A,B,C,D,E rte
```
*Both families are available. The selected configuration and the generated callers show which one a particular access uses.*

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

| Family | Contents | One place to start |
|---|---|---|
| `Rte_Rips_SRCom` | Java sources and FreeMarker templates for sender-receiver communication | SRCom generator action |
| `Rte_Rips_CSSafety` | Java sources and FreeMarker templates for client-server communication | CSSafety generator action |

Open `Rte_Rips_SRCom/rteripssrcom/RteRipsSRComAction.java` and look for the loop over component
instances. In addition to the main implementation, callbacks and timers, the action processes a
pair of templates once per participating instance. `Rte_Rips_SRCom_SWCI_c.ftl` produces the
instance source and `Rte_Rips_SRCom_SWCI_h.ftl` its header. A template inventory counts that pair
once regardless of how many instances the generator visits.

The CSSafety action also refers to templates, including invocation handlers and IOC needs. To
establish which plugin handles a particular access, follow the configuration and generated callers.

A family can occur in `autosar_files_all.lst` and in the RTE generation log only because it was read as an
input. To tell which candidate answers a specific question, follow the configuration references.

##### Resolve the selected configuration

Start in `NeoConf/__CONFIG/`. In `config_Rte_Rips_Cfg.arxml`, read whether plugin support is configured and
where `RteRipsPluginConfigurationRef` points. In `config_Rte_Rips_EcucValues.arxml`, read the corresponding
implementation reference. Keep the two links together. One identifies the chosen configuration and the
other names the implementation.

A plugin also declares its capabilities, for example whether it supports explicit or implicit read and
write. Read them in the configuration values of the plugin. They tell you which kind of access to look for
in the RTE source. Investigate the other kind separately instead of assuming that it follows the same route.
The selection and the capabilities of a build are project settings and are left out here.

##### Follow the selection back to a port

Take a plugin descriptor in [the flat map](03_ecu_extract_and_flat_map.md). Compare its
`ASSOCIATED-RTE-PLUGIN-REF` with the configuration target just resolved.

Now follow the descriptor's ECU-side port context into `config_ecu_flatview_swcd.arxml`.
It can lead to an outer port of the composition. Look up the `OUTER-PORT-REF` value on the delegation
connectors. The inner context leads to the component prototype behind the port. This checks the association
in the model. To establish what happens when code executes, follow the generated calls next.

##### Inspect what the generated code requests

| Evidence under `_neogen/neobuild/filegroup/` | What it establishes |
|---|---|
| `src_files/rtegen/Rte.c` | Whether a read, a write or a feedback path calls a function named `Rte_Rips_<Plugin>_…` |
| `src_files/rtegen/Rte_Lib.c` | Whether startup and shutdown invoke the lifecycle functions of the plugin |
| `objects/` | Which plugin parts were compiled: main implementation, callbacks, timers and one part per component instance |
| `objects/Rte_Rips_MemCpy.o` | Whether the common plugin support was compiled |

A conclusion is limited to the paths that you checked. A call in one path is direct evidence for this path.
For another access you need its own caller or another resolved implementation path.

##### Decide what an object file means

The generator action writes one source and one header per participating component instance. An invented
example: two ports of the plugin lead to the same prototype. The instance loop then adds one object, and
together with the main implementation, callbacks and timers there are 3 + 1 = 4 plugin objects. Counting the
ports separately would predict five.

A missing source file proves little, because a build step can remove or move it after compilation. To
determine when and how an object was produced, inspect its dependency records and compilation command.

The reverse error is also possible. Finding an old object can suggest that a feature is still active
after a configuration change. Require a matching call in the generated path under review and keep the
build identity with your observations.

#### 3. Worked Example

An invented example: a project has selected a plugin for explicit writes. A developer sees the write return
hook fire and concludes that the plugin accepted the value. Check the order in `Rte.c`, in the wrapper that
delegates the write.

```mermaid
sequenceDiagram
  participant A as Caller
  participant R as RTE
  participant P as Plugin
  A->>R: Explicit write
  Note over R: Where are the start and return hooks?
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
*A write and its feedback are two entry points. The position of the hooks relative to the plugin call decides what a trace at a hook means.*

A hook is a call at a fixed place in the wrapper. If the return hook stands before the plugin call, a trace
at this hook can precede even the start of the plugin write. If it stands after the call, the write request
has returned. So read the generated wrapper first. To capture the outcome in both cases, observe the plugin
result or stop back in the caller after the write returns.

Match the suffix of the `Rte_Write_` operation to the corresponding `Rte_Feedback_` operation.
It has its own wrapper with its own hooks. Trace the wrapper entry and inspect the result at its caller. This
works without any assumption about the hooks.

Repeat the exercise with an implicit access and follow the generated expansion from scratch. Setting a
breakpoint inside the explicit write path could miss the operation completely.

When recording the result of this experiment, keep the full operation name with the component and the
access mode. A log entry that only says that the plugin ran leaves a later reader unable to separate startup from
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
