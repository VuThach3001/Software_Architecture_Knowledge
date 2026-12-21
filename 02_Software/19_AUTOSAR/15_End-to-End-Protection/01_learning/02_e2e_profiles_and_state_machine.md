---
id: ar-end-to-end-protection-n-02-e2e-profiles-and-state-machine
title: E2E profiles and state machine
kind: concept
packages: [NeoE2EServices, NeoComVeh, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_E2ELibrary, section: "7.1, 8.2.2.1, 8.2.2.2, 8.2.2.3, 8.2.2.4, 8.2.9.1, 8.2.9.2, 8.2.9.4, 8.3.2.1, 8.3.2.4, 8.3.2.5, 8.3.2.6, 8.3.9.1, 8.3.9.2, 11.2, 11.3" }
    - { release: R4.2.2, document: SWS_E2ELibrary, section: "7.2, 7.3, 7.4, 7.4.1, 7.4.2, 7.5, 7.6, 7.7, 7.8, 7.8.1, 7.8.2" }
  code:
    - { package: NeoE2EServices, path: "NeoE2EServices/E2E" }
    - { package: configuration_output, path: "_neoout/E2E_P02.c" }
    - { package: configuration_output, path: "_neoout/E2E_P02.h" }
    - { package: configuration_output, path: "_neoout/E2E_Prv_P02.h" }
    - { package: configuration_output, path: "_neoout/E2E_SM.c" }
    - { package: configuration_output, path: "_neoout/neo_E2EWP_P02.c" }
    - { package: configuration_output, path: "_neoout/neo_E2EWP_P07.c" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_MonPduErr/neocomscl_monpduerr_e2e.c" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_MonPduErr/neocomscl_monpduerr.c" }
status: draft
---

# Cornell Notes

## Topic: E2E profiles and state machine

