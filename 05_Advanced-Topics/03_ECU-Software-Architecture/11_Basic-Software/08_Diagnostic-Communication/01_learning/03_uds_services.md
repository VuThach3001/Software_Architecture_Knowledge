---
id: ecu-bsw-diagnostic-communication-n-03-uds-services
title: UDS services
kind: concept
packages: [NeoComDia, NeoDiaApl, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.5.1.8, 7.5.2.6, 7.5.2.15, 7.7, 7.8" }
  code:
    - { package: NeoComDia, path: "NeoComDia/DcmDspUDS_RDBI/DcmDspUds_Rdbi.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmDspUDS_UDS/DcmDspUds_Did_Support.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmDspUDS_RC/DcmDspUds_Rc.c" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_DspUds.c" }
    - { package: configuration_output, path: "_neoout/Dcm_Cfg_DspUds.h" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_DID" }
status: reviewed
---

# Cornell Notes

## Topic: UDS services

### Cue Column
- What does every service handler have in common?
- How does ReadDataByIdentifier find an identifier that is not in the table?
- When does a multiple read give NRC `31`, and when does it just give a shorter answer?
- Why does the handler write the response from the last identifier to the first?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
    [*] --> Check: first call
    Check --> Length: request is valid
    Length --> Length: a function is pending
    Length --> Data: total length known
    Data --> Data: a function is pending
    Data --> Done: all values written
    Check --> Negative: wrong format
    Length --> Negative: nothing to read, or too long
    Done --> [*]
    Negative --> [*]
```
*ReadDataByIdentifier in the reference package. All states can pass in one main call. Only a pending function makes the handler wait.*

A UDS service handler gets three things from Dcm: an operation status, the message context and a place for a negative
response code. The status says whether this is the first call (`DCM_INITIAL`), a repeated call (`DCM_PENDING`) or an
abort (`DCM_CANCEL`). The return value says whether the job is done. The
[general topic](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md) lists the services themselves.

A *data identifier* (DID) is a 16-bit number for one record of data. Service `22` reads one or more of them.

#### 2. In the Reference Package

Most services have their own folder in `NeoComDia`, named after the short form of the service. This note opens two
of them: ReadDataByIdentifier and RoutineControl.

##### Two ways to configure a DID

| | Single DID | DID range |
|---|---|---|
| Entries in the training project (invented, [note 01](01_package_tour.md)) | 20 | 2 |
| Describes | One number with its data elements | A lower and an upper limit and a maximum length |
| Length | Often fixed | Asked at run time |
| Called functions | One per data element | One read function for the whole range |
| Good for | A record that has its own code | Many similar values that come from a list |

A single DID consists of one or more data elements, and each element has its own row with a read function. The function
is synchronous or asynchronous. An asynchronous one receives the operation status and may return "pending". A synchronous
one must deliver the value at once.

##### Finding the DID

`Dcm_Prv_GetIndexOfDID` looks at the ranges first and at the table second:

1. It goes through the ranges. If a range has gaps, it asks a function of the product whether this
   number exists.
2. A range can be a catch-all. It only counts if no special range matches.
3. It then searches the sorted table of single DIDs with a binary search.
4. A hit in the table wins over a range.

In the training project the binary search needs at most 5 steps, because 2⁵ = 32 is larger than 20.

##### The response is built backwards

The handler works in two rounds. The first round adds up the lengths of all DIDs. The second round reads the data,
and it starts with the **last** DID of the request.

The reason is the shared buffer from [note 02](02_session_and_service_dispatch.md). The code must also work when request
and response use the same memory. The list of requested DIDs starts at byte 1, and the response data start at byte 3, so the first record
would already cover the second DID of the list. From the end, this cannot happen. Each record needs at least 3 bytes
(2 for its number and 1 or more for data), but each entry of the list only 2. The record of a DID therefore always
starts behind the entries that are still unread. A comment in the code gives the same reason.

##### What the tester gets

| Situation | Result |
|---|---|
| Odd length, or too many DIDs | NRC `13` |
| Some DIDs are not supported | They are left out, the others are answered |
| No DID is left | NRC `31` |
| The response would not fit into the buffer | NRC `14` |

The maximum number of DIDs is a parameter, `DcmDspMaxDidToRead` (7.5.2.6). It limits the work that one request can
cause. The left-out DIDs follow the specification: NRC `31` is only for the case that
nothing remains. A tester must therefore compare the DIDs in the answer with its request.

##### RoutineControl uses the same pattern

RoutineControl starts a routine, stops it or asks for its result. The generated table can hold single routines and
ranges. Its search is linear, not binary: first the single routines, then the range.

| | ReadDataByIdentifier | RoutineControl |
|---|---|---|
| Entries per request | One or more, up to the configured maximum | 1 |
| Table and range | Range first, table wins | Table first, range as fallback |
| Search in the table | Binary | Linear |
| Call of the product | Function pointer per data element | Generated function per routine |

The generated function per routine unpacks the request bytes into parameters. The product function then gets normal
C arguments.

#### 3. Worked Example

All identifiers here are invented. The tester sends one request for three DIDs:

`22 A1 01 A1 02 A1 03`

| DID | Length | Supported |
|---|---|---|
| `A101` | 4 bytes | yes |
| `A102` | 6 bytes | no |
| `A103` | 10 bytes | yes |

**Round 1, lengths.** The list has 6 bytes. This is even, and it means 3 DIDs, so the format is valid.
`A102` is skipped. The handler also writes a shorter list back into the buffer: only `A101` and `A103`. Each of them needs its data plus 2 bytes for its own number:

(4 + 2) + (10 + 2) = **18 bytes**

**Round 2, data.** The handler writes from the end to the start:

1. `A103`: number and 10 data bytes go to positions 6 to 17.
2. `A101`: number and 4 data bytes go to positions 0 to 5.

DSD puts `62` in front, so the complete response has **19 bytes**:

`62 A1 01 <4 bytes> A1 03 <10 bytes>`

`A102` is missing, and no error tells the tester so. If the request had only contained `A102`, the answer would
have been `7F 22 31`.

If all functions return at once, both rounds happen in the first main call. If the read function of `A103` returns
"pending", the handler stops there and continues with `A103` in the next main call. The 18 bytes stay valid.

#### 4. Elsewhere

A simple server handles one DID per request and rejects the rest. It needs no two rounds and no length calculation.
The cost is more bus traffic: three requests, three responses and three waiting times. A second alternative
is a separate transmit buffer. The response can then grow from front to back, but the ECU needs a second block of
RAM as large as the longest response.

**Related**
- [02 · Session and service dispatch](02_session_and_service_dispatch.md)
- [05 · Diagnostic application layer](05_diagnostic_application_layer.md)
- [06 · End-of-line services](06_end_of_line_services.md)
- [UDS and OBD](../../../../../03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD/README.md)
- [Diagnostic stack, general topic](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
