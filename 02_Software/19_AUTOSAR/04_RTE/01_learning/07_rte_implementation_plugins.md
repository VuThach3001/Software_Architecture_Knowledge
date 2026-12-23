---
id: ar-rte-n-07-rte-implementation-plugins
title: RTE implementation plugins
kind: concept
packages: [Rte, NeoConf, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SRS_RTE, section: "4.1.15" }
    - { release: R19-11, document: SWS_RTE, section: "7.1, 7.1.1, 7.2.1, 7.2.4.11, 7.3.2, 7.3.4.1" }
  code:
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_Rte_Rips_Cfg.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_Rte_Rips_EcucValues.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_Rte_Rips_SRCom_Prot_EcucValues_4Rte.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte_Lib.c" }
status: reviewed
---

# Cornell Notes

## Topic: RTE implementation plugins

### Cue Column
- Which work can an RTE implementation plugin take over?
- Why does the communication graph matter when choosing a plugin?
- How would you distinguish a selected access path from a startup call?
- Which timestamps describe the actual protection interval?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["Component calls its RTE API"] --> C["Core RTE"]
  subgraph E["Integrated RTE"]
    C -->|graph A| P["Plugin implementation"]
    C -->|graph B| B["Core implementation"]
  end
  D["Graph A assignment"] -.-> P
  classDef app fill:#cfe8ff
  classDef rte fill:#ffe4b3
  class A app
  class C,P,B rte
```
*Two communication graphs can have different implementations. The dashed line shows a configuration choice made before execution.*

Two receivers read the same speed value in different tasks. A publisher in a third task can update speed
while a receiver is running. How many copies of speed must the ECU keep? The port connection alone cannot
answer that question. An integrator also needs to know when these tasks can interrupt each other and what
each receiver expects to observe.

##### Why the RTE can have an extension

Imagine that two tasks run in mutually exclusive operating modes. A generator that sees only their
priorities might plan for overlapping accesses. A tool that also understands the mode constraints could
rule out some of those overlaps. It might then use fewer buffers or protect a shorter section of code.
The argument depends on the mode constraints holding in every relevant execution, including a mode
change.

An RTE implementation plugin lets specialized tooling contribute to the generated implementation. The
tooling runs during integration and can supply code that executes on the ECU. The core RTE and the plugin
together implement the RTE layer. The component still uses the interface it obtained during the contract
phase. A component developer therefore has no reason to introduce a separate application port just to
reach the plugin.

SRS_RTE 4.1.15 lists several areas where this division of work can help. Explicit communication, implicit
communication and exclusive areas have separate requirements. For example, an explicit operation can
require protection while the current value is being copied. For an implicit read, the implementation may
need to fill a buffer before the runnable uses it and keep that value stable throughout the invocation.
Support for one kind of access does not imply support for the other.

##### Determine who handles a particular value

Consider a sender with two receivers. Start with one data element and follow its connected uses. This
identifies the communication graph to investigate. The system can contain many such graphs, even for one
component. The component name alone is too broad a key for choosing an implementation.

For the responsibility being assigned, keep the accesses to one graph together. `SRS_Rte_00304` allows
different graphs to use different plugins or the core implementation. Arbitrarily choosing a different
buffering policy for a second reader of the same graph could leave it reading storage that the writer
never updates.

In the R19-11 design, SWS_RTE 7.3.4.1 connects a data instance to plugin properties through a flat
instance descriptor. Follow the instance reference to establish which use of a variable is involved.
Follow the associated plugin reference to identify the properties that apply. An installed plugin can
support many operations while the selected graph uses only one of them.

| Evidence | Question it answers |
|---|---|
| Component access description | Which operation must the application be able to use? |
| Instance descriptor and plugin properties | Which graph is assigned and which capabilities are available? |
| Generated access path | How does the integrated RTE implement this operation? |
| Runtime observation | Was the path taken during this execution? |

##### Check integration at two different times

At generation time, the core generator checks the part of the implementation it owns. The plugin provider
must check the assumptions behind the delegated work. Under `SRS_Rte_00305` a successful check of the
core alone leaves the plugin's assumptions to be verified. For the mode example, a meaningful review
would include task activation during transitions.

At startup, `SWS_Rte_80052` places the participating plugins' RTE start calls after variable
initialization and before runnable execution in the start sequence. A startup breakpoint answers a
lifecycle question. A separate breakpoint on the relevant access answers a communication question.

> [!NOTE]
> R19-11 marks the implementation plugin requirements in SWS_RTE chapter 7 as draft. Keep that qualification with this release when comparing generators.

#### 2. In the Reference Package

In `NeoConf/__CONFIG`, follow the plugin configuration reference in `config_Rte_Rips_Cfg.arxml` to SRCom.
The implementation reference in `config_Rte_Rips_EcucValues.arxml` identifies `BSWIMPL_Rte_Rips_SRCom`.
The capability settings in `config_Rte_Rips_SRCom_Prot_EcucValues_4Rte.arxml` say for each kind of access, explicit
or implicit read and write, whether the plugin supports it.

Under `_neogen/neobuild/filegroup/src_files/rtegen`, compare the SRCom start call in `Rte_Lib.c` with the
write path in `Rte.c`. The latter returns the plugin write result to its caller. A separate operation
requests feedback. Reaching the write alone cannot establish that the caller subsequently requested
feedback.

#### 3. Worked Example

Suppose a trace of a protected read records the following times in microseconds on the same clock. The
tracing hook starts at 10, protection begins at 12, protection ends at 15 and the return hook finishes at
19.

The observed interval between the outer timestamps is nine microseconds. The protected interval is three
microseconds. SWS_RTE 7.3.2 places the protection operations closer to the data access than the
surrounding VFB tracing hooks. Charging all nine microseconds to protection would triple the measured
duration. The timestamps also leave six microseconds outside that interval. More observations would be
needed to divide them between tracing and other work.

#### 4. Elsewhere

A generator can implement a second graph entirely in the core RTE. To compare the two choices, hold the
task schedule, data size and required consistency fixed. Compare buffer space and execution time at the
same observation points. Recheck the assumptions if a later deployment moves either endpoint to a
different task.

**Related**
- [01 · RTE role and generation phases](01_rte_role_and_generation_phases.md)
- [02 · RTE API](02_rte_api.md)
- [Reference package · RTE plugins in use](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/05_rte_plugins_in_use.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
