---
id: ecu-bsw-safety-n-06-mpu-context-wrapper
title: MPU context wrapper
kind: concept
packages: [NeoSftyHw]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.6.1, 7.7.1, 7.7.5, 7.9.20, 8.4.4" }
    - { release: R19-11, document: EXP_FunctionalSafetyMeasures, section: "2.1" }
  code:
    - { package: NeoSftyHw, path: "NeoSftyHw/neof_NeoSftyHw_MpuCntxtWrpr" }
    - { package: NeoSftyHw, path: "NeoConf/NeoSftyHw/neof_NeoSftyHw_MpuCntxtWrpr/neof_NeoSftyHw_MpuCntxtWrpr_ecucvalues.arxml" }
    - { package: NeoSftyHw, path: "_neoout/neof_NeoSftyHw_MpuCntxtWrpr_Wrappers.h" }
    - { package: NeoSftyHw, path: "_neoout/EcuM_Cfg_Startup.c" }
status: reviewed
---

# Cornell Notes

## Topic: MPU context wrapper

### Cue Column
- What does the memory protection unit check at each access?
- Why can one partition not simply call an init function of another one?
- What does `CallTrustedFunction` change during the call?
- Which data does the wrapper generator need for one function?
- How does a wrapped call travel, step by step?
- Why does the wrapper look up the target by core?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Code in partition A"] -->|"writes own data"| DA["Data of A"]
  A -.->|"MPU stops this write"| DB["Data of B"]
  A -->|"asks the OS"| OS["Operating system"]
  OS -->|"runs the function<br/>with the rights of B"| FB["Function of B"]
  FB --> DB
  classDef app fill:#cfe8ff,color:#152f43
  classDef os fill:#e0e0e0,color:#222
  classDef ctl fill:#d9f2d9,color:#193c2c
  class A,DA app
  class FB,DB ctl
  class OS os
```
*A partition cannot write foreign data. It can ask the operating system to run a function with other rights.*

The **memory protection unit (MPU)** knows which address ranges the running code may
read, write or execute. The operating system loads a new set of ranges when it switches
between **OS-applications** (partitions). So a fault in one partition cannot destroy the
data of another one. AUTOSAR calls this *freedom from interference*
(EXP_FunctionalSafetyMeasures 2.1).

This protection also stops wanted calls. If code of partition A calls a driver function
that writes the driver's variables in partition B, the MPU sees a forbidden write.

The operating system offers a way out (SWS_OS 7.7.5 and 8.4.4):

| Fact about `CallTrustedFunction` | Section |
|---|---|
| The function runs with the protection settings of the OS-application that provides it | 8.4.4 |
| It takes a function index and one pointer to the parameters | 8.4.4 |
| It works only for an OS-application on the **same core** | 7.9.20 |
| The specification says that users normally do not call it directly; an interface hides it | 8.4.4 |

#### 2. In the Reference Package
The hidden interface is generated. It is called the **MPU context wrapper**.

##### Why it is needed at start-up
The state manager starts the basic software. One start-up function initialises many
modules. These modules belong to different partitions. Without help the start-up code
would need write access to everything.

The generated file `_neoout/EcuM_Cfg_Startup.c` shows the solution. It calls 121
different functions with the ending `_neof_NeoSftyHw_MpuCntxtWrpr_Wrapped` (text match,
distinct names). For the CAN driver it does not call `Can_Init`, but
`Can_Init_neof_NeoSftyHw_MpuCntxtWrpr_Wrapped`. The parameters are the same.

##### From configuration to wrapper

```mermaid
flowchart LR
  CF["Configuration<br/>one entry per function"] --> G["Java generator<br/>and templates"]
  OS["OS configuration<br/>list of OS-applications"] --> G
  G --> W["One …_Wrapper.c<br/>per function"]
  G --> H["…_Wrappers.h<br/>all prototypes"]
  G --> M["Common …MpuCntxtWrpr.c<br/>context switch"]
  G --> R["Report and<br/>module description"]
  classDef cfg fill:#e6d9ff,color:#302448
  classDef out fill:#d9f2d9,color:#193c2c
  class CF,OS cfg
  class G,W,H,M,R out
