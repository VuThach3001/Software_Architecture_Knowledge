---
id: uds-and-obd-n-01-uds-services-and-sessions
title: UDS services and sessions
kind: concept
packages: [NeoComDia, NeoDiaApl]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.3.4.3, 7.3.4.6, 7.3.4.14, 7.3.4.15, 7.4.4.2, 7.4.4.6.3, 7.5.2.2, 7.5.2.5.2, 7.5.2.9, 7.5.2.15, 7.5.2.16, 7.5.2.24" }
  code:
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_DID" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_RC" }
  ref:
    - { title: "ISO 14229-1 Road vehicles - Unified diagnostic services (UDS) - Part 1: Application layer" }
    - { title: "ISO 14229-2 Road vehicles - Unified diagnostic services (UDS) - Part 2: Session layer services" }
    - { title: "UDS Knowledge Base, public documentation of an open-source UDS library", url: "https://uds.readthedocs.io/en/latest/pages/knowledge_base/service.html" }
status: reviewed
---

# Cornell Notes

## Topic: UDS services and sessions

### Cue Column
- How do I recognise a positive and a negative answer?
- What does the highest bit of a sub-function do?
- How long may the ECU wait before it answers?
- What ends a session?
- How do I decode a list of trouble codes with their status?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  Q["Request<br/>22 2A 10"] --> C{"Can the ECU<br/>do it?"}
  C -->|"yes"| P["Positive answer<br/>62 2A 10 + data"]
  C -->|"no"| N["Negative answer<br/>7F 22 + reason"]
  C -->|"not yet"| W["7F 22 78<br/>please wait"]
  W --> C
  classDef svc fill:#e6d9ff,color:#302448
  classDef ext fill:#e0e0e0,color:#222222
  class Q ext
  class C,P,N,W svc
