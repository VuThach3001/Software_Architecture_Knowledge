---
id: ar-software-components-and-vfb-n-10-inter-runnable-variables-and-exclusive-areas
title: Inter-runnable variables and exclusive areas
kind: concept
packages: [NeoESC, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: EXP_VFB, section: "3.8.2" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "7.4, 7.4.1, 7.4.2" }
    - { release: R19-11, document: SWS_RTE, section: "4.2.6.5, 4.2.6.6, 5.6.23, 5.6.24, 5.6.26, 5.6.27, 5.6.28, 5.6.29" }
  code:
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml" }
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_neoesc_stack.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte.c" }
status: draft
---

# Cornell Notes

## Topic: Inter-runnable variables and exclusive areas

### Cue Column
- Which runnables can share an inter-runnable variable?
- When does an implicit write become visible to another runnable?
- How can two valid reads produce a mismatched pair?
- What must an exclusive area protect?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  subgraph S["One component instance"]
    A["Acquire"] -->|writes| V["Inter-runnable variable · Sample"]
    V -->|reads| B["Evaluate"]
    C["Update sample and timestamp"] -->|enters| E["Exclusive area · Pair"]
    D["Copy sample and timestamp"] -->|enters| E
  end
  classDef app fill:#cfe8ff,color:#142d46
  classDef rte fill:#ffe4b3,color:#442b00
  class A,B,C,D app
  class V,E rte
```
*Acquire and Evaluate exchange a value. The two operations on the sample and timestamp use the same exclusive area.*

Suppose one runnable acquires a temperature and another decides when to switch on a fan. Both belong to
the same component instance. A single temperature value may be enough for the decision. Now add a
requirement to reject old measurements. The decision needs the temperature **and the time that particular
sample was acquired**. Reading two individually valid numbers can still give the wrong answer.

##### Describe the value inside the component

An **inter-runnable variable** (IRV) lets runnables within one component instance exchange data. The
internal behavior owns a `VariableDataPrototype` in the role `implicitInterRunnableVariable` or
`explicitInterRunnableVariable`. The role tells the RTE how updates should become visible.

Follow `writtenLocalVariable` on a producer and `readLocalVariable` on a consumer. These accesses use a
local variable reference to identify their target. Check that they resolve to the same prototype. If the
runnables belong to different instances, even of the same component type, describe their communication
through ports.

Before studying the steady state, ask which runnable can run first. The model may supply an initial
value. Without one, a read before the first write has undefined behavior under `TPS_SWCT_01522`. For the
fan example, an explicit initial state indicating that no valid sample exists can prevent a startup
decision based on an assumed zero.

##### Choose when an update should be visible

| Question | Implicit IRV | Explicit IRV |
|---|---|---|
| Which APIs read and write it? | `Rte_IrvIRead`, `Rte_IrvIWrite` | `Rte_IrvRead`, `Rte_IrvWrite` |
| Can another runnable change what I read during this invocation? | No | Yes, between accesses |
| Which writes can another runnable observe? | The last value once the writer finishes | Individual completed writes |

An implicit IRV gives the runnable the behavior of a working copy. A reader can use the same sample
throughout one computation even if another runnable finishes an update halfway through. The generator can
arrange storage in different ways while preserving this behavior.

There is an important exception to the shorthand that implicit reads always give the same answer. If this
**same invocation** has both read and write access, it sees its own write immediately on the next read.
Suppose it reads 40, writes 41 and reads again. It sees 41. If it then writes 42 and returns, other
runnables get one update to 42. A reader already using its own implicit snapshot can finish with the
earlier value. Publication depends on the writer finishing. A category 2 runnable that loops forever
never reaches this write-back step.

An explicit IRV gives access to the current value at each call. The RTE maintains consistency for that
access. A writer can legitimately update the value between two calls from a single reader. Saving the
result of the first call in a local variable is useful when several calculations must use exactly that
observation.

##### Protect related operations

An **exclusive area** names a region in which conflicting work must stay apart. An application can
describe the entire runnable as running inside the area using `runsInsideExclusiveArea`. The RTE then
ensures that other work protected by that area cannot overlap it.

With `canEnterExclusiveArea`, a runnable can explicitly enter and leave the area using `Rte_Enter` and
`Rte_Exit`. For the temperature example, one runnable could copy the sample and timestamp under
protection, then perform the age check after leaving. The writer must also protect its complete update
with the same area. Every path out of the protected region needs a matching exit. Keep wait points
outside the area.

The area specifies the consistency requirement. The integration determines how to satisfy it. A suitable
execution order may already prevent overlap. Other configurations can require an OS resource or interrupt
protection. Inspect the generated implementation before estimating the cost.

#### 2. In the Reference Package

The `NeoESC_Stack` component description in the reference package declares 11 implicit and five explicit
IRVs before variant selection. Follow its local access references to the matching prototypes. The
generated `Rte_neoesc_stack.h` defines three `Rte_IrvIRead` macros and four `Rte_IrvIWrite` macros whose
names appear in `neoesc_stack.c`.

For a separate check, searching the generated `Rte.c` for `Rte_Enter_` and `Rte_Exit_` finds comments
about inlining and unused functions. A text match in that file alone gives no evidence that a particular
runnable entered an area.

#### 3. Worked Example

A reader obtains 40 °C at time 105 ms from shared state. That sample was acquired at 90 ms. Before the
reader copies the timestamp, a writer stores a new sample of 48 °C with timestamp 105 ms. The reader now
pairs 40 °C with 105 ms.

At 105 ms the computed age is zero, although the 40 °C measurement is 15 ms old. A rule accepting samples
at most 10 ms old would incorrectly accept it. Protect both complete operations with one exclusive area.
Depending on which runs first, the reader gets either 40 °C with 90 ms or 48 °C with 105 ms.

#### 4. Elsewhere

A handwritten implementation might pass one record containing both fields through a synchronized buffer.
The same test applies. Interrupt the reader between field accesses and verify that it can only return a
pair that the writer actually published.

**Related**
- [04 · Sender–receiver communication](04_sender_receiver.md)
- [09 · Runnables and events](09_runnables_and_events.md)
- [RTE · Implicit and explicit communication](../../04_RTE/01_learning/03_implicit_and_explicit_communication.md)
- [Reference package · Native component vs legacy process](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/10_native_component_vs_legacy_process.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
