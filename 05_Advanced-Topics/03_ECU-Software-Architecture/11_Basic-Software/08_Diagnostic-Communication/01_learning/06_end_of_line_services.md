---
id: ecu-bsw-diagnostic-communication-n-06-end-of-line-services
title: End-of-line services
kind: concept
packages: [NeoComEOL, NeoDiaApl, NeoComDia, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.3.4.14, 7.3.4.15, 7.5.1.8, 7.5.2.15" }
  code:
    - { package: NeoComEOL, path: "NeoComEOL/NeoBasSvrAppl_St/neobassvrappl_st.c" }
    - { package: NeoComEOL, path: "NeoComEOL/NeoBasSvrAppl_StLib/neobassvrappl_stlib.c" }
    - { package: NeoComEOL, path: "NeoComEOL/NeoBasSvrAppl_StSdT/neobassvrappl_stsdt.c" }
    - { package: NeoComEOL, path: "NeoComEOL/NeoBasSvrAppl_StSdTSel" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_RC" }
    - { package: NeoComDia, path: "NeoComDia/DcmDspUDS_RC/DcmDspUds_Rc.c" }
    - { package: configuration_output, path: "_neoout/neobassvrappl_stsdtsel_auto_conf.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C0_Q1_100ms.c" }
status: draft
---

# Cornell Notes

## Topic: End-of-line services

### Cue Column
- Why does a positive answer to "start routine" not mean that the test has passed?
- Which two tasks share the work, and what do they exchange?
- How does the state machine know which test function it must call?
- What does a test function have to do in each of its states?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant T as Tester
    participant D as Dcm, 5 ms task
    participant S as Test sequence, 100 ms task
    T->>D: Start routine
    D->>S: Set request flags
    D-->>T: Accepted
    loop every 100 ms
        S->>S: Call the test function
    end
    T->>D: Request results
    D->>S: Read state and result
    D-->>T: Running, or finished with result
```
*Dcm only passes the order on. The test itself runs in a slower task and can take minutes.*

At the end of the assembly line, and later in the workshop, somebody must check that all parts of the engine work together.
The ECU can do much of this itself: it moves an actuator, waits for a reaction and judges the result. Such a test is
called an *end-of-line* test.

UDS offers the service RoutineControl for this. It has three sub-functions: start, stop and request results. AUTOSAR
defines how Dcm checks such a request and calls a function. What the routine does is not part of the standard.

#### 2. In the Reference Package

`NeoComEOL` has 70 folders, but they follow one pattern:

| Part | Folders | Job |
|---|---|---|
| Sequence | 1 | State machine that runs one test after another |
| Library | 1 | Shared state, requests and results |
| Standard tests | 1 | Ready-made test functions with parameters |
| Selection | 1 | Generator for the table of tests |
| Numbered tests | 54 | One test each, one C file per folder |
| Others | 12 | Interface, special tests and package-level files |

##### How a routine is registered

The path from Dcm to a test has two tables.

1. **Dcm table.** It has one row for each routine, and one row for a *range* of routines. The tests of `NeoComEOL`
   use the range. One set of functions for start, stop and result serves all of them.
2. **Test table.** A generator collects the tests from configuration files. It writes a C array. Each row connects
   a routine number with a function pointer.

One function can appear in several rows. The number of the row tells the function which variant to run.

The state machine reaches every test through this table and through one common interface.

##### Two tasks

The start function runs in the task of Dcm, every 5 ms on core 5. It checks the request, stores the
number of the routine and sets a demand flag. If the request is accepted, the answer is positive.

The sequence runs in the 100 ms task `NeoTask_C0_Q1_100ms` on core 0. It sees the flag, waits
until the conditions for the test are met, and then calls the test function from the table.

This split has a clear reason. A test may last minutes, while the handler of Dcm has only a few milliseconds.

##### What a test function looks like

All tests have the same interface: a pointer to a small structure goes in, a status comes out. The structure says
which state the sequence is in.

| State | The test should |
|---|---|
| Init | Prepare itself, called once |
| Run | Do one step and return |
| Exit | Clean up its own demands, if it has any |
| Queries | Report its type, availability or number |

The return value is "running", "OK", "error" or "timeout". The sequence only looks at this value. It does not know what is
being tested.

Many numbered tests are very short. They fill a parameter structure and call a standard test. One of these
standard tests asks for a certain engine speed and waits until the on-board monitoring has finished its own check. It
then reports the result of the monitoring. The test does not repeat the diagnosis. It only creates the conditions for it.

##### Comparison with the standard

| | AUTOSAR R19-11 | Reference package |
|---|---|---|
| Start, stop, result | Three callbacks per routine | The same, shared by a range of routines |
| Long work | Return "pending", the tester receives NRC `78` | Accept, run in another task, tester asks for the result |
| State of the routine | Kept by the routine | Kept in the library of `NeoComEOL` |
| Table of tests | Not described | Own generator |

Both ways to do long work are allowed. "Pending" keeps the diagnostic connection busy, so the tester can send nothing else.
With the second way, the tester can read data while the test runs.

#### 3. Worked Example

An invented test has the routine number `B345`. After the start it needs 2 s until its conditions are met, and then
12 s to run. The tester asks for the result every 5 s.

| Time | Tester sends | ECU answers | Test sequence |
|---|---|---|---|
| 0 s | `31 01 B3 45` | `71 01 B3 45`, accepted | Demand flag is set |
| up to 0.1 s | | | Next 100 ms run sees the flag |
| 2 s | | | Init call, then the first run call 0.1 s later |
| 5 s | `31 03 B3 45` | "running" | Test runs |
| 10 s | `31 03 B3 45` | "running" | Test runs |
| 14 s | | | Test returns "OK", then exit call |
| 15 s | `31 03 B3 45` | "finished", result OK | Idle |

How often was the test function called in state run? Once every 100 ms for 12 s, so about **120 times**. Each
call may only do a small step.

How long did Dcm work on it? Four requests, and each needs only a short function. No NRC `78` was necessary for the
12 s.

One detail of the standard is important for every tester that works in a non-default session: the session ends when S3
runs out. R19-11 sets S3 to 5 s. The requests every 5 s are too close to this limit, so a real tester also sends
TesterPresent.

#### 4. Elsewhere

The test sequence can also live in the tester. The ECU then offers only simple controls, such as "move this actuator" and "read this
signal". The factory can change the sequence without new ECU software. But each step now depends on the speed
of the diagnostic connection, and every tester must know the correct order. A sequence inside the ECU works the
same way in the factory and in the workshop.

**Related**
- [03 · UDS services](03_uds_services.md)
- [05 · Diagnostic application layer](05_diagnostic_application_layer.md)
- [Fault management](../../09_Fault-Management/README.md)
- [UDS and OBD](../../../../../03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD/README.md)
- [Diagnostic stack, general topic](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
