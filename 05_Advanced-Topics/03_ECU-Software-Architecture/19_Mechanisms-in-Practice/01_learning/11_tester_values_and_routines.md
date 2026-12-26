---
id: ecu-mechanisms-in-practice-n-11-tester-values-and-routines
title: Tester values and routines
kind: concept
packages: [NeoComDia, NeoDiaApl, NeoDiaBas, NeoComEOL, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.3.4.6, 7.4.4.3, 7.4.4.6.3, 7.5.1.3, 7.5.1.8, 7.5.2.6, 7.5.2.15" }
  code:
    - { package: NeoComDia, path: "NeoComDia/DcmDspUDS_RDBI" }
    - { package: NeoComDia, path: "NeoComDia/DcmDspUDS_RC" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_DID" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_RC" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoSignals_Std" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_DspUds.c" }
  ref:
    - { title: "ISO 14229-1 Road vehicles - Unified diagnostic services (UDS) - Part 1: Application layer" }
status: reviewed
---

# Cornell Notes

## Topic: Tester values and routines

### Cue Column
- How do I calculate the answer bytes of a DID before I test it?
- When is a table row enough, and when do I need an own read function?
- Why does a routine answer "please wait" although nothing is wrong?
- What does a negative response code tell me about the place to look at?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant T as Tester
  participant D as Dcm, fast task
  participant S as Test, slow task
  T->>D: start routine
  D->>S: order stored
  D-->>T: response pending
  S->>D: order accepted
  D-->>T: started
  T->>D: request results
  D-->>T: running, later finished
```
*A routine needs two tasks. The fast task talks to the tester, the slow task does the work.*

A tester asks two kinds of questions. "What is the value?" uses a *data identifier* (DID), a number of two bytes, with
service 0x22. "Do something" uses a *routine identifier* (RID) with service 0x31.

A value is usually ready at once. The software finds the variable, converts it and sends the bytes. A routine takes time, so it has three
requests: start, stop and request results. The answer to "start" only means "accepted". It does not mean "passed".

A positive answer repeats the service number plus 0x40. A negative answer is always three bytes: `7F`, the service, and a
*negative response code* (NRC).

General topic: [Diagnostic Stack](../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md).

#### 2. In the Reference Package

| Part | Package or file |
|---|---|
| Service handlers of Dcm | `NeoComDia` |
| Own read functions, routine functions and their configuration | `NeoDiaApl` |
| Signal table with shared read function | `NeoDiaBas` |
| Long tests in a slower task | `NeoComEOL` |
| Generated DID and routine tables | `_neoout/Dcm_Lcfg_DspUds.c` |

##### From the DID to the bytes

1. Dcm checks the service: known, session, security, mode (7.4.4.3).
2. The handler checks the length and looks for the DID in the generated table (7.5.2.6).
3. The entry leads to a data source.
4. The source delivers the value in the scaling of the tester.

| | Row in the signal table | Own read function |
|---|---|---|
| Good for | One variable with a linear conversion | Several values, collected bits, data from a memory block |
| You deliver | Variable, type, factor, offset, length | C function and its configuration |
| Byte order | Done by shared code | Your job |
| Typical mistake | Internal scaling forgotten in the factor | Low byte first, or wrong length |

Write a function only if the table cannot describe the value.

##### A routine with a slow worker

The functions for start, stop and results run in the task of Dcm. They must return quickly. A function that waits in a loop
blocks everything else in this task. The general pattern splits the work:

1. The start function stores an order and returns `DCM_E_PENDING`.
2. Dcm calls it again in the next cycle (7.5.1.8).
3. The slow task sees the order, checks the conditions and writes "accepted" or "refused".
4. The start function sees this answer and returns it.

If this takes too long, Dcm sends NRC 0x78, "response pending", by itself (7.3.4.6). The function does nothing for it. The number of these messages can
be limited. At the limit, Dcm calls the function one last time with `DCM_CANCEL` and sends NRC 0x10 (7.5.1.8). At this call, the start function
withdraws the order, because the tester no longer waits for it.

##### Access

A service, a DID or a routine can need a certain session, a security level or a role. This is configuration, and Dcm checks it
before your function runs. Who may use which number is part of the security concept of a project. Ask its owner if a request
is refused for this reason.

##### Common negative response codes

| NRC | Meaning in ISO 14229-1 | Look first at |
|---|---|---|
| 0x10 | General reject | Error returned without a specific code (7.5.1.3), or limit of 0x78 reached? |
| 0x11 | Service not supported | Service table of this connection |
| 0x12 | Sub-function not supported | Does the routine have a stop or result entry? |
| 0x13 | Wrong length or format | Count the bytes of the request |
| 0x14 | Response too long | Sum of all DID lengths |
| 0x22 | Conditions not correct | The condition that the function checks |
| 0x24 | Wrong order of requests | Result or stop before start? |
| 0x31 | Request out of range | Number in the generated table? Session of this number? Option bytes? |
| 0x33 | Security access denied | The security concept |
| 0x78 | Response pending | No error. Wait for the final answer |
| 0x7E, 0x7F | Not in this session (sub-function, service) | Active session, and its time-out |

One trap: a wrong session gives 0x7F for the whole service, but 0x31 for a single DID or routine (7.4.4.3, 7.5.2.6, 7.5.2.15).

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| Value is wrong by a constant factor | Scaling of the variable | The factor must include the internal scaling |
| Value is very large and jumps | Swap the two bytes by hand | Low byte was sent first |
| New DID gives 0x31 | Generated table | The entry was not built, or its condition is false |
| Value is right but old | Task that writes the variable | The source is not updated |
| Several DIDs asked, one is missing | Ask for this DID alone | Unsupported DIDs are left out if others are valid |
| No answer at all | Send the request to one ECU only | Some NRCs are not sent after a request to all ECUs (7.4.4.6.3) |
| Start is positive, nothing happens | Request the results | "Accepted" is not "finished" |

#### 3. Worked Example

All names and numbers are invented, also the identifiers.

##### Read DID 0x2A10, fan speed

| Item | Value |
|---|---|
| Variable `FanDemo_nFan` | unsigned 16 bit, 0.2 rpm per bit |
| Tester | 2 bytes, 0.5 rpm per bit, high byte first |
| Speed now | 1,830 rpm |

1. Variable: 1,830 / 0.2 = 9,150.
2. Factor from variable to tester: 0.2 / 0.5 = 0.4.
3. Tester value: 9,150 × 0.4 = 3,660 = 0x0E4C.
4. Answer to `22 2A 10`: `62 2A 10 0E 4C`.
5. Check: 3,660 × 0.5 = 1,830 rpm.

A signal table often stores the factor as an integer and a right shift. With shift 14: 0.4 × 16,384 = 6,553.6, rounded 6,554.
Then 9,150 × 6,554 / 16,384 = 3,660.2, and the shift cuts it to 3,660. With 6,553 the result is 3,659.7, cut to 3,659. This is one bit too small. So round the factor, and use a 32-bit intermediate value.

With swapped bytes the tester reads 0x4C0E = 19,470. This is 9,735 rpm.

##### Start routine 0x3A01, fan test

Dcm runs every 10 ms. P2, the limit for the first answer, is 50 ms, and Dcm keeps a reserve of 20 ms. After an NRC 0x78 the limit
is 5 s. The slow task `NeoTask_Demo_100ms` runs next at 70 ms.

| Time | Tester sends | ECU answers | Inside |
|---|---|---|---|
| 0 ms | `31 01 3A 01` | | Order stored, function returns pending |
| 30 ms | | `7F 31 78` | 50 − 20 = 30 ms are over |
| 70 ms | | | Slow task checks the conditions and accepts |
| 80 ms | | `71 01 3A 01` | Next Dcm run sees "accepted" |
| 1.0 s | `31 03 3A 01` | `71 03 3A 01 83` | 0x83 = running, movement seen |
| 3.0 s | `31 03 3A 01` | `71 03 3A 01 86` | 0x86 = finished, good |

To stop earlier, the tester sends `31 02 3A 01` and gets `71 02 3A 01`. [Note 12](12_actuator_and_end_of_line_tests.md) explains the result byte and
the test itself.

The start function is called at 0, 10, ... 80 ms. These are 9 short calls, and none of them waits:

```c
Std_ReturnType FanDemo_TestStart(Dcm_OpStatusType op, Dcm_NegativeResponseCodeType *nrc)
{
    if (op == DCM_INITIAL) { FanDemo_cntOrder++; }
    if (op == DCM_CANCEL)  { FanDemo_cntCancel = FanDemo_cntOrder; return E_OK; }
    if (FanDemo_cntSeen != FanDemo_cntOrder) { return DCM_E_PENDING; }
    if (FanDemo_stCheck != FANDEMO_ACCEPTED) {
        *nrc = DCM_E_CONDITIONSNOTCORRECT;      /* 0x22 */
        return E_NOT_OK;
    }
    return E_OK;
}
```

All counters start at 0, so the first order has the number 1. The slow task reads the order number once at its start. It checks the conditions, writes
`FanDemo_stCheck` and then writes this number to `FanDemo_cntSeen`. Each variable has only one writer.

The slow task compares the order number with `FanDemo_cntCancel` in each run. It does not start a cancelled order, and it ends a test that belongs to a
cancelled order. A new start directly after a cancel gets the next number, so it is a normal new order. [Note 14](14_share_data_between_tasks_and_cores.md)
explains why the order of the two writes counts.

If the slow task accepts before the Dcm run at 20 ms, the tester sees no 0x78. So the same routine sometimes shows it and sometimes not.

#### 4. Elsewhere

In AUTOSAR with components, Dcm calls a port of a software component through the RTE.

A second way is to accept the start at once and to report a refused condition later in the result. The tester then never waits, but it must always read the result.

**Related**
- [02 · From raw value to physical value](02_raw_value_to_physical_value.md)
- [13 · OBD values and support bits](13_obd_values_and_support_bits.md)
- [Integration Recipes](../../15_Integration-Recipes/README.md): which files to change for a new DID
- [Diagnostic Communication](../../11_Basic-Software/08_Diagnostic-Communication/README.md)
- [UDS and OBD](../../../../03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
