---
id: ecu-mechanisms-in-practice-n-03-signal-quality-and-substitute-values
title: Signal quality and substitute values
kind: concept
packages: [NeoComVeh, NeoSigQly, NeoDSMBas, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_COM, section: "7.3.1.4, 7.3.4.2, 7.3.6.1" }
    - { release: R19-11, document: SWS_RTE, section: "4.3.1.7, 4.3.1.12, 4.3.8, 5.6.22" }
  code:
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_NetMtrx" }
    - { package: NeoSigQly, path: "NeoSigQly/NeoSigQly_Srv" }
    - { package: NeoDSMBas, path: "NeoDSMBas" }
    - { package: configuration_output, path: "_neoout" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/neomsgcp/neomsgcp_copy.c" }
status: reviewed
---

# Cornell Notes

## Topic: Signal quality and substitute values

### Cue Column
- Why can a receiver not see from the number that it is a substitute?
- Who sets the quality, and who judges it?
- Which two sources can a substitute value have?
- What can happen if I read value and quality at different moments?
- Is a bad quality the same as a stored fault?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  state "Start value" as S
  state "OK" as O
  state "Frozen: last value held" as F
  state "Replacement" as R
  [*] --> S
  S --> O: first good frame
  O --> F: next frame is late
  F --> O: good frame
  F --> R: time-out, or raw value says error
  S --> R: time-out, or raw value says error
  O --> R: raw value says error
  R --> O: good frame
```
*The quality of one received signal. The state tells how the value was made. A good frame is a frame with a raw value in the range.*

A bus signal can stop, be out of range, or not exist yet after the start. The application still needs a number in every cycle. So
the software writes a **substitute value**, a fixed number that is acceptable for a while.

The problem: a substitute looks like a real value. If the substitute is 30 % and the sender really asks for 30 %, both numbers
are 300. The **signal quality** is the second piece of information. It says how the number was made.

Two jobs are separate. The **provider** knows the source, so it sets the value and the quality. The **receiver** knows the
purpose, so it decides whether this quality is good enough.

General topic: [Communication Stack](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/README.md).

#### 2. In the Reference Package

##### Who takes part

| Package | Role |
|---|---|
| `NeoComVeh` | Provider for bus signals: monitors the PDU, checks the range, writes value and quality |
| `NeoSigQly` | Defines quality states for application signals, and functions to set, test and copy them |
| `NeoDSMBas` | Accepts a quality as a reason to block a function |

`NeoSigQly` and `NeoDSMBas` use **different number scales**. Never compare a number of one scale with a constant of the other. This
note uses the state names of `NeoSigQly` in words.

##### What is configured, what is generated

The mapping file in `NeoComVeh/NeoComScl_NetMtrx` holds, for each signal, the raw values that mean "not good", the
substitute value, the start value and the name of the quality. The generator writes one conversion function per PDU into `_neoout`.
The branches of this function are the states.

##### The provider, step by step

The first question with the answer "yes" decides:

1. **Is the time-out over?** Then the substitute value is written, also if no frame ever came. The quality is *replacement*.
2. **Has no frame arrived since the start?** Then the variable keeps its start value. The quality is *start value*.
3. **Is the next frame late?** For a short gap the last value can stay. The quality is *frozen*.
4. **Is the raw value out of range?** Then the substitute value is written, although the frame arrived. The quality is
   *replacement*. A project can first wait for several bad frames.
5. **Otherwise** convert ([note 02](02_raw_value_to_physical_value.md)), write the value, and set the quality *OK*.

The time-out belongs to the **PDU**, so all its signals fail together. The range check belongs to the **signal**, so its neighbours
stay OK.

##### Two sources of a substitute value

The number can come from two places in the configuration:

| Source | Typical use |
|---|---|
| **Evaluation** of the signal | A frame arrived, but the raw value means "error", "not available" or is out of range |
| **Start value** of the variable | No usable frame: before the first reception, or after a time-out |

"The sender says error" and "the sender is silent" can need different reactions. If both shall be equal, you must change both.
[Note 01](01_why_a_change_has_no_effect.md) shows what happens if you change only one.

##### Choose the number

| Kind | Advantage | Danger |
|---|---|---|
| Credible value, such as 30 % | A receiver that ignores the quality still gets something harmless | Nobody sees in a measurement that it is a substitute |
| Marker outside the range, such as the largest number of the type | Easy to see | A receiver that only limits the value turns it into 100 % |

In both cases the receiver needs the quality. Ask the owner of the function which number is harmless. For a cooling fan "more" may be
the careful direction, for a heater it is "less".

##### Read value and quality together

Value and quality are often two variables, read one after the other. Between the two reads, the provider can change both, for
example from (450, OK) to (300, replacement):

| The receiver reads | It gets | Consequence |
|---|---|---|
| Quality first, then value | 300, OK | The substitute is used like a real request |
| Value first, then quality | 450, replacement | A good value is refused for one cycle |

The first case is the worse one. But "value first" is no cure: when the signal comes back, from (300, replacement) to (500, OK), it
gives 300 with OK. A receiver that interrupts the provider between its two writes has the same problem.

Cures: let the task copy both at its start, or protect the pair while it is written and read. One structure for both helps only if
it is copied as a whole, without interruption. [Note 14](14_share_data_between_tasks_and_cores.md) compares them. Reading a variable twice in one function is also risky.

##### How a receiver uses it

1. Read value and quality once, as a pair.
2. Compare the quality with the states that **this** purpose accepts.
3. If it is accepted, use the value. If not, use your own fallback, and do not learn or store anything from this value.
4. Pass a suitable quality on with your own result.
5. Avoid a jump when the value comes back, for example with a ramp.

##### Quality is not a fault

Quality answers "may I use this number now?". It changes at once. A fault check answers "is something broken?". It has a debounce time
and a memory. A replaced value without a stored fault can be normal. [Note 04](04_from_bad_signal_to_stored_fault.md) follows the
fault, and [note 05](05_find_what_blocks_a_function.md) follows the blocked function.

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| Value is constant, quality *start value* | Bus trace, state of the reception | No frame came, and the time-out monitoring has not started |
| Value is constant, quality *replacement*, frames arrive | Raw value | The sender transmits "error", or the range is wrong |
| All signals of one PDU are replaced | The PDU on the bus | Time-out |
| Value changes to the substitute for a short time | Distance between two frames | The time-out is too short for the real gaps |
| Value is constant, quality *OK* | Raw value over a longer time | The sender repeats an old value; the quality cannot see this |
| Function uses a substitute like a real value | Code of the receiver | It reads only the value, or an inconsistent pair |

#### 3. Worked Example

All names and numbers are invented. `Demo_Climate_01` comes every 100 ms, and its time-out is 500 ms. `FanDemo_rReq` has 0.1 % per bit, so
internal = raw × 5. The quality is `FanDemo_rReq_Sq`. In this example a frame is "late" after 150 ms, and both substitute sources
hold 300. The ECU starts at 0 ms.

| Time | Event | `FanDemo_rReq` | Quality |
|---:|---|---:|---|
| 0 ms | Start, no frame yet | 300 | Start value |
| 80 ms | Frame, raw 90 | 90 × 5 = 450 | OK |
| 180 ms | Frame, raw 60 | 60 × 5 = 300 | OK |
| 280 ms | Frame, raw 90, then the sender stops | 450 | OK |
| 430 ms | 280 + 150: frame is late | 450 | Frozen |
| 780 ms | 280 + 500: time-out | 300 | Replacement |
| 1080 ms | Frame, raw 255 "not available" | 300 | Replacement |
| 1180 ms | Frame, raw 100 | 100 × 5 = 500 | OK |

Look at the four rows with 300. The number is the same, but there are three different qualities. At 180 ms it is a real request.

**Two receivers** read the pair at 500 ms, when the last frame is 500 − 280 = 220 ms old:

| Receiver | Accepts | At 500 ms (450, frozen) | At 800 ms (300, replacement) |
|---|---|---|---|
| Fan control | OK, frozen | Uses 450 | Uses its own fallback |
| Learning function | OK | Waits | Waits |

**The return.** At 1180 ms the request goes from 300 to 500, which is 20 %. With a ramp of 10 % per second the fan needs
20 / 10 = 2 s. Without the ramp it jumps.

#### 4. Elsewhere

AUTOSAR has the same ideas with other names:

| Question | Com | RTE |
|---|---|---|
| Before the first reception | `ComSignalInitValue` (SWS_COM 7.3.1.4) | Status "never received", if configured (SWS_RTE 4.3.1.12) |
| Time-out | Keep the value, or replace it by the init value or by a separate substitution value (7.3.6.1) | Status "outdated" (4.3.1.7) |
| Sender says "invalid" | Notify and keep the last valid value, or replace it by the init value (7.3.4.2) | Status "invalid" |
| Out of range | – | Range check, for example ignore, limit, or use the init value (4.3.8) |

With implicit reading, the RTE gives a runnable a copy of the status
together with the data (5.6.22). This solves the problem of the wrong pair.

**Related**
- [Fault Management](../../11_Basic-Software/09_Fault-Management/README.md) · [Libraries](../../11_Basic-Software/16_Libraries/README.md)
- [Com Services](../../11_Basic-Software/04_Com-Services/README.md) · [End-to-End Flows](../../13_End-to-End-Flows/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
