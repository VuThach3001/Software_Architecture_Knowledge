---
id: ecu-bsw-calibration-and-measurement-n-06-hooks-based-bypass
title: Hooks-based bypass
kind: concept
packages: [NeoCalSup, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.9.4, 4.9.4.2, 4.9.4.3" }
  code:
    - { package: configuration_output, path: "_neoout/neo_Svbb_Cfg_Hooks.h" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Svbb/neo_Svbb_Read16.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Svbb/neo_Svbb_Addu16.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_SvbbProbe/neo_SvbbProbe_SpHbb.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_SvbbProbe/neo_SvbbProbe_getHbbValue16.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_BypAdapt/byp.h" }
status: reviewed
---

# Cornell Notes

## Topic: Hooks-based bypass

### Cue Column
- What does a hook replace that a service point cannot?
- Which three ways lead to a hook, and when is each one chosen?
- Why does the value of a hook come one cycle later?
- What must a build prepare for a hook tool?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  C["Code calculates<br/>a value"] --> H{"Hook active and<br/>new data there?"}
  H -->|"no"| O["Write the own value"]
  H -->|"yes"| N["Write the value<br/>of the prototype"]
  O --> R["Rest of the process"]
  N --> R
  classDef app fill:#cfe8ff,color:#17324d
  classDef drv fill:#fff3b0,color:#4a4010
  class C,R,O app
  class H,N drv
```
*A hook sits at one write access, in the middle of the code.*

A service point works at the border of a process. Sometimes this is too coarse. Imagine a long
process that calculates an intermediate value and uses it a few lines later. A new value after the
process is too late, and a new value before it is overwritten. A **hook** replaces the value exactly
where it is written.

The RTE specification prepares its own code for this. On the first preparation level each value goes
through a global buffer. A tool can then patch the write to the buffer in the finished image, without
the source code.

#### 2. In the Reference Package

The code in `NeoCalSup` knows three ways to a hook. They differ in the moment when somebody must decide.

| Way | Who decides | Needs a new build? |
|---|---|---|
| intervention point in the source | the developer places it, the configuration selects it | yes, to select it |
| hook in the finished image | a hook tool finds the write access | no, but the build must be prepared |
| old bypass interface | the developer, with older names that an adapter maps to the new ones | yes |

Which hooks a project selects is project data. This note explains only how the mechanism works.

##### Intervention points

A developer writes a macro name at an interesting place. The generated header decides what it means:

```c
/* self-written example */
trqLim = Demo_CalcTrqLim(n, t);
DEMO_TRQLIM_END_BYP          /* not selected: expands to nothing */

/* selected, the macro becomes for example: */
trqLim = Demo_HookRead16(trqLim, &hookTable);
```

An intervention point that is not selected costs no run time. Its macro is empty, or it has an argument
and returns it unchanged. The point can therefore stay in the source for years. Only a selected point
becomes a function call.

A selected hook works in one of two modes:

- **Replace.** The new value takes the place of the original one.
- **Add.** The new value is an offset. The code adds it with saturation and limits the sum to a
  minimum and a maximum.

In both modes the function first checks whether new data exists. If not, the original value stays.

There is one function per data type and mode: four for replace (8, 16 and 32 bits and floating point) and
seven for add. Add needs more of them because the sum and its limits depend on the sign. For replace, only
the width matters.

##### Where the data travels

A hook does not talk to the external hardware. That would cost a wait at every single hook. Two
processes per **hook raster** do it for all hooks of this raster together:

```mermaid
sequenceDiagram
  participant S as Stim process
  participant H as Hooks in the code
  participant M as Measure process
  participant E as External prototype
  Note over S,M: cycle k of the raster
  S->>S: check that data has arrived
  H->>H: use the data
  M->>E: send measured values, trigger
  E-->>S: new data for cycle k + 1
```
*The answer to the values of cycle k is used in cycle k + 1.*

The stim process runs near the start of a task, before the application part. The measure process runs in
the task end hook, after everything else. So the external side has almost the whole cycle for its
calculation. The stim process looks for new data once and does not wait. This is the main difference
from the service point in note 05.

##### What a hook tool needs from the build

A hook tool changes the image after the link. It cannot invent space or a call. A build that wants to
support such a tool must therefore leave room in advance:

- almost empty processes in the schedule, which the tool can fill,
- free flash and RAM for the code and the data of the hooks,
- a list of the variables and processes that are suitable.

The [post-build topic](../../../07_Post-Build/README.md) looks at this preparation step.

#### 3. Worked Example

Invented numbers. `Demo_TrqLim_10ms` calculates 200 Nm, as in note 05. A hook in add mode sits
behind the calculation. Its limits are 0 and 250 Nm. The prototype asks for less torque when the oil is
hot. The oil gets hot at cycle 2.

| Cycle | Time | Sent: oil is | Offset available in this cycle | Torque limit |
|---:|---:|---|---:|---:|
| 1 | 0 ms | normal | 0 Nm | 200 Nm |
| 2 | 10 ms | hot | 0 Nm | 200 Nm |
| 3 | 20 ms | hot | −12 Nm | 188 Nm |
| 4 | 30 ms | hot | −12 Nm | 188 Nm |

The reaction comes at 20 ms. The service point in note 05 would have given 188 Nm already in cycle 2,
at 10 ms. The hook loses one cycle but the task does not wait.

Now compare the load. The service point needed 168 µs per cycle, most of it waiting. For the hook,
assume 6 µs to send, 2 µs to check and 1 µs in the hook, together 9 µs. The hook needs
9 / 168 = 5.4 % of that time.

**Limits in add mode.** If the prototype sends +80 Nm, the sum is 280 Nm. The hook returns the limit,
250 Nm. Replace mode takes the value of the prototype as it is, so the prototype must send a sensible one.

#### 4. Elsewhere

| Question | Service-based | Hook-based |
|---|---|---|
| Where is the value replaced? | before or after a process | at a write access inside |
| Delay | none, same cycle | one cycle of the raster |
| Load | high, because of the wait | low |
| Prepared by | wrapper around the call | macro or patched image |

On a PC the same idea has other names. A debugger script that changes a variable at a breakpoint is
a hook. Test tools for desktop software patch functions at load time and call this interposition.

**Related**

- [Service-based bypass](05_service_based_bypass.md): the same example without the delay.
- [Hooks preparation](../../../07_Post-Build/01_learning/07_hooks_preparation.md): variables and processes for the hook tool.
- [RTE](../../../../../02_Software/19_AUTOSAR/04_RTE/README.md): the buffers behind the RTE calls.
- [OS and scheduling](../../../09_OS-and-Scheduling/README.md): start and end of a task.

### Summary Section

<!-- Written by me, from memory, after practising. -->