### Cue Column
- Which fault does each control field find?
- Why can a message with a correct CRC still be wrong for this receiver?
- What does the state machine add to the check of a single message?
- Why can a large counter tolerance hide a message that goes backwards?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Sender data"] --> B["Protect<br/>counter + data ID + CRC"]
  B --> C["Buses, gateways,<br/>drivers, memory"]
  C --> D["Check<br/>one message"]
  D --> E["State machine<br/>last few checks"]
  E --> F["Receiver uses<br/>or rejects data"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef lib fill:#e6d9ff,color:#302448
  classDef bus fill:#e0e0e0,color:#222222
  class A,F app
  class B,D,E lib
  class C bus
```
*Everything in the grey part may fail. The two ends still notice, because they share the same rules.*

**End-to-end (E2E) protection** adds control fields at the sender and evaluates them at the receiver.
The path between them does not have to be trusted. An **E2E profile** is a fixed combination of
such fields. The library detects faults only. The caller must react to them.

| Control field | What it finds |
|---|---|
| **CRC** | Changed bits |
| **Counter**, incremented for every message | Repeated, lost or reordered messages, and a sender that stopped |
| **Data ID**, a number known to both ends and included in the CRC | A message that belongs to somebody else |
| **Regular check** by the receiver | Missing or late messages. The receiver must also call the check when nothing new arrived. |

##### The common profiles

| Profile | CRC | Counter | Data ID | Recommended length limit between ECUs |
|---|---|---|---|---|
| 1 | CRC-8 (`0x1D`) | 4 bits, 0 to 14 | 16 bits | 32 bytes |
| 2 | CRC-8H2F (`0x2F`) | 4 bits, 0 to 15 | 8 bits, from a list of 16 | 32 bytes |
| 4 | CRC-32P4 | 16 bits | 32 bits, transmitted | 4 kB |
| 5 | CRC-16 | 8 bits | 16 bits | 4 kB |
| 6 | CRC-16, plus a length field | 8 bits | 16 bits | 4 kB |

R19-11 also has profiles 7, 11 and 22. Its library specification describes the functions and moves the
protocol to a separate foundation document. The layouts here come from R4.2.2.

##### Profile 2 in detail

The CRC is byte 0. The counter is the low half of byte 1. The Data ID is not sent. Sender and
receiver hold the same list of 16 IDs, and the counter selects the entry. The CRC
covers byte 1 to the last byte, followed by the selected ID. If a foreign message matches by
chance once, it should fail in one of the next cycles, when another ID is used.

The check reports one status per call:

| Status | Meaning |
|---|---|
| `INITIAL` | First valid message. There is no earlier counter to compare. |
| `OK` / `OKSOMELOST` | Counter is one step ahead / further ahead, but within the tolerance. |
| `REPEATED` / `NONEWDATA` | Same counter again / nothing arrived. |
| `WRONGCRC` | Changed data or wrong ID. |
| `WRONGSEQUENCE` | The jump is larger than the tolerance. |
| `SYNC` | Valid again after a disturbance, but still being confirmed. |

##### The counter tolerance

The configuration gives an **initial tolerance**. Every check call raises it by one, up to 15, and an accepted
message resets it. So after a gap a larger jump is allowed.

The counter wraps from 15 to 0, so a step back looks like a large step forward. Take an invented
initial tolerance of 10, which is 11 at the next check:

- From 6 back to 2: 2 − 6 + 16 = 12. This is above 11 and gives `WRONGSEQUENCE`.
- From 6 back to 1: 1 − 6 + 16 = 11. This is accepted as `OKSOMELOST` with 10 lost messages.

The larger the tolerance, the more backward steps are accepted.

##### From one message to a verdict

The **state machine** counts good results and errors in a window of recent checks.

| State | Use the data? | Leaves the state when |
|---|---|---|
| `NODATA` | No | A result arrives that is neither an error nor "no new data" |
| `INIT` | No | Enough good results lead to `VALID`, too many errors to `INVALID` |
| `VALID` | Yes | Too many errors or too few good results lead to `INVALID` |
| `INVALID` | No | Few enough errors and enough good results lead to `VALID` |

#### 2. In the Reference Package

The library is generated with profiles 1, 2, 4, 5, 6, 7, 11, 22 and 44 and with the state machine.
Profile 44 is not in the R19-11 library specification. The linker map tells another story: of all
these, only **profile 2** functions are in the image. A generated file with two sample configurations for
profile 7 is not in the image either.

`_neoout/neo_E2EWP_P02.c` holds 17 configurations: nine received and eight transmitted signal groups.

##### The receiver has its own check

The receive path does not call `E2E_P02Check`. A function in `NeoComVeh/NeoComScl_MonPduErr` reuses the
library's CRC and counter helpers and adds rules of its own for the counter. The other differences are:

| Point | Standard (release) | This package |
|---|---|---|
| First counter value sent by `E2E_P02Protect` | 1 (R4.2.2) | 0, because it increments after writing |
| Code for `REPEATED`, `OKSOMELOST`, `WRONGSEQUENCE` | `0x08`, `0x20`, `0x40` (R19-11) | `0x05`, `0x06`, `0x07` |
| Verdict over several messages | `E2E_SMCheck` | An error monitor of the package, with debouncing |

Because the codes differ, always compare a status with its symbolic name.

`E2E_SMCheck` has no caller. The package's monitor sorts each status into *good*,
*CRC or initial*, *counter* or *timeout*. For these nine messages it also merges the result of an independent
second monitoring level.

#### 3. Worked Example

A message has five bytes. The payload is `10 27 05`. The invented ID list is
`ID[n] = (17 × n + 5) mod 256`. The CRC is CRC-8H2F: polynomial `0x2F`, start value `0xFF`,
XOR value `0xFF`. For counter 4 the ID is 17 × 4 + 5 = 73 = `0x49`. The CRC runs over
`04 10 27 05 49` and gives `B6`. The sender transmits `B6 04 10 27 05`.

![One message is protected, damaged on the bus, checked and rejected](assets/02_e2e_profiles_and_state_machine-one-protected-message.svg)
*One changed bit is enough: the receiver computes `03`, compares it with `B6` and rejects the message.*

Now follow five receptions. Message 5 is lost and message 7 is damaged. The state machine uses a
window of five, needs two good results, and tolerates one error. The initial counter tolerance is 2.
All these values are invented. The old profile mapping is used, where `INITIAL` counts as good.

| Received | Counter step | Status | Lost | Good / errors in window | State |
|---|---|---|---|---|---|
| `90 03 10 27 05` | none | `INITIAL` | 0 | 0 / 0 | `NODATA` → `INIT` |
| `B6 04 10 27 05` | 1 | `OK` | 0 | 1 / 0 | `INIT` |
| `EE 06 10 27 05` | 2 | `OKSOMELOST` | 1 | 2 / 0 | `VALID` |
| `20 07 11 27 05` | not checked | `WRONGCRC` | – | 2 / 1 | `VALID` |
| `1E 08 10 27 05` | 8 − 6 = 2 | `OKSOMELOST` | 1 | 3 / 1 | `VALID` |

The fourth message carries CRC `20`, but the receiver computes `95`. Its counter is not trusted, so
the last valid counter stays 6. The next message therefore reports one lost message. A second damaged message
directly after the first would have given two errors and `INVALID`.

`VALID` does not mean that this message is good. In row four the state is `VALID`, yet the
new bytes are damaged. The receiver needs both the status and the state.

#### 4. Elsewhere

- **Profiles 5 and 6:** a 16-bit CRC and an 8-bit counter for longer data. Profile 6 adds a length for data
  of variable size.
- **Smaller tolerance:** with an initial tolerance of 1 or 2, small backward steps show up as
  `WRONGSEQUENCE`. The cost is more rejected data after real losses.
- **Bus protection only:** CAN and FlexRay have their own CRC. It ends at the controller and
  cannot see an error in a gateway, a buffer or COM.
- **Message authentication:** E2E finds accidents, not attacks.

**Related**
- [01 · CRC library](01_crc_library.md)
- [03 · E2E transformer](03_e2e_transformer.md)
- [COM](../../08_Communication-Stack/01_learning/02_com.md)
- [Protected communication in the reference package](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/07_Protected-Communication/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
