---
id: ecu-os-and-scheduling-n-06-target-port-layer
title: "Target port layer: tool scripts, hardware counters and interrupts"
kind: flow
packages: [NeoOs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "7.1, 7.9.4, 7.9.11, 7.14" }
  code:
    - { package: NeoOs, path: "NeoOs/Os", symbols: [OsRTATarget] }
    - { package: NeoOs, path: "NeoOs/neo_OsShell/neo_OsShell_Driver_Arm.c", symbols: [Os_Cbk_Set_SystemTimer, Os_Cbk_Now_SystemTimer, Os_AdvanceCounter_SystemTimer] }
    - { package: NeoOs, path: "NeoOs/neo_OsShell/neo_OsShell_Cdrv.c", symbols: [neo_OsShell_Cdrv_Isr_Proc] }
status: reviewed
---

# Cornell Notes

## Topic: Target port layer: tool scripts, hardware counters and interrupts

### Cue Column
- What exactly is inside the two target-port folders of `NeoOs`?
- How does the build select the OS tool version and the port?
- Which kernel parts depend on the processor, and which file supplies them?
- How does a hardware counter work: who programs the next compare match, who tells the kernel?
- How are interrupt priorities laid out between traps, category 1 and category 2 ISRs?
- Why does every core have a "cross-core" ISR at priority 30?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph PORTIND["Kernel, portable"]
        K["scheduler, tasks, counters, tables"]
    end
    subgraph PORT["Target port"]
        V["vectors, context switch, core start"]
        I["interrupt controller set-up"]
        X["cross-core signalling"]
    end
    subgraph DRV["Platform drivers"]
        HC["hardware-counter callbacks"]
    end
    HW["timer, interrupt controller, cores"]
    K --> V
    K --> I
    K --> X
    K -->|"set next match, read now"| HC
    V --> HW
    I --> HW
    X --> HW
    HC --> HW
    classDef os fill:#e0e0e0,stroke:#333
    classDef mcal fill:#ffd6d6,stroke:#333
    class K,V,I,X os
    class HC mcal
```
*The kernel is portable; a port supplies the processor-specific parts, and the platform supplies drivers for the timers the kernel counts with.*

An AUTOSAR OS has to touch hardware in a few places: entering and leaving interrupts,
switching stacks, starting the other cores (SWS_OS 7.9.4), signalling between cores for
cross-core activation (7.9.11), enabling and disabling interrupt sources (7.14), and
counting time. Vendors keep these parts in a **target port** per processor family and
compiler. Counters can be software counters, advanced by an API call, or *hardware*
counters, where the OS asks a driver to program a compare match and the driver
reports back when it fires. General background: RTOS basics
([01_RTOS-Basics](../../../../02_Software/04_Operating-Systems/03_RTOS/01_RTOS-Basics/README.md)).

#### 2. In the Reference Package

```mermaid
sequenceDiagram
    participant TMR as Timer compare channel
    participant ISR as NeoIsr_neo_OsShell_AlarmTimer
    participant K as Kernel
    participant ALM as NeoAlarm_NeoMo
    participant T as NeoTask_C0_C1_NeoMo
    participant WD as External watchdog driver
    WD->>K: SetRelAlarm(NeoAlarm_NeoMo, delay)
    K->>TMR: Os_Cbk_Set_AlarmTimer(match)
    TMR->>ISR: compare match interrupt
    ISR->>ISR: clear request flag
    ISR->>K: Os_AdvanceCounter_AlarmTimer()
    K->>ALM: alarm expired
    ALM->>K: ActivateTask(NeoTask_C0_C1_NeoMo)
    ISR-->>K: return from ISR
    K->>T: dispatch, priority 13
    T->>WD: monitoring run
    WD->>K: SetRelAlarm for the next run
