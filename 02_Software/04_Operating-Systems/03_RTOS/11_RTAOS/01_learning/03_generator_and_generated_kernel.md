---
id: rtaos-n-03-generator-and-generated-kernel
title: The OS generator and the generated kernel
kind: flow
packages: [NeoOs, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_OS, section: "5.1, 7.1.2.1, 7.9.1, 7.9.29, 7.9.30, 7.10.4, 7.10.6" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_OsArSchedExtn/neo_OsArSchedExtn_PostProcess.pl" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/corepost", symbols: [Os.h, Os_Cfg.h, Ioc.h, Os_ConfigInterrupts.h] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/corepost" }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/corepost/libs", symbols: [RTAOS.a] }
status: draft
---

# Cornell Notes

## Topic: The OS generator and the generated kernel

### Cue Column
- Why do static AUTOSAR OS products ship a generator instead of a ready kernel?
- What goes into a generator, and which four kinds of output come out?
- What does SWS_OS fix about file structure, and what does it leave to the vendor?
- Which mistakes must the generator catch offline?
- Why is the IOC generated in a separate step after the RTE?
- Library or sources: what does the linker take, and why does it matter?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant I as Integrator
    participant CT as Configuration tool
    participant G as OS generator
    participant CC as Compiler
    participant L as Linker
    I->>CT: edit OS objects (ARXML values)
    CT->>G: complete OS configuration, one for all cores
    G->>G: offline checks (cores, resources, spinlock order)
    G-->>I: errors stop the build
    G->>CC: config C, kernel C or library, port assembler
    G->>L: headers for all callers (Os.h, Ioc.h)
    CC->>L: objects or kernel library
    L-->>I: image with exactly the configured kernel
```
*The generator sits between configuration and compiler: it checks the whole system once, then writes a kernel that fits exactly this configuration.*

**Why generate.** Because every object is fixed before the build (note 02), a vendor does not
need one general kernel with lists and allocators. A generator can instead:

- write **constant tables** for tasks, ISRs, counters, alarms and schedule tables, placed in
  flash and sized exactly;
- **specialise code**: with no extended task the waiting logic is dead; with one core the
  cross-core paths vanish; with standard status most checks disappear;
- **drop unused services**, typically by putting each service in its own file or section so
  the linker keeps only what is called;
- generate the **interrupt vector set-up** and the processor-specific start code for the
  chosen port.

The result is small and its timing can be analysed, which matches the goals of SWS_OS chapter 1.

**What the standard fixes and what it leaves.** SWS_OS 5.1.1 says the code file structure of
the OS is not fixed beyond the general BSW rules. The only header it names is `Ioc.h`, which
the IOC generator writes and every IOC user includes; headers are self-contained (5.1.2). The
API tables of chapter 8 tell users which header gives each service. SWS_OS 7.1.2.1 adds one
generator-friendly rule: since the generator knows every object, the OSEK `Declare…` macros must
exist for old code but do nothing.

**One configuration, all cores.** The generated part is derived from a single configuration
that covers every core, so all ids are unique across cores (SWS_Os_00567). On multicore, the
kernel shares code but keeps separate data per core (SWS_OS 7.9.1).

**Offline checks.** Some errors are cheaper to catch in the generator than at run time.
SWS_OS 7.9.30 makes the generator stop with an error when a resource is used by tasks or ISRs
on different cores, when an alarm or schedule table runs on (or an alarm increments) a counter
of another core, when the spinlock successor list (7.9.29) contains a cycle, and when an
OS-Application is bound to a core that does not exist (SWS_Os_00663–00667).

**The IOC comes second.** IOC functions are generated per data element, not as a generic API
(7.10.4), so the IOC generator needs to know every inter-OS-Application connection. That
knowledge comes from the RTE generator. SWS_OS 7.10.6 therefore fixes the order: (1) map
software components to OS-Applications and cores in the ECU configuration, (2) generate the RTE,
which writes an IOC configuration description, (3) generate the IOC code and `Ioc.h` from it,
using the hardware description.

| Output | Read by | Typical content |
|---|---|---|
| Public headers | Every caller of the OS API | Types, ids of tasks and resources, service prototypes, `TASK()`/`ISR()` macros |
| Configuration C | Compiler | Constant object tables, stacks, per-core data |
| Kernel code | Compiler or linker | Service implementations, often one per file; or a prebuilt library |
| Port code | Assembler | Vectors, interrupt entry, context switch, core start |

> [!WARNING]
> Never patch generated kernel files. They are overwritten on the next build, and the
> generator's own checks no longer cover them. Change the configuration instead.

#### 2. In the Reference Package
The four output kinds of the table above are all visible in the build output. The generator,
RTA-OS 12.3.0 (`rtaosgen`), runs in the `corepost` stage, called by the post-process script of
the scheduling extension (`NeoOs/neo_OsArSchedExtn/neo_OsArSchedExtn_PostProcess.pl`). It writes
the public headers `Os.h`, `Os_Cfg.h`, `Os_ConfigInterrupts.h` and `Ioc.h` to
`_neogen/neobuild/filegroup/includes/corepost`, 102 kernel and configuration C files and 7 port
assembler files to `src_files/corepost`, and a kernel library
`_neogen/neobuild/module/corepost/libs/RTAOS.a` that it compiles itself. So the kernel reaches the
linker as a library, not as sources: no compile list names the 102 C files, and the link uses a
reduced copy of the library. The details (who copies which input, the options
file, which services are removed and why) are in
[Generated kernel and headers](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/03_generated_kernel_and_headers.md)
and [OS generation](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation/01_learning/04_os_generation.md).

#### 3. Worked Example
*How does one `ActivateTask(T_10ms)` reach the kernel's tables?* A self-written, simplified view
of what any generator produces:

```c
/* Os.h (generated): the id is a constant, not a run-time handle */
#define T_10ms ((TaskType)&Os_TaskTable[3])

