---
id: ecu-mechanisms-in-practice-n-12-actuator-and-end-of-line-tests
title: Actuator tests and end-of-line tests
kind: concept
packages: [NeoDiaBas, NeoComEOL, NeoDiaApl, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.3.4.14, 7.5.2.14, 7.5.2.15" }
  code:
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoATS_Std" }
    - { package: NeoComEOL, path: "NeoComEOL/NeoBasSvrAppl_St" }
    - { package: NeoComEOL, path: "NeoComEOL/NeoBasSvrAppl_StSdTSel" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_RC" }
    - { package: configuration_output, path: "_neoout/neoats_auto_conf.c" }
  ref:
    - { title: "ISO 14229-1 Road vehicles - Unified diagnostic services (UDS) - Part 1: Application layer" }
status: reviewed
---

# Cornell Notes

## Topic: Actuator tests and end-of-line tests

### Cue Column
- Where does a test value replace the normal value?
- Who takes the test value back, and what if the tester disappears?
- Which states does a multi-step test need?
- How can one byte say "running", "good", "bad" and "why"?
- What proves that the actuator really moved?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  [*] --> Check: start request
  Check --> Move: conditions are met
  Check --> End: refused
  Move --> End: stop or condition lost
  Move --> Wait: test value is set
  Wait --> Evaluate: reaction is stable
  Wait --> Evaluate: test time is over
  Wait --> End: stop or condition lost
  Evaluate --> End: verdict is stored
  End --> [*]: value is given back
```
*Five states. Every way out goes through "End", because only "End" gives the actuator back.*

An **actuator test** sets one output to a value that a tester chooses. A person watches the reaction. An **end-of-line test** does more: it checks conditions, moves the
actuator, measures the reaction and gives a verdict.

Both use the same trick. The normal control is not stopped. It calculates its value in every cycle. Just before the output, a *selector* chooses between
the normal value and the test value:

```c
r = FanDemo_rCtl;                            /* normal control, always calculated */
if (FanDemo_flgTest) { r = FanDemo_rTest; }  /* selector */
FanDemo_WriteOutput(FanDemo_Limit(r));       /* limits hold for both */
```

So the way back is simple. When the flag is cleared, the next run uses the normal value.

A test moves real parts. Its conditions protect people and hardware, so they belong to the safety concept of a project.

#### 2. In the Reference Package

| Part | Package | Job |
|---|---|---|
| Service for test values | `NeoDiaBas`, folder `NeoATS_Std` | Holds the test values, answers the drivers |
| Test sequence | `NeoComEOL` | State machine and table of end-of-line tests |
| Routine functions | `NeoDiaApl` | Connect tester requests with a test |

##### How the value gets to the output

1. The device describes its test value in a configuration file: name, limits and scaling.
2. A generator collects all descriptions. It gives each test value a number and writes a table and a report.
3. A routine or a test sequence hands a value and this number to the service. The service checks the limits and stores the value.
4. The driver asks the service in each run: "Is there a test value for me?"
5. If yes, the value replaces the normal one. If not, nothing changes.

A generated number belongs to one build. Use the name where you can, and compare a stored number with the report after each build.

##### General design advice: give the value back

Plan each of these events before you write code:

| Event | Design rule |
|---|---|
| Normal end | The last state gives the value back |
| Time limit | A timer outside the sequence also ends the test |
| Stop request | The stop function works in each state |
| Session change | The change ends the test, on the same path as a stop |
| Tester is gone | The session ends after a time without requests (7.3.4.14). Then the rule for a session change applies |
| Condition is lost | Check the conditions in each run, not only at the start |
| Second test for the same actuator | Refuse it, or let it wait |
| Reset of the ECU | Keep the test value only in RAM, so that a restart is always normal |

Two time limits are useful. The sequence has a short one. The service that holds the value has a longer one, and it works without the sequence.

##### General design advice: the state machine

| State | Job | Common mistake |
|---|---|---|
| Check | Test the conditions, remember the start values | Conditions are checked only here |
| Move | Set the test value, start the timer | Timer starts at the request, not at the movement |
| Wait | Compare the reaction in each run | One good sample is enough |
| Evaluate | Write verdict and reason | "Bad" without a reason |
| End | Give the value back, close the result | An error path jumps over it |

One step per run is enough. The slow task calls the state machine, does a little work and returns. [Note 11](11_tester_values_and_routines.md)
shows how the start request reaches the slow task.

##### General design advice: evidence for a verdict

A verdict "good" needs evidence from *this* run of the test:

1. Start with "no verdict", never with "good".
2. Measure before the command. If the part already stands at the target, a movement cannot be seen.
3. Count only samples that are newer than the command.
4. Use a feedback that does not come from the command itself. The duty cycle that you wrote proves nothing. A speed or a position does.
5. Check that the test value was active during the complete measurement.
6. Store the evidence next to the verdict, so that the tester can see it.
7. Test the test: unplug the actuator. The result must be "bad".

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| Start is refused | The list of conditions, one by one | One condition is false |
| Accepted, but the part does not move | Output value after the selector | The value is not active, or a limit changes it |
| Moves, then stops too early | The two time limits | The shorter limit ends the value |
| Wrong part moves | Number in the report of this build | An old number was used |
| Part stays in the test position | Which exit was used? | The exit did not pass through "End" |
| Verdict changes from run to run | Start position, and number of samples | Different starting point, or no stable time |

#### 3. Worked Example

All names and numbers are invented. Routine 0x3A01 tests the fan of `FanDemo`. The state machine runs in `NeoTask_Demo_100ms`, one state change per run.

| Item | Value |
|---|---|
| Conditions | Louvre flap open, fan at rest (below 50 rpm), no other test |
| Test value | 60 % = 600 (0.1 % per bit) |
| Expected speed | 1,800 rpm ± 10 %, so 1,620 to 1,980 rpm |
| Stable time | 5 runs in a row in this band |
| Limit of the sequence | 7 s after "Move" |
| Limit of the value service | 11 s |
| Movement seen | Speed above 250 rpm |

The fan gains 90 rpm per run and stays at 1,830 rpm. Run 1 is at 0 s.

| Run | Time | State | What happens |
|---|---|---|---|
| 1 | 0.0 s | Check | Flap open, 0 rpm |
| 2 | 0.1 s | Move | Value 600 is set |
| 5 | 0.4 s | Wait | 3 × 90 = 270 rpm, movement seen |
| 20 | 1.9 s | Wait | 18 × 90 = 1,620 rpm, first run in the band |
| 24 | 2.3 s | Wait | Fifth run in the band |
| 25 | 2.4 s | Evaluate | Good |
| 26 | 2.5 s | End | Value is given back, result is closed |

The test value was active from 0.1 s to 2.5 s, so for 2.4 s. Both limits are far away.

##### The result byte

| Bits | Meaning | Values |
|---|---|---|
| 0 and 1 | Phase | 0 not started, 1 aborted, 2 finished, 3 running |
| 2 and 3 | Verdict | 0 none, 1 good, 2 bad |
| 4 to 6 | Reason | 0 none, 1 time limit, 2 condition lost, 3 stop request, 4 session change, 5 no movement |
| 7 | Evidence | 1 = movement seen |

| Case | Calculation | Byte |
|---|---|---|
| Running, fan turns | 3 + 128 = 131 | 0x83 |
| Finished, good | 2 + 1 × 4 + 128 = 134 | 0x86 |
| Fan is unplugged | 2 + 2 × 4 + 5 × 16 = 90 | 0x5A |
| Fan turns, but only at 1,200 rpm | 2 + 2 × 4 + 1 × 16 + 128 = 154 | 0x9A |
| Stopped by the tester, fan was turning | 1 + 3 × 16 + 128 = 177 | 0xB1 |

"Good" without bit 7 would be 0x06. The code can never write this value, because "Evaluate" checks the evidence first. "Aborted" has no verdict. It is neither good nor bad.

The unplugged fan reaches the limit of 7 s. "Evaluate" looks at the evidence first and then writes "no movement", not only "time limit". This tells the mechanic more.

#### 4. Elsewhere

UDS also has a service for direct control, InputOutputControlByIdentifier (0x2F). In AUTOSAR R19-11 the tester can freeze a value, set it for a short time, and return control to the
ECU. Dcm itself takes control back when the session changes to the default session (7.5.2.14). It fits a single actuator. For a sequence with a verdict,
RoutineControl (7.5.2.15) fits better.

The sequence can also run in the tester. Then the ECU needs only simple controls, but each step depends on the diagnostic connection.

**Related**
- [08 · An actuator with position control](08_actuator_with_position_control.md)
- [09 · Power-stage faults and test pulses](09_power_stage_faults_and_test_pulses.md)
- [05 · Find what blocks a function](05_find_what_blocks_a_function.md)
- [Diagnostic Communication](../../11_Basic-Software/08_Diagnostic-Communication/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
