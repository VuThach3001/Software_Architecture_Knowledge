---
id: ecu-rte-and-legacy-processes-n-07-message-based-data-exchange
title: Message-based data exchange
kind: flow
packages: [NeoOs, NeoCoEng, NeoAirMod, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: EXP_VFB, section: "4.3" }
    - { release: R19-11, document: SWS_RTE, section: "4.3.1" }
  code:
    - { package: NeoOs, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml" }
    - { package: NeoCoEng, path: "NeoCoEng/NeoCoEng_StAdpr" }
    - { package: NeoAirMod, path: "NeoAirMod/NeoEGRClgLP_Mon" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/neomsgcp/neoegrclglp_msg.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/neomsgcp/neomsgcp_copy.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C2_Q1_10ms.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C0_Q1_100ms.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/data/neomsgcp/neomsgcp_adaptrefs.txt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/build/opt/msgcopy.opt" }
    - { package: logs, path: "_neolog/neobuild/module/build/msgcopy.log" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C0_Q1_20ms.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C0_Q1_50ms.c" }
    - { package: NeoCoEng, path: "NeoCoEng/NeoCoEng_StAdpr/neocoeng_stadpr.c" }
status: draft
---

# Cornell Notes

## Topic: Message-based data exchange

### Cue Column
- Can a later function change the writer copy before the send step?
- When does the reader sample a message relative to its calculation?
- How can the debugger show 41 while the monitor still reads 40?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant A as Producer task
  participant W as Writer copy
  participant B as Shared value
  participant R as Reader copy
  participant Z as Consumer task
  A->>W: Update the local value
  W->>B: Publish at the send step
  Note over B,R: Relative timing determines which value is sampled
  B->>R: Sample at the receive step
  R->>Z: Supply the input for the calculation
```
*This example places the send before the receive. If the receiver samples first, it can still see the previous publication.*

A message can carry the latest value of a quantity. A sender updates it and a receiver samples it at an
appropriate point in its own work. If the sender publishes three values before the next sample, that
sample alone cannot reconstruct the first two. A requirement to process every update would change the
design.

Sender-receiver communication in AUTOSAR provides a useful comparison. The port describes what is
exchanged. A developer still needs to know when data becomes visible and whether multiple updates are
retained. The legacy example below answers those questions by following ordinary variable accesses
through generated copies and a link step.

#### 2. In the Reference Package

```mermaid
flowchart TB
  subgraph Build["Build evidence"]
    H["Message header"] -->|declaration| C["Compiled process"]
    F["Adaptation records"] --> E["Reference editor"]
    C --> E
  end
  subgraph Execution["Storage used by the two processes"]
    A["Writer copy · C8_2"] -->|send| B["Base value"]
    B -->|receive| D["Reader copy · C3_0"]
  end
  E -.->|writer reference| A
  E -.->|reader reference| D
```
*The dotted arrows represent build-time choices of storage. The solid arrows inside the lower group represent transfers of values.*

##### Follow one variable through the build

Take `NeoCoEng_tiNormal`. The C source of `NeoCoEng_StAdpr` writes it. The private header of
`NeoEGRClgLP_Mon` uses it in the monitor calculation. The generated header
`includes/neomsgcp/neoegrclglp_msg.h` under `_neogen/neobuild/filegroup` declares an external unsigned
32-bit object under the base name. A debugger can display that object, but will it show the same value
that the monitor reads?

Check `_neogen/neobuild/module/data/neomsgcp/neomsgcp_adaptrefs.txt`. Search for the function and the
exact variable together. The same base name has different targets in different functions. In this build
the records give the following pair.

| Function | Suffix on the selected copy | Role here |
|---|---|---|
| `NeoCoEng_StAdpr_Proc` | `__C8_2` | Writes the new value |
| `NeoEGRClgLP_Mon_Proc` | `__C3_0` | Reads the sampled value |

The build options in `module/build/opt/msgcopy.opt` point to the adaptation records. The corresponding
`msgcopy.log` identifies `gvared`, the tool that edits variable references in the relocatable image. This
explains why searching the original C for a copy suffix can fail even when the build selects that copy.
See the [three-step link](../../06_Compiler-and-Linker/01_learning/09_three_step_link.md) for the
surrounding link stages.

##### Follow the value during execution

Read `src_files/neomsgcp/neomsgcp_copy.c` together with the task sources under `src_files/rtegen`. The
writer and reader use these steps in their respective task bodies.

1. `NeoTask_C2_Q1_10ms` calls its receive routine before the writer process. The receive code loads the writer copy from the base object.
2. The writer process runs. Its adaptation record directs accesses to the writer copy.
3. The same task then calls the adapter's restart process. When its guards allow, that process can call a helper that writes the same copy.
4. The send routine transfers the current writer copy to the base object.
5. In `NeoTask_C0_Q1_100ms`, the receive routine loads the reader copy from the base object before the monitor process runs.

The two tasks have independent execution timelines. The order of steps within a task follows its C file.
Step 5 can fall on either side of step 4 for a particular publication. Determining the observed order on
a running ECU requires timing evidence.

There are two more copies of this variable in the receive code. The 20 ms task on core 0 loads `__C5_0`
and the 50 ms task on that core loads `__C4_0`. Use the actual assignments to identify the task behind
each suffix. For instance, the `3` in `__C3_0` would be a poor guess for the monitor's core number.

##### Find the last write before publication

In `neocoeng_stadpr.c`, follow the restart path into its helper. Match the cyclic function, the
restart function and the helper separately in the adaptation records. All three select `__C8_2` for
this variable. To see which assignments can execute, check both the compile-time selection and the
runtime branch in the adapter.

| Observation | What it establishes |
|---|---|
| Cyclic process returns | The copy holds a candidate for publication |
| Restart path reaches the helper assignment | The helper writes that copy again, possibly with the same value |
| Send step reads the copy | This is the value the task publishes to the base |

A watch that stops only when the value changes can miss a repeated assignment. Trace the
assignment sites as well as the send if you need to identify the last writer.

#### 3. Worked Example

Imagine the base holds 40 when the 100 ms receiver samples it. The writer task then publishes 41 before the
monitor reaches its calculation. Assuming no intervening write to the reader copy, the monitor still sees
40. A watch on the base now shows 41. Both observations are consistent.

To test this explanation, capture the base and reader copy at the receive step and again at the
calculation. If the values have already diverged at the first observation, check where the debugger
stopped relative to the assignment. If the base never changes, move back to the writer copy and its send
step.

Now change just one detail. Let the writer update its local copy to 42 but stop it before the send
routine. If the receiver samples during that interval, the base can still hold 41 and the monitor can
legitimately read 41. The writer has already computed a new result without publishing it. In this example
the delay arises on the producer side. In the previous one, the reader had already sampled when
publication occurred.

To separate the two cases, place one observation immediately after the writer calculation and another
immediately after its send. Compare both with the receiver’s sampling time on a common time base. Record
the values as well as the timestamps. Seeing the same number in two snapshots cannot tell you whether the
sender published identical results twice or skipped a publication.

#### 4. Elsewhere

An event counter or a queue may be a better fit when every occurrence matters. For a sampled quantity,
specify the acceptable age of the value and the sampling point. The nominal period ratio alone cannot
guarantee either one. In a port-based design, investigate the configured communication semantics and
generated accessors before applying this example to another signal.

**Related**
- [Implicit and explicit communication](../../../../02_Software/19_AUTOSAR/04_RTE/01_learning/03_implicit_and_explicit_communication.md)
- [AUTOSAR RTE](../../../../02_Software/19_AUTOSAR/04_RTE/README.md)
- [06 · Process concept](06_process_concept.md)
- [08 · Export and import declarations](08_export_import_declarations.md)
- [11 · Cross-core communication](11_cross_core_communication.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