```
*An ISR, an alarm and a task in one chain on core 0: the timer interrupt advances the counter, the alarm activates the task, and the task re-arms the alarm.*

##### What the port folders hold
The port folders contain **no C code**:

| Folder | Content |
|--------|---------|
| `NeoOs/neo_Os<Device>R52GHS` | `…_5_0_7__Os_gen.bat` (runs the OS generator), `…_5_0_7__Os_startOsConfig.bat` (opens the OS configuration GUI), `MetaInfo.yaml` (version 5.0.7) |
| `NeoOs/neo_Os<Device>M4GHS` | The same pair for port 2.0.4, Cortex-M4 |
| `NeoOs/Os` | `Os_SetupOSTool.bat` (prepares the tool environment), `RTAOSTool_12_3_0.bat` (selects tool version 12.3.0) |

Both port scripts set the target name and version, call the set-up script, then start
`rtaosgen` or `rtaoscfg` with the target include. The project selects the port in the
OS values: the vendor container `OsRTATarget` names the Cortex-R52 Green Hills target,
its variant and version 5.0.7. The generator log confirms it, and maps AUTOSAR cores
0–5 one-to-one onto physical cores in three clusters of two. The OS runs on the six
R52 cores; whether the M4 co-core runs its own OS image is not visible in this
configuration (to verify).

##### What the port generates
In `corepost` the port contributes the processor-specific kernel files (note 03): seven
assembler files (exception vectors, IRQ and FIQ entry, core initialisation, set-jump,
test-and-set, unexpected-exception trap), the interrupt and vector-table set-up, core
start-up (`Os_StartCores.c`), the global lock, and the cross-core driver
`Os_CrossCore<Device>.c`. Port options in `OsOS` decide details such as single-precision
floating-point register saving for all ISRs on all cores and blocking the default
interrupt.

##### Hardware counters: the shell's half of the port
`SystemTimer` and `AlarmTimer` are **hardware counters** with 1 ns ticks, both on one
free-running platform timer with two compare channels. The OS does not know the timer;
it calls four callbacks that `neo_OsShell_Driver_Arm.c` implements for each counter:

| Callback | Job |
|----------|-----|
| `Os_Cbk_Set_<Counter>(match)` | Program the compare register for the next due expiry |
| `Os_Cbk_Now_<Counter>()` | Return the current timer value |
| `Os_Cbk_State_<Counter>(state)` | Report whether a match is pending and when |
| `Os_Cbk_Cancel_<Counter>()` | Disable the compare interrupt |

When the compare fires, the counter's ISR (`NeoIsr_neo_OsShell_SystemTimer` on core 1,
`NeoIsr_neo_OsShell_AlarmTimer` on core 0, both category 2 at priority 3) clears the
request and calls `Os_AdvanceCounter_<Counter>()`. The kernel then processes all due
alarms or expiry points and calls `Os_Cbk_Set_…` again with the next match. For the
system timer the call is wrapped by a FlexRay macro of `neo_FrOsSync`, so the time base
can be corrected to bus time. The driver also offers `Os_Cbk_GetStopwatch`, the time
source for execution-time metering (note 14). A second driver file serves another
controller family; a build switch picks one.

##### Interrupt priorities and cross-core signalling
The 80 ISRs form clear bands: category 1 trap handlers at 32 (undefined instruction,
supervisor call, prefetch and data abort, per core), one category 1 external interrupt
at 31, the per-core `NeoIsr_C<n>_Q1_neo_OsShell_CrossCoreIsr` (category 2) at 30, and
category 2 device ISRs between 1 and 29. Category 1 handlers must be above category 2, because
the OS cannot be called from them.

The cross-core ISR belongs to `neo_OsShell_Cdrv.c`: a small driver that lets one core
raise a software interrupt on another and passes the interrupt id through a per-core
FIFO, so platform code can forward work to a specific core. The kernel's own
cross-core activations use a separate channel: the generator log reports that it
allocated interrupt id 20 on each core (`CPU<n>_INTID20`) for its cross-core interrupt,
while the shell's cross-core ISRs sit on id 19 (`Os_ConfigInterrupts.h`).

> [!TIP]
> If a schedule-table activation on another core arrives late, look at the kernel's
> cross-core interrupt (id 20) and at long interrupt locks on the *target* core.

#### 3. Worked Example
Trace one 1 ms step of `NeoTable_Drv`. At offset 1 ms the system-timer compare
fires on core 1. The ISR calls `Os_AdvanceCounter_SystemTimer()`. The kernel finds the
expiry point at 1 ms and activates `NeoTask_C1_Q1_1ms` (same core: placed in the ready
queue) and `NeoTask_C0_C1_1ms` (core 0: sent by cross-core message). It then calls
`Os_Cbk_Set_SystemTimer` with the match for 2 ms. When the ISR returns, core 1
dispatches its 1 ms task at priority 13; core 0 does the same after its cross-core
interrupt.

#### 4. Elsewhere
| Port element | RTA-OS here | Open alternative |
|--------------|-------------|------------------|
| Port selection | `OsRTATarget` + batch scripts | Trampoline machine folders, Erika CPU/MCU layers |
| Hardware counter | `Os_Cbk_Set/Now/State/Cancel` callbacks | Tick ISR plus software counter (simpler, more interrupts) |
| Cross-core signal | generated cross-core driver | Inter-processor interrupt via the GIC or a mailbox |

**Related**
- [03 Generated kernel and headers](03_generated_kernel_and_headers.md) · [05 OS applications per core](05_os_applications_per_core.md) · [07 Processes and rasters](07_processes_and_rasters.md)
- [Starting the OS](../../08_Startup-and-Shutdown/README.md) — per-core entry and `StartOS`
- General: [RTOS basics](../../../../02_Software/04_Operating-Systems/03_RTOS/01_RTOS-Basics/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
