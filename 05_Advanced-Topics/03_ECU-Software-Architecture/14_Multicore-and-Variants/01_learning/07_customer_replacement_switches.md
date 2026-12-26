---
id: ecu-multicore-and-variants-n-07-customer-replacement-switches
title: Customer replacement switches
kind: flow
packages: [NeoConf, configuration_output, NeoSwSACust]
sources:
  spec:
    - { release: R19-11, document: TPS_GenericStructureTemplate, section: "7.6.4, 7.6.5" }
    - { release: R19-11, document: SWS_RTE, section: "3.1.1, 4.7.2.6" }
  code:
    - { package: NeoSwSACust, path: "NeoSwSACust" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_NeoSched_Reduced.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Customer replacement switches

### Cue Column
- Which question does a replacement switch answer?
- At which four moments does the switch act?
- Why may the schedule list a process that does not exist?
- What happens if two places disagree about the switch?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    O["Own function"] -->|"switch = own"| V["Demo_uFilt"]
    L["Library function"] --> A["Adapter process"]
    A -->|"switch = library"| V
    V --> R["Readers<br/>unchanged"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ext fill:#fff3b0,color:#3d3510
    class O,V,R app
    class L,A ext
```
*Exactly one of the two arrows into the variable exists in a build.*

A customer may deliver a function as a compiled library. It then replaces a function of the ECU supplier. A
**replacement switch** is a [system constant](04_system_constants.md) that answers one question for one signal: *who produces it?*

The rule behind it is simple: a signal needs exactly one producer. No producer means an old or constant value. Two producers
mean that the last writer wins, which is a race when they run on different cores ([note 03](03_cross_core_data_and_spinlocks.md)).

What a delivery contains and how an adapter converts units is explained in
[Application Architecture](../../12_Application-Software/01_Application-Architecture/README.md).

#### 2. In the Reference Package

This note shows only the mechanism, with invented names. Which functions are replaced belongs to a project.

##### The switch acts at four moments

```mermaid
flowchart TB
    S["Replacement switch"] --> C["1 · Configuration process<br/>is the process required?"]
    S --> D["2 · Data stage<br/>does the variable exist?"]
    S --> P["3 · Preprocessor<br/>is the code compiled?"]
    P --> L["4 · Linker<br/>is the library part needed?"]
    C --> K["Final list of processes"]
    D --> M["Variables and memory"]
    L --> B["Binary"]
    classDef os fill:#e0e0e0,color:#222222
    classDef app fill:#cfe8ff,color:#152f43
    class S,C,D,P,L os
    class K,M,B app
```
*Three tools read the switch. The linker does not know it and only follows the references that are left.*

An adapter component therefore writes the same condition several times:

| File of the component | Condition is attached to |
|---|---|
| Configuration data | The requirement of the process |
| Parameter and variable description | Each variable that the process reads or writes |
| C file | `#if` around the declaration, the definition and the body of the process |

##### The schedule is a wish list
The schedule file has no conditions. It lists processes in a fixed order, also such that a certain variant does not have. How does
the build avoid a call to a function that does not exist?

1. Each component states in its configuration data which processes it requires. This entry can carry the condition.
2. The scheduling extension compares both. It leaves out a process of the schedule that no component requires.
3. A *reduced* schedule report lists what is left. The generated task bodies call only these processes.

So one schedule serves several variants. The order of an own process and of its replacement can be fixed once, side by side.

> [!TIP]
> After you change a replacement switch, compare the reduced schedule before and after. It shows exactly which calls appeared or disappeared.

##### The linker does not decide
A library archive is a collection of object files. The linker takes an object only if somebody still needs one of its symbols. If the adapter
is not compiled, nobody asks for the library function, and it does not come into the binary.

| Situation | Result of the link |
|---|---|
| Adapter compiled, library present | Library function is in the binary |
| Adapter compiled, library missing | Unresolved symbol, the build stops |
| Adapter not compiled | Library function stays out |
| Own function and library function have the same name | The definition that is found first is used. This depends on the order of objects and archives |

The last row is a general property of linkers. It is the reason for own names in a library, connected by an adapter.

AUTOSAR does not use the link step as a binding time for the RTE: the RTE generator rejects such variability (SWS_RTE 4.7.2.6).

##### Standard and package

| | AUTOSAR | Reference package |
|---|---|---|
| Exchange unit | A software component behind ports | One signal |
| Connection | Connectors, the RTE makes the call | Adapter process in the schedule |
| Compiled delivery | Object code against a header from the contract phase (SWS_RTE 3.1.1) | Object archive with an interface description |
| Choice of the producer | Variation point on the component or connector | System constant per signal |

#### 3. Worked Example
Invented: a customer delivers a better filter as `lib_filt`. The switch is `DEMO_FILT_SRC_SY`, with the values `SRC_OWN` and `SRC_LIB`.

```c
#if (DEMO_FILT_SRC_SY == SRC_LIB)
void Demo_Filt_Out_Proc_10ms(void)     /* adapter */
{
    Demo_uFilt = (uint16)(lib_filt_u * 10u);   /* 10 mV to 1 mV */
}
#endif
```

The schedule of task `Demo_C5_10ms` contains both: `Demo_Filt_Proc`, then `Demo_Filt_Out_Proc_10ms`.

| Moment | `SRC_OWN` | `SRC_LIB` |
|---|---|---|
| Required process | `Demo_Filt_Proc` | `Demo_Filt_Out_Proc_10ms` |
| Left out of the task | `Demo_Filt_Out_Proc_10ms` | `Demo_Filt_Proc` |
| Writer of `Demo_uFilt` | Own filter | Adapter |
| `lib_filt` in the binary | No | Yes |
| Value for a library result of 84 | – | 84 × 10 = **840 mV** |

**What if the places disagree?** The project selects `SRC_LIB`, but one condition was forgotten:

| Forgotten condition | What happens | When you notice |
|---|---|---|
| C file of the own filter has no `#if` | The function is compiled but not called | Never, it only costs flash |
| Requirement of the own process has no condition, C code is right | The task calls a function that does not exist | At build time, unresolved symbol |
| Neither has a condition | Both write; the adapter runs later and wins | In the message report, before the first test |

Make the last check a habit after each change of a switch: the cross-reference of messages from [note 01](01_core_allocation.md) must list exactly one
cyclic sender for the signal.

Remember the core too. If the library function runs on core 1 but its adapter on core 5, `lib_filt_u` crosses the cores and needs the rules of note 03.

#### 4. Elsewhere

| Technique | Moment | When to prefer it |
|---|---|---|
| Weak symbol, overridden by a strong one | Link | Default callbacks, few functions |
| Function pointer table | Start or run time | Choice must stay open in the binary |
| Plug-in library loaded at run time | Run time | Operating systems with a file system |
| AUTOSAR component exchange | Configuration | New design with clean ports |

On a new project ask first: is the exchange per signal or per component? Then find the place that guarantees one producer.

**Related**
- [04 · System constants](04_system_constants.md)
- [From schedule to configuration values](../../09_OS-and-Scheduling/01_learning/09_from_schedule_to_configuration_values.md)
- [Three-step link](../../06_Compiler-and-Linker/01_learning/09_three_step_link.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