```
*The wrapper code is completely generated. The project only describes the function.*

One configuration entry describes one function:

| Entry | Example for the CAN driver |
|---|---|
| Name of the target function | `Can_Init` |
| Header file | The header of the CAN driver |
| Return type and arguments | `void`, one pointer to the configuration |
| Target OS-applications | One for each core that needs it, as a reference into the OS configuration |

The last row is a real reference into the OS configuration, not a copied name. So the two
configurations cannot silently use different names.

The report in `_neoout` lists every wrapper with these data. It is the fastest way to
answer the question "in which partition does this init function run?".

##### The path of one call

```mermaid
sequenceDiagram
  participant S as Start-up code
  participant W as Wrapped function
  participant O as Operating system
  participant T as Trusted function of the target
  participant D as Can_Init
  S->>W: call with the normal parameters
  W->>W: read core id, look up target OS-application
  W->>W: pack parameters into a structure of this core
  W->>O: CallTrustedFunction
  O->>T: switch rights, then call
  T->>D: unpack and call
  D-->>T: done
  T-->>O: return
  O-->>W: restore rights
  W-->>S: return
```
*The caller sees an ordinary function. The change of rights is hidden inside.*

Three details of a generated wrapper are worth knowing:

1. **A table indexed by core.** The wrapper first asks for the core number and then
   takes the target OS-application from a small table. This fits the rule from
   SWS_OS 7.9.20: a trusted function on another core cannot be called. So a function
   that is needed on two cores has two targets, one on each core.
2. **Packed parameters.** `CallTrustedFunction` accepts one pointer only. The wrapper
   puts all arguments into a structure. A generated pack function fills it and a
   generated wrap function takes the arguments out again.
3. **Nested calls.** A wrapped function may call another wrapped function. Therefore
   the wrapper saves the data of the outer call on the stack and restores them at the
   end.

The generated code also protects the data of a call against corruption. How it does this is
left out here on purpose.

##### One trusted function per partition
The OS configuration does not contain one trusted function for each wrapped function.
It has one per target OS-application, and the wrapper generator delivers these entries.
Which real function has to run is part of the call data. This keeps the OS configuration
small. A new wrapped function needs an entry in the wrapper configuration. Nobody has to
edit the OS configuration for it.

#### 3. Worked Example
The invented heater gets a driver with the function `HtrDrv_Init(cfg)`. The heater driver
belongs to partition B on core 0. The start-up code runs in partition A.

**Step 1: describe it.** Name `HtrDrv_Init`, header `HtrDrv.h`, return type `void`, one
argument, target partition B.

**Step 2: understand what is generated.** This sketch is written for this note. It shows
the idea, not the generated text, and it leaves out the protection of the call data:

```c
void HtrDrv_Init_Wrapped(const HtrDrv_Cfg *cfg)
{
    CoreIdType core = GetCoreID();
    CallData   old  = callData[core];      /* outer call */

    callData[core].target = HtrDrv_Unpack;
    callData[core].arg    = cfg;
    if (CallTrustedFunction(targetApp[core], &callData[core]) != E_OK)
    {
        ReportInitError();
    }

    callData[core] = old;
}
```

**Step 3: replace the call.** The start-up list uses `HtrDrv_Init_Wrapped`.

Now count the effect with invented numbers. Suppose 40 init functions belong to 3
partitions on this core.
- With one trusted function per init function, the OS configuration needs 40 entries.
- With one per partition, it needs 3. The other data are in the wrapper tables.

What happens when someone calls the plain `HtrDrv_Init` by mistake? The function runs
with the rights of partition A. Its first write into the data of partition B is a
protection fault. The fault address points into the heater driver, but the reason is at
the caller. So check the call list first.

#### 4. Elsewhere

| Approach | Idea | Cost |
|---|---|---|
| Generated wrapper with trusted function | One change of rights per call | A little run time for every call |
| All basic software in one trusted partition | No change of rights needed | A fault in one module can hurt all others |
| Init in a task of the target partition | The task already has the rights | More tasks, order needs synchronisation |
| Hypervisor call | The hypervisor changes the rights | For complete virtual machines, not for single functions |

The second row is the picture that the AUTOSAR safety document shows as a possible
implementation (EXP_FunctionalSafetyMeasures 2.1.2.6). A split basic software is more
work, and the wrapper is a part of this work.

**Related**
- [OS-applications per core](../../../09_OS-and-Scheduling/01_learning/05_os_applications_per_core.md)
- [State manager init lists](../../../08_Startup-and-Shutdown/01_learning/07_state_manager_init_lists.md)
- [Section naming](../../../06_Compiler-and-Linker/01_learning/08_section_naming_core_partition_init_class.md)
- Package page: [Infrastructure (NeoSftyHw)](../../../18_Package-Atlas/12_Infrastructure/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
