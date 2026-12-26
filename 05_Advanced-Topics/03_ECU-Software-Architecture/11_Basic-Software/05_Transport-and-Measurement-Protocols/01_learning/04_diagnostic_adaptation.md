---
id: ecu-bsw-transport-and-measurement-protocols-n-04-diagnostic-adaptation
title: Diagnostic adaptation
kind: concept
packages: [NeoComPtc, NeoComDia, NeoDiaBas, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.2.4.4, 7.4.3.2, 8.2.13, 8.7.3.8.2, 8.9.1" }
  code:
    - { package: NeoComPtc, path: "NeoComPtc/neo_DiagAdapt" }
    - { package: NeoComPtc, path: "NeoComPtc/neo_DiagLib" }
    - { package: NeoComPtc, path: "NeoComPtc/Diag" }
    - { package: configuration_output, path: "_neoout/neo_DiagAdapt_Auto_NeoConf.c" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_Dsd.c" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_Dsl.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsd_StateMachine.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd_Appl" }
status: reviewed
---

# Cornell Notes

## Topic: Diagnostic adaptation

### Cue Column
- Why can Dcm call a service that was written for another interface?
- Why is the request copied from the last byte to the first?
- What does Dcm do while the old service is still busy?
- When does work run that must wait for the response?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant D as Dcm
  participant A as Adapter
  participant S as Older service
  D->>A: Handler call with message context
  A->>A: Build old message, share the buffer
  A->>S: Call with one buffer
  S-->>A: Busy
  A-->>D: Pending
  D->>A: Handler call in the next main call
  A->>S: Call again
  S-->>A: Positive, response length
  A-->>D: Finished
  D->>A: Response was sent
```
*Dcm sees a normal service handler. The service sees the interface it was written for.*

An **adapter** is a layer that translates between two interfaces and leaves both sides unchanged. Here
one side is Dcm, the AUTOSAR module for diagnostic communication. The other side is a group of
on-board diagnostic (OBD) services that are older than this Dcm interface. The way of a request through
Dcm is described in the general topic [Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md),
and the way to Dcm in note 01.

#### 2. In the Reference Package

##### Two interfaces for the same job

| | Dcm handler | Older service |
|---|---|---|
| Message | Structure with separate pointers for request and response | Structure with **one** buffer for both |
| Lengths | request, response, maximum response | bytes received, bytes to send, buffer size |
| Result | return value and a negative response code | a state inside the structure |
| Extra input | operation status, for example "first call" or "pending" | constant configuration data of the service |

##### Files

| Part of `NeoComPtc/neo_DiagAdapt` | Role |
|---|---|
| `…_Internal.c` | convert the message, call the service, translate the result |
| `…_Dcm.c` | react to the start and stop of a protocol |
| `…_Confirmation.c` | react when a response was sent |
| `…_Service.c` | help functions that an old service may call |
| `…_Init.c` | reset the state at startup |
| Generator and templates | write the tables and one handler per service |

The generated file `_neoout/neo_DiagAdapt_Auto_NeoConf.c` has a table with one entry per adapted service, and
one small handler for each. A handler stores its table index and calls the common function.
The generated Dcm tables in `_neoout/Dcm_Lcfg_Dsd.c` name these handlers, so Dcm needs no special case.

##### One buffer, two positions

Dcm can use one shared buffer for request and response. The two data areas in it then overlap:

| Byte in the buffer | 0 | 1 | 2 | 3 … |
|---|---|---|---|---|
| Request | service id | data | data | data |
| Response | not used | not used | response id | data |

The response starts two bytes later. The older service expects request and response at one address. So the
adapter chooses one of two ways:

| Request data length | Service works in | Copy |
|---|---|---|
| up to a fixed limit, and not longer than the response area | response area | request, before the call |
| longer | request area | response, after the call |

The areas overlap by all but two bytes, and the target lies higher. The copy must therefore start with the
**last** byte. A copy from the front would overwrite bytes that it still has to read.

##### Translating the result

| Old state | What Dcm receives |
|---|---|
| Positive | response length and `E_OK` |
| Negative | the response code and `E_NOT_OK` |
| No response | "suppress the response" and `E_OK` |
| Busy | `DCM_E_PENDING` |
| Busy, tell the tester now | `DCM_E_FORCE_RCRRP`, which sends NRC `78` at once |

NRC means negative response code. Code `78` tells the tester that the answer needs more time.

##### State between the calls

The adapter must know whether a call is a new request or the continuation of an old one. It has three states:

1. **Idle.** The next call is a new request. The adapter converts the message.
2. **Service active.** The next call goes directly to the service. The message is not converted again.
3. **Waiting for confirmation.** The service has finished, and the response is on its way.

The confirmation from Dcm leads back to idle. The start or the stop of a protocol also does this,
so a new protocol never continues an old service.

An older service can also register a function that must run only after a response is out. The adapter calls it
after a positive response was sent successfully. It also calls it after a "busy, tell the tester now" was
answered with code `78`, while the service is still active. In every case it forgets the function afterwards.

##### Neighbours in the same package

- `neo_DiagLib` contains small helpers for bits, byte order and memory, mostly in headers.
- `NeoComPtc/Diag` contains a generator for another kind of gateway. Its table describes sub-nodes and
  their data identifiers.

Do not mix up the second one with the transport gateway of note 01:

| | Transport gateway in PduR | Generated identifier table |
|---|---|---|
| Unit | complete message | one data identifier |
| Does this ECU look into the message? | no | yes |

##### Standard and package side by side

| Question | Standard | Package |
|---|---|---|
| Who processes a service? | DSP inside Dcm, or an external function per service | OBD: external handlers, generated by the adapter |
| How long may a handler be pending? | It is called again in each Dcm main call | Same. The adapter passes each call on. |

#### 3. Worked Example

All numbers are invented: the lengths, the number of busy calls, a limit of 100 bytes for the first way, and a
Dcm main function every 10 ms. A tester sends an OBD request with **6 data bytes**, so 7 bytes with the
service id.

1. Dcm finds the service id in byte 0 and calls the handler. The request data are in bytes 1 to 6, and the
   response data begin at byte 3.
2. 6 is not greater than 100. The adapter copies the bytes to 3 to 8, starting with 6 → 8. If it started with
   1 → 3, it would destroy the request byte in position 3.
3. The service is busy. Dcm receives "pending".
4. 10 ms later Dcm calls again. The service is still busy.
5. After 20 ms the third call gives 30 bytes of response data. They are already in bytes 3 to 32.
6. Dcm adds the response id in byte 2 and sends 31 bytes. On CAN these are one first frame with 6 bytes and
   four consecutive frames (7 + 7 + 7 + 4), so 5 data frames.
7. The transmit confirmation returns the adapter to idle.

Copied bytes: 6. Now take a request with 200 data bytes and the same response. The service works in the request
area, and only the 30 response bytes are copied afterwards. If the adapter used the first way for this
request, it would copy 200 bytes.

| Request | Response | Way | Bytes copied |
|---|---|---|---|
| 6 | 30 | before the call | 6 |
| 200 | 30 | after the call | 30 |

#### 4. Elsewhere

The alternative is to rewrite the services for the Dcm interface, or to use the OBD services that a Dcm
product brings with it. Then the copy and the extra state disappear. The price is a new test of
functions that already work in many projects. An adapter moves the effort to one small module, and it
can stay until the last old service is replaced.

**Related**
- [01 · CAN transport layer](01_can_transport_layer.md)
- [Diagnostic Communication](../../08_Diagnostic-Communication/README.md)
- [General · Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)
- [Package page · Communication Stack](../../../18_Package-Atlas/11_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
