---
id: ecu-code-generation-n-07-message-headers
title: "Message headers and message copies for legacy processes"
kind: flow
packages: [generated_intermediates, Rte, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.2.6, 4.2.6.4, 4.3.1.5" }
  code:
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/neomsgcp", symbols: ["<module>_msg.h"] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/neomsgcp/neomsgcp_copy.c", symbols: ["neomsgcp_MsgRcvNeoTask_<task>_Proc", "neomsgcp_MsgSndNeoTask_<task>_Proc"] }
    - { package: generated_intermediates, path: "_neogen/neobuild/module/data", symbols: [neomsgcp] }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen", symbols: ["NeoTask_<task>.c"] }
    - { package: logs, path: "build.log", symbols: [data.data] }
status: reviewed
---

# Cornell Notes

## Topic: Message headers and message copies for legacy processes

### Cue Column
- What is a "message" for a legacy process, and where is it declared?
- Which generator writes the 368 `_msg.h` headers, and in which build action?
- What do the four access macros per bit message do?
- What problem do message copies solve, and which AUTOSAR mechanism solves the same one?
- Why are most receive and send functions in `neomsgcp_copy.c` empty?
- Where are the copy functions called from?
- Which NEOMSGCP validation messages fill the log, and are they errors?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant H as higher-priority task
    participant G as global message
    participant L as lower-priority task
    participant C as task-private copy
    L->>C: at task start: copy in
    H->>G: preempts and writes new value
    L->>C: reads the copy (stable)
    L->>C: writes result to copy
    L->>G: at task end: copy out
```
*A copy taken when the task starts keeps every read in that task consistent even when a higher-priority task writes the message meanwhile.*

Legacy processes in an engine ECU exchange data through **messages**: global variables
with one writer and many readers, declared in a generated header and defined in the
generated data code. Processes run in tasks of different priorities and on different
cores. A process that reads a message twice could see two different values if a
higher-priority task writes it in between. The usual cure is the **message copy**: when the
task starts, it copies the messages it reads into private copies, the processes work on
the copies, and when it ends, it writes its results back. The AUTOSAR RTE has the same
idea for components: data consistency is a duty of the RTE (SWS_RTE 4.2.6, with the
mechanisms in 4.2.6.4), and **implicit** communication gives a runnable a copy that is
stable for its whole run (4.3.1.5). For legacy processes the reference package generates
its own version of this, outside the RTE.

#### 2. In the Reference Package

```mermaid
flowchart LR
    M["Message declarations<br/>in the data descriptions"] --> DD["data.data<br/>NEOMSGCP strategies"]
    S["Schedule: which process<br/>runs in which task"] --> DD
    DD --> MH["368 module_msg.h<br/>includes/neomsgcp"]
    DD --> MC["neomsgcp_copy.c<br/>src_files/neomsgcp"]
    DD --> MX["coherency and bypass<br/>description files"]
    MH --> CC["build.compile"]
    MC --> CC
    TB["97 OS_task.c<br/>from the RTE generator"] -->|"call receive and send"| MC
    TB --> CC
    classDef rte fill:#ffe4b3,stroke:#333
    classDef app fill:#cfe8ff,stroke:#333
    class TB rte
    class M,MH app