/* Os_Cfg.c (generated): one constant row per configured task */
const Os_TaskCfgType Os_TaskTable[4] = {
  /* ... */ { 5u /* priority */, 1u /* max activations */, &T_10ms_entry, 1u /* core */ },
};

/* ActivateTask.c (fixed kernel code, compiled once per build) */
StatusType ActivateTask(TaskType t)
{
  /* extended status: check t points into Os_TaskTable, check access, check activations */
  /* then: same core -> put into ready queue; other core -> cross-core request */
}
```

The application code only sees the name. Everything else — the row, its priority, its core —
was decided by the generator, which is why the same `ActivateTask.c` serves every project.

#### 4. Elsewhere
| Kernel | Generator | Input | Output |
|---|---|---|---|
| RTA-OS | `rtaosgen` | AUTOSAR ARXML | Headers, C, port assembler, kernel library, report |
| Trampoline (open OSEK/AUTOSAR) | `goil` | OIL | Configuration C and headers (public knowledge) |
| ERIKA Enterprise | RT-Druid | OIL | Configuration and makefiles (public knowledge) |
| FreeRTOS | none | `FreeRTOSConfig.h` macros | The same kernel sources, compiled with those macros |
| Zephyr | Kconfig and devicetree scripts | Kconfig, devicetree | Generated headers; kernel built from source |

FreeRTOS shows the other end: no generator, objects created by calls, features selected by
macros. AUTOSAR vendors generate because the standard asks for static objects, offline checks
and per-channel IOC code.

**Related**
- [02 Configuration objects](02_configuration_objects.md) · [07 Multicore and IOC](07_multicore_and_ioc.md)
- Build side: [From sources to a flashable image](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/01_from_sources_to_a_flashable_image.md)
- Specific side: [Generated kernel and headers](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/03_generated_kernel_and_headers.md) · [NeoOs package page](../../../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/01_learning/07_NeoOs.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
