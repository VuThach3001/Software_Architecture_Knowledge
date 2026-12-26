---
id: open-toolchain-ecu-platform-n-04-rte-alternatives
title: RTE alternatives
kind: concept
packages: [Rte, NeoOs, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "3.1.1, 3.4.2, 4.2.2.6, 4.2.9.4, 4.3.1.5, 4.3.4.1, 5.1.2.1, 5.2.6, 5.3.3, 5.6.4, 5.6.10" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/RtegenOptions.txt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/rtegen/autosar_files_all.lst" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen" }
status: reviewed
---

# Cornell Notes

## Topic: RTE alternatives

### Cue Column
- What are the three jobs of an RTE that you must keep, however you build it?
- When is an RTE written by hand enough, and what makes it fail?
- Which AUTOSAR features should an own generator leave out at first?
- Can a component delivered as object code move to another RTE generator?
- How long can a value wait in an RTE buffer before the reader sees it?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  D["Description<br/>ports, runnables, periods"] --> G{"Who writes<br/>the glue?"}
  G --> H["You, by hand"]
  G --> O["A small own generator"]
  G --> V["A commercial generator"]
  H --> R["Header per component<br/>buffers<br/>task bodies"]
  O --> R
  V --> R
  classDef rte fill:#ffe4b3,color:#4a3000
  class G,H,O,V,R rte
```
*Three ways lead to the same three outputs. The component does not notice the difference, as long as its header keeps the API names.*

The RTE connects software components with each other, with basic software and with the OS. Seen from a
component it is only a header file with functions such as `Rte_Read_<port>_<data>` and
`Rte_Write_<port>_<data>` (SWS_RTE 5.6.4, 5.6.10). The standard places the mapping from the API name to
the real implementation into this *application header* (5.2.6, 5.3.3). So a macro, an inline function or a call
into another file are all allowed.

An RTE has three jobs:

1. **Names.** Give each component its own header, so that it compiles without knowing its partners
   (contract phase, 3.1.1).
2. **Data.** Own the buffers between components, and protect them if two tasks or cores use them.
3. **Calls.** Write the task bodies that call the runnables in the right order (generation phase, 3.4.2, 4.2.2.6).

As of December 2026 no maintained open RTE generator with full AUTOSAR coverage was found for this note.
The development version of the Python package `autosar` writes an RTE *type header*. Its README calls this part
early and probably not very useful yet, and plans an RTE generator for a later version. An open platform
therefore writes its RTE by hand at first, and then generates it from an own
description.

#### 2. In the Reference Package

ETAS RTA-RTE reads 577 input files and writes 99 C files and 2,685 headers in about 49 seconds ([RTE generator run](../../../05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation/01_learning/02_rte_generator_run.md)).
The size is one reason to generate. The other is the number of features behind it:

| Feature in use | First own generator? | If you leave it out |
|---|---|---|
| Header, buffers and task bodies | **Yes** | Nothing works |
| Explicit read and write | **Yes** | – |
| Implicit access: a runnable sees one stable copy while it runs (4.3.1.5) | Later | A slow task can see a value change in the middle of its run |
| Client-server call | Direct function call only | No call across cores or tasks |
| Communication between cores through the OS (4.3.4.1) | Later | Keep partners on one core |
| Measurement support file for the A2L (4.2.9.4) | Later | Take addresses from the ELF file ([note 06](06_calibration_toolchain_alternatives.md)) |
| `SchM_` headers for basic software | Small subset | Write exclusive areas by hand |
| Plug-ins, variants, trace hooks | No | – |

##### Change the generator, keep the components

Source code is the easy case. AUTOSAR requires all operating modes of an RTE generator to be compatible at
source level. A component delivered as **object code** is different. It was compiled against a contract
header, and it fits another vendor's RTE only if both were generated in *compatibility mode*. The
compiler must be the same as well (5.1.2.1).

##### What does not go through the RTE

Part of the application code in the package is older than AUTOSAR. It exchanges data through global messages,
and a build step creates the copies per task ([Message based data exchange](../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/07_message_based_data_exchange.md)).
A new RTE generator does not cover this path. Whoever ports such code must turn the messages into ports, or
build that copy mechanism again.

##### From hand-written to generated

Write the first version by hand for two components. Then compare the files. Everything that differs only by
a name belongs into a template, and everything that differs by a decision belongs into the description. The
minimum description holds four lists: components with their runnables, ports with type and initial value,
connections, and the map from runnable to task with its position.

A generator must also *check*. Four checks find most mistakes: each receiver has exactly one sender, the
types on both ends are equal, each runnable is mapped once, and both ends of a connection run on one core
as long as you support only one.

#### 3. Worked Example

**How long does a value wait in the buffer?** In the skeleton of [note 07](07_minimal_skeleton.md) a 10 ms task
(offset 0) writes a lamp request into an RTE buffer. A 20 ms task (offset 5 ms) reads it and drives the pin.

| Time | 40 | 45 | 50 | 60 | 65 |
|---|---|---|---|---|---|
| 10 ms task writes | 0 | | **1** | 1 | |
| 20 ms task reads | | 0 | | | **1** |

- The request changes at 50 ms and reaches the pin at 65 ms: a delay of **15 ms**.
- Had it changed at 60 ms, the delay would be 65 − 60 = **5 ms**. With these offsets no other delay is
  possible.
- Every value that is read is 5 ms old, because the last write is always 5 ms before the read.
- Two writes happen per read, so every second value is never seen. For a lamp this is fine. For a counter
  or an event it is a loss, and a queue is needed instead of a buffer.

Now set the offset of the reader to 1 ms. The delays become 1 ms and 11 ms. No component changed, and no
buffer changed. The task mapping is part of the function, which is why it belongs into the description and
into the review.

#### 4. Elsewhere

| Alternative | How data moves | Difference from an RTE |
|---|---|---|
| Zephyr `zbus` | Named channels hold one message. Threads publish, read or are notified | Components know the channel and call the kernel's API. There is no header per component |
| Eclipse OpenBSW | C++ classes and interfaces | Another architecture. AUTOSAR components do not fit without a wrapper |
| Commercial stacks, for example Vector | RTE and basic software configured in one tool | Full features, licence, tied to that stack |

**Related**
- [03 · OS alternatives](03_os_alternatives.md)
- [RTE role and generation phases](../../../02_Software/19_AUTOSAR/04_RTE/01_learning/01_rte_role_and_generation_phases.md)
- [Implicit and explicit communication](../../../02_Software/19_AUTOSAR/04_RTE/01_learning/03_implicit_and_explicit_communication.md)
- [Task mapping of runnables](../../../02_Software/19_AUTOSAR/04_RTE/01_learning/04_task_mapping_of_runnables.md)
- [Sources and tool states](../03_resources/links.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