```
*Message code is generated in the data stage, but it is called from the task bodies that the RTE generator writes.*

##### Who writes it
The message code is not a stage of its own. It is a group of generation strategies inside
`data.data` (the same run as the data code of [note 06](06_calibration_and_measurement_data_code.md)):
`DS_MSG_H` writes the message headers in about 12 s and `ALL_NEOMSGCP_COPY_C` writes the copy
file in about 12 s; further strategies write description files for bypass hooks and
coherency checks. NEOMSGCP is the name of this message copy step (the expansion of the
acronym is not given in the logs). The generator needs two inputs
for it: the message declarations from the data descriptions, and the schedule (which
process runs in which task, see [Processes and rasters](../../09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md)).

##### The headers: `includes/neomsgcp/<module>_msg.h`
368 headers, one per module that owns or reads messages. Read in own words, each header
holds:

- an `extern` declaration of every message the module touches, each behind its own
  include guard so the same declaration can appear in many headers;
- a section pragma around some declarations (a few messages live in named RAM);
- for every **bit message** four access macros: read it, set it, clear it, and put a
  value into it. There are 6,123 bit messages, so 6,123 macros of each kind.

About 1,040 of the compiled C files include a `_msg.h` directly, against about 380 that
include an `Rte_…` header (99 of those are the RTE's own files): in this ECU, most data still flows as messages, not as RTE ports. The
folder `includes/neomsgcp` is the fifth of the include path.

##### The copies: `src_files/neomsgcp/neomsgcp_copy.c`
One file of 2.8 MB, 162,114 lines. For each of 153 tasks and ISRs it defines a receive
function (`neomsgcp_MsgRcvNeoTask_<task>_Proc`) and a send function (`neomsgcp_MsgSndNeoTask_<task>_Proc`),
plus a pair for each of 24 exception and trap handlers, and it
defines the copy variables, several of them in named RAM sections such as the
re-initialised or environment RAM. A receive function copies messages from their global
variables into the copies, with a compiler barrier between the copies; a send function
copies results back.

Most of these functions are empty: 152 of 177 receive functions and 155 of 177 send
functions contain nothing. Presumably the generator creates a copy only where it is
needed: where a message read in a task can be written by something that preempts the
task or runs on another core at the same time. Messages written and read inside one task
need none. The empty functions
still exist because the task bodies call them unconditionally. How process code is
redirected to the copy instead of the global variable is not visible in the generated
headers (to verify).

##### Where they are called
96 of the 99 RTE C files call copy functions: a `NeoTask_<task>.c` calls its receive function
near the start and its send function near the end. Both calls are runnables of the
scheduling extension, mapped into the task like any other runnable and framed by the trace
hooks of
[note 05](05_trace_instrumentation.md); the task body itself is described in
[Generated task bodies](../../09_OS-and-Scheduling/01_learning/10_generated_task_bodies.md).
This is the link between two generators: the RTE generator writes the call, the data
stage writes the function. If the schedule changes, both must run again.

> [!NOTE]
> The generator's log `_neolog/neobuild/module/data/ice_user.log` contains 9,325 NEOMSGCP validation
> reports. The biggest groups: services defined but not used (about 3,400), messages sent
> but never received (1,925), write accesses after the end of the copy template (1,318
> warnings) and messages read before they are sent in the scheduling order (1,198). They
> are reports, not errors; the build continues. A new message that nobody receives, or that
> is read before its writer runs, shows up here.

#### 3. Worked Example
**A process starts reading a message written on another core.** Process `MyFeat_Proc10ms`
(invented, in a 10 ms task on core 2) starts reading a bit message written by a 1 ms task on
core 0.

1. The developer declares the message as received in `MyFeat`'s data description.
2. `data.data` adds its declaration and the four bit macros to `myfeat_msg.h`. The schedule
   says the writer can run at any time relative to the reader, so it adds a copy variable
   and two lines to the receive function of the 10 ms task.
3. The 10 ms task body, unchanged, still calls its receive function at the start; the
   process now reads a value that stays the same for the whole task run.
4. `build.compile` compiles `neomsgcp_copy.c` and the process file with the new header.

#### 4. Elsewhere

| Aspect | Reference package (legacy processes) | AUTOSAR RTE (components) | Simple RTOS project |
|---|---|---|---|
| Data item | Global message, declared in `_msg.h` | Data element on a port | Global variable |
| Consistency | Copy in and out per task, only where needed | Implicit read/write buffers per task, or explicit with protection (SWS_RTE 4.2.6.4) | Disable interrupts or a mutex |
| Generated where | Data stage (`neomsgcp_copy.c`) | RTE generator (`Rte.c`, task bodies) | By hand |
| Called where | Generated task bodies | Generated task bodies | By hand |

**Related**
- [Calibration and measurement data code](06_calibration_and_measurement_data_code.md) · [RTE generator run](02_rte_generator_run.md)
- [Generated task bodies](../../09_OS-and-Scheduling/01_learning/10_generated_task_bodies.md) · [Processes and rasters](../../09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md)
- [RTE and Legacy Processes](../../10_RTE-and-Legacy-Processes/README.md)
- General: [AUTOSAR RTE](../../../../02_Software/19_AUTOSAR/04_RTE/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