```
*Every request ends in one of two ways. "Please wait" only gives the ECU more time.*

A workshop tester must talk to ECUs from many suppliers. **UDS** (Unified Diagnostic Services, ISO 14229) gives them one common
language. The tester is the client, the ECU is the server. The server speaks only when it is asked, with few exceptions.

##### Request and answer

The first byte is the **service identifier** (SID). A positive answer starts with SID + `0x40`. A negative answer has always three bytes: `7F`, the SID of
the request, and a **negative response code** (NRC).

Many services have a **sub-function** in the second byte. Only bits 0 to 6 select the function. Bit 7 means "do
not send a positive answer". So `3E 80` is `3E 00` without an answer. A negative answer can still come. After
a "please wait", the final answer comes in every case.

| NRC | Meaning | What to do |
|---|---|---|
| `11`, `12` | Service or sub-function not supported | Check the request against the diagnostic description |
| `13` | Wrong length or format | Count the bytes |
| `22` | Conditions not correct | Look at the vehicle state, for example speed or voltage |
| `31` | Request out of range | Check the identifier and the option bytes |
| `33` | Security access denied | The service needs an unlocked level |
| `78` | Response pending | Wait. This is not an error. |
| `7E`, `7F` | Sub-function (`7E`) or service (`7F`) not supported in the active session | Change the session first |

A request can go to one ECU (**physical** addressing) or to all (**functional** addressing). After a functional request, an ECU
stays silent instead of sending `11`, `12`, `31`, `7E` or `7F`.

##### Sessions and S3

A **session** is a mode that decides which services are allowed. After a start the *default session* (`01`) is active. `02` is
the programming session, `03` the extended session. Risky functions, for example actuator tests, usually need `03`.

The ECU must not stay in this state if somebody pulls out the tester. So the ECU has the timer **S3**. It runs only outside the default
session. It starts when an answer is finished and stops when a new request arrives. After 5 s without a request, the ECU returns to the
default session. The tester sends TesterPresent (`3E`) to prevent this, typically every 2 s.

##### P2 and P2*

**P2** is the time limit of the ECU for the first answer. It starts when the request has arrived. An ECU that needs longer sends NRC `78` before
P2 ends. Then the longer limit **P2\*** starts. The ECU may repeat this. The tester measures too, but from its own side. Its limits must be
longer, because the messages need time on the bus. Common values of the ECU are 50 ms and 5 s, and the answer to a session change reports the valid
values.

![A tester starts a routine. The ECU sends a pending response inside the first window and the final answer inside the second, longer window.](assets/01_uds_services_and_sessions-response-pending.svg)
*Each message from the ECU arrives inside its window. The numbers belong to the example in part 3.*

##### Important services

| Group | Services |
|---|---|
| Session and communication | `10` session control, `11` ECU reset, `27` security access, `28` communication control, `3E` tester present, `85` control DTC setting |
| Data | `22` read data by identifier, `2E` write data by identifier |
| Faults | `14` clear, `19` read DTC information |
| Actuators | `2F` input output control |
| Routines | `31` routine control: `01` start, `02` stop, `03` results |
| Download | `34` announces the transfer, `36` repeats once per block, `37` ends it |

- A **data identifier** (DID) has two bytes and names one record. One `22` request can ask for several DIDs.
- `28 01 01` tells an ECU to receive normal messages but not to send them. This keeps the bus free during programming.
- `85 02` stops the update of the trouble codes and their status, because silent neighbours would cause faults. `85 01` starts it again.
- Both settings end when the ECU returns to the default session.

##### Trouble codes and their status

A **DTC** (diagnostic trouble code) has three bytes in UDS, plus one status byte:

| Bit | Name | 1 means |
|---|---|---|
| 0 | testFailed | The last result was "failed" |
| 1 | testFailedThisOperationCycle | It failed at least once in this cycle |
| 2 | pendingDTC | It failed in this or the last completed cycle |
| 3 | confirmedDTC | The fault is confirmed |
| 4 | testNotCompletedSinceLastClear | No result since the last clear |
| 5 | testFailedSinceLastClear | It failed at least once since the last clear |
| 6 | testNotCompletedThisOperationCycle | No result in this cycle |
| 7 | warningIndicatorRequested | A warning lamp is requested |

The request `19 02 <mask>` returns every DTC for which *status AND mask* is not zero.

#### 2. In the Reference Package

`NeoComDia` contains the Dcm, which receives and answers the requests. `DcmCore_DslDsd` handles sessions and
times, and the `DcmDspUDS_*` folders contain the services. The functions behind identifiers and routines are mostly in `NeoDiaApl`.

- [DCM](../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/01_learning/02_dcm.md): the module and the order of its checks.
- [Session and service dispatch](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/08_Diagnostic-Communication/01_learning/02_session_and_service_dispatch.md): the way of one request.
- [Tester values and routines](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/19_Mechanisms-in-Practice/01_learning/11_tester_values_and_routines.md): how to add a DID or a routine.

#### 3. Worked Example

All identifiers, values and trouble codes are **invented**. Requests go to CAN identifier `0x7A0`, answers come from `0x7A8`. The bytes are shown without the
transport protocol. UDS sends the high byte first.

| Step | Tester | ECU | Meaning |
|---|---|---|---|
| 1 | `10 03` | `50 03 00 28 01 2C` | Extended session is active |
| 2 | `22 2A 10` | `62 2A 10 09 60` | Fan speed |
| 3 | `31 01 3A 01` | `7F 31 78` | Fan test: please wait |
| | | `71 01 3A 01` | Fan test has started |
| 4 | `19 02 09` | `59 02 FF A1 10 07 AF 4B 22 01 68` | Two trouble codes |

**Step 1.** `50` = `10` + `40`. P2 = `0x0028` = 40 ms. P2\* has a unit of 10 ms: `0x012C` = 300, so 3,000 ms.

**Step 2.** `0x0960` = 2,400. With 0.5 rpm per bit this is 1,200 rpm. For the unknown DID `2A 11` the answer would be `7F 22 31`.

**Step 3.** The routine first waits until the fan stands still.

| Time | Message | Check |
|---|---|---|
| 0 ms | `31 01 3A 01` | P2 ends at 40 ms |
| 35 ms | `7F 31 78` | In time. P2\* ends at 35 + 3,000 = 3,035 ms |
| 1,900 ms | `71 01 3A 01` | In time. S3 starts again. |

**Step 4.** The mask `09` = `0000 1001` asks for *testFailed* or *confirmed*. `FF` says that the ECU supports all eight status
bits. Then each DTC needs four bytes:

| DTC | Status | Bits set | Reading | AND `09` |
|---|---|---|---|---|
| `A1 10 07` | `AF` = `1010 1111` | 0, 1, 2, 3, 5, 7 | Present now, confirmed, lamp requested | `09` |
| `4B 22 01` | `68` = `0110 1000` | 3, 5, 6 | Confirmed earlier, not tested yet in this cycle | `08` |
| `C2 05 13` | `24` = `0010 0100` | 2, 5 | Only pending | `00`, not in the answer |

The answer has 3 + 2 × 4 = 11 bytes. One classic CAN frame has room for a message of at most 7 bytes, so the
[transport protocol](../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/08_can_transport_layer.md) splits it.

If the tester now sends nothing for 5 s, the ECU is back in the default session. A new `31 01 3A 01` can then get
`7F 31 7F` (service not allowed in this session) or `7F 31 31` (only this routine not allowed), although it worked before.

#### 4. Elsewhere

[OBD](02_obd_modes_and_readiness.md) is the smaller, older sister. The law fixes its content, and any tester can read it. [XCP](../../06_XCP/01_learning/01_commands_daq_and_stim.md)
reads any address many times per second, but needs the A2L file of the exact build. UDS offers prepared data with fixed
identifiers, so it stays usable during the whole life of the vehicle.

**Related**
- [02 · OBD modes and readiness](02_obd_modes_and_readiness.md)
- [DEM](../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/01_learning/03_dem.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
