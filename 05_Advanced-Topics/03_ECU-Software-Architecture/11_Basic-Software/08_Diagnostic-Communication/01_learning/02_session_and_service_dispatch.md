---
id: ecu-bsw-diagnostic-communication-n-02-session-and-service-dispatch
title: Session and service dispatch
kind: flow
packages: [NeoComDia, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.3.4.6, 7.3.4.14, 7.3.4.15, 7.4.3.2, 7.4.4.3, 7.4.4.4, 7.5.1.8" }
  code:
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsl_StartOfReception.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsl_RxIndication.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_General_MainFunction.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsl_StateMachine.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsd_StateMachine.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsd_Verification.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsl_ResponseTransmission.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsl_Confirmation.c" }
    - { package: configuration_output, path: "_neoout/Dcm_Cfg_DslDsd.h" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_Dsl.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C5_Q1_5ms.c" }
status: draft
---

# Cornell Notes

## Topic: Session and service dispatch

### Cue Column
- What happens between "the request is complete" and the first line of a service handler?
- Which part runs in the context of the transport protocol, and which part in the task?
- Why can the answer leave in the same main call that starts the service?
- In which main call does the first pending response leave?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  R["Request complete<br/>Dcm_TpRxIndication"] --> L["DSL<br/>protocol, session, P2"]
  L --> D["DSD<br/>find and check service"]
  D --> H["Service handler"]
  H -->|"done"| X["Response"]
  H -->|"pending"| W["Next main call"]
  W --> H
  L -->|"P2 nearly over"| N["NRC 78"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef os fill:#e0e0e0,color:#222222
  class R,L,D,H,X,N svc
  class W os
```
*The handler is called again in every main call until it is done. DSL watches the clock next to it and asks the tester for patience.*

The [general topic](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md) explains sessions, the
timers P2, P2\* and S3, and the negative response code (NRC) `78`. Here the question is how the code does it, call
by call.

#### 2. In the Reference Package

The transport protocol calls Dcm three times: `Dcm_StartOfReception` when a request begins,
`Dcm_CopyRxData` for each piece, and `Dcm_TpRxIndication` when it is complete. The last function does very
little. It sets the DSL state to "request received" and loads the P2 timer. Everything else waits for the task.

`Dcm_MainFunction` runs every 5 ms in the task `NeoTask_C5_Q1_5ms` on core 5. It calls three functions in a
fixed order: `Dcm_Dsl_Main`, `Dcm_Dsd_Main` and the main function of DSP.

##### The order of the checks

R19-11 fixes the order in which DSD verifies a request:

| Step | Question in the standard | Source of the answer |
|---|---|---|
| 1 | Does the manufacturer agree? | Interface to the application |
| 2 | Is the service id known? | Service table of the protocol |
| 3 | Do authentication state, session and security level allow it? | Configuration of the service |
| 4 | Does the supplier agree? | Interface to the application |
| 5 | Do the mode rules agree? | Mode rules of the service |

Format and sub-function are a separate check. If a check fails, the handler is never called and DSD builds
the negative response. In the package, `Dcm_Dsd_Verification.c` finds the service with a linear search in
the generated service table.

##### Timers count main calls

The configured build does not read a clock. `Dcm_TpRxIndication` divides the time by the 5 ms task period and
stores the number of calls. The default session has P2 = 25 ms. With an adjustment of 10 ms, the result is
(25 − 10) / 5 = **3 counts**. Each later main call takes one away.

The first main call after the request only starts the protocol and changes the DSL state. It does not count.
Therefore the timer reaches zero in the **fourth** main call.

##### One buffer and one request

| Switch or value | Setting | Effect |
|---|---|---|
| Separate receive and transmit buffer | off | The response is built over the request |
| Request queue, parallel processing | off | One request is processed at a time |
| Protocol preemption | on | A protocol with higher priority can stop the running one |
| NRC `21` for a rejected request | off in all four rows | A rejected second request gets no answer |

Priorities are numbers, and a lower number wins. The two UDS rows, for CAN and for FlexRay, have the same
priority, so neither can interrupt the other. The other two rows are supplier-specific. One of them, a row for OBD,
has the best priority and can interrupt both.

##### A change of session waits for the confirmation

For the service DiagnosticSessionControl, the handler prepares the new session. The core makes it active in
`Dcm_TpTxConfirmation`, after the positive response has left. If the tester suppressed the positive response,
there is nothing to confirm, and the session changes at once. Both paths also reload S3 with 5 s.

#### 3. Worked Example

Both requests use the invented identifiers `A101` and `A102` in the default session. The time starts when
the request is complete.

![Two timelines of main calls: a fast read answers in the first call, a slow read sends NRC 78 in the fourth call and its answer in the sixth](assets/02_session_and_service_dispatch-fast-and-pending.svg)
*The slow read needs six handler calls. The pending response leaves in call 4, before the handler runs again.*

**Request 1: `22 A1 01`, the value is in RAM**

1. `Dcm_TpRxIndication` marks the request. It runs in the context of the transport protocol.
2. After 0 to 5 ms the task on core 5 calls `Dcm_MainFunction`. DSL starts the protocol if needed.
3. In the same call, DSD runs its checks and calls `Dcm_CallService`. This calls the handler
   `Dcm_Prv_DspReadDataByIdentifier`.
4. The handler reads the value and returns `E_OK`. DSD turns `22` into `62`.
5. `Dcm_Prv_TriggerTransmit` and `Dcm_Prv_SendResponse` hand the response to `PduR_DcmTransmit`. This is still
   the same main call.
6. The transport protocol fetches the bytes with `Dcm_CopyTxData` and reports the end with
   `Dcm_TpTxConfirmation`. S3 starts.
7. The next main call informs the service about the confirmation and resets DSD.

**Request 2: `22 A1 02`, the handler needs six calls**

| Main call | After completion | P2 count | What happens |
|---|---|---|---|
| 1 | 0–5 ms | 3 | Checks, handler returns `DCM_E_PENDING` |
| 2 | 5–10 ms | 2 | Handler pending |
| 3 | 10–15 ms | 1 | Handler pending |
| 4 | 15–20 ms | 0 | DSL sends `7F 22 78`, then the handler runs, pending |
| 5 | 20–25 ms | P2\* | Handler pending |
| 6 | 25–30 ms | P2\* | Handler done, `62 A1 02 …` leaves |

The table assumes that the `78` is confirmed before call 6. If it is still on its way, the final response is
not handed over yet. The confirmation of the `78` lets the next main call send it. The confirmation also starts
P2\*. In the default session these are (4,850 − 10) / 5 = **968 counts**.

This gives a simple rule for the default session: a handler that finishes within **three** calls never causes a
`78`. A handler that needs **four or more** always does, because DSL runs before DSD in call 4.

#### 4. Elsewhere

A server on Linux would use threads instead. One thread runs the service and another waits on a timer with a
timeout of P2. This needs no state machine, but it needs locks for the shared buffer. The cooperative design of
Dcm avoids locks between its parts, and pays with handlers that must split long work into steps.

**Related**
- [03 · UDS services](03_uds_services.md)
- [05 · Diagnostic application layer](05_diagnostic_application_layer.md)
- [Diagnostic stack, general topic](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)
- [Transport and measurement protocols](../../05_Transport-and-Measurement-Protocols/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
