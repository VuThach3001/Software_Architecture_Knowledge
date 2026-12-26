---
id: ar-crypto-stack-n-04-intrusion-detection
title: Intrusion detection
kind: concept
packages: [NeoSecServices]
sources:
  spec:
    - { release: R20-11, document: SWS_IntrusionDetectionSystemManager, section: "1, 4.1, 5.1.1, 7.1, 7.3.1, 7.3.3, 7.4, 7.5, 7.6, 7.6.1.1, 7.6.1.2, 7.6.2.1, 7.6.3.1, 7.6.3.2, 7.6.4, 7.7, 7.8, 7.8.2.1, 7.8.2.3, 7.8.3, 7.10" }
  code:
    - { package: NeoSecServices, path: "NeoSecServices/IdsM/IdsM_Prv_SetSecurityEventGeneric.c" }
    - { package: NeoSecServices, path: "NeoSecServices/IdsM/IdsM_MainFunction.c" }
    - { package: NeoSecServices, path: "NeoSecServices/IdsM/IdsM_Prv_Util_EventBuffer.c" }
    - { package: NeoSecServices, path: "NeoSecServices/IdsM/IdsM_Prv_ApplyThresholdFilter.c" }
    - { package: NeoSecServices, path: "NeoSecServices/IdsM/IdsM_Prv_ApplyAggregationFilter.c" }
    - { package: NeoSecServices, path: "NeoSecServices/IdsM/IdsM_Prv_Inl_FilterCounters.h" }
    - { package: NeoSecServices, path: "NeoSecServices/IdsM/IdsM_Prv_Inl_RateLimitationFilters.h" }
    - { package: NeoSecServices, path: "NeoSecServices/IdsM/IdsM_Prv_ForwardQualifiedSecurityEvent.c" }
    - { package: NeoSecServices, path: "NeoSecServices/IdsM/idsm/templates/IdsM_Prv_ApplyFilterChain_c.ftl" }
status: reviewed
---

# Cornell Notes

## Topic: Intrusion detection

### Cue Column
- What turns a security event into a qualified security event?
- Which part of an event is lost first when buffers run out?
- Can the count in a report be smaller than the number of events that happened?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  S["Sensors · BSW modules, CDDs, SWCs"] -->|"security event"| R["Reporting mode · off, brief or detailed"]
  R --> B["Event buffer and context data buffer"]
  B -->|"main function"| F["Filter chain of this event"]
  F -->|"qualified security event"| L["Rate and traffic limits for the whole ECU"]
  L --> P["PduR to the reporter ECU"]
  F -.-> D["Security event memory in Dem"]
  classDef app fill:#cfe8ff,color:#17324d
  classDef svc fill:#e6d9ff,color:#302448
  class S app
  class R,B,F,L,P,D svc
```
*Sensors only report. The manager decides what is worth a message.*

A failed MAC check in SecOC can be a disturbed bus or an attack. One ECU often cannot tell. An
intrusion detection system therefore collects such observations from many ECUs and lets a backend
judge them. It **detects**. It does not block an attack.

The Intrusion Detection System Manager (IdsM) is the part inside each ECU. It exists since release
R20-11, so this note cites that release and not R19-11.

| Term | Meaning |
|---|---|
| Security event (SEv) | One observation by a sensor, with an event id, a count and optional context data |
| Sensor | Any BSW module, complex driver or component that calls `IdsM_SetSecurityEvent` or a variant |
| Qualified security event (QSEv) | An event that passed its filter chain |
| IdsR | The reporter that sends qualified events of the vehicle to the backend |
| Sem | A security event memory inside Dem for local storage |

##### Why filter at all

One attack can produce thousands of identical events. Sending each one would load the bus and help
the attacker. The filters reduce the number and keep the information. They run in a fixed order:

| Filter | Question | Effect |
|---|---|---|
| Block state | Is the ECU in a state where this event means nothing? | Drops it. BswM reports the state |
| Forward every nth | Is a sample enough? | Passes events 1, n+1, 2n+1 and so on |
| Aggregation | Can events of one interval be combined? | Sends one event with the sum of the counts |
| Threshold | Are there enough to matter? | Drops events until the sum in the interval reaches a limit |

Each event type has its own chain and its own counters. Two more limits apply to all events of the
ECU together: a maximum number of messages and a maximum number of bytes per interval.

##### Designed to lose data in a controlled way

Diagnostics can change the reporting mode of an event later, for example to get more detail. The
standard accepts that events are dropped under overload. The losses are defined:

1. If no context data buffer is large enough, the event continues **without** its context data.
2. If no event buffer is free, the event is lost.
3. In both cases IdsM can raise an internal event about itself. Internal events have their own
   buffers, so the backend still learns that something is missing.

An event can carry a time stamp, and a message can carry a signature made through Csm. Storage in Dem
is still marked as draft in R20-11.

#### 2. In the Reference Package

`NeoSecServices/IdsM` holds the static module code and a generator for the configured part. This
note describes how the module works. It makes no statement about what a particular build enables.

| Point | The standard says (R20-11) | This package's source does |
|---|---|---|
| Reporting mode "off" | The event is discarded | It is discarded inside the call. It never takes a buffer |
| Filter order | Block state, every nth, aggregation, threshold | The generator writes the calls into one function, by default in this order |
| Rate and traffic limits | Listed as possible chain filters and also as limits per instance | Applied after the chain, when the message is built |
| End of an aggregation interval | The combined event goes to the next filter | The main function checks all intervals after it has handled the buffered events |

`IdsM_MainFunction` first tries to send messages that wait from the last cycle. Then it handles
internal events, then buffered sensor events, then the interval counters. At the end it tries to
send again. A sent message stays in its buffer until PduR confirms it.

#### 3. Worked Example

All values are invented. The main function runs every 20 ms. One event type uses two filters:
aggregation over 5 cycles (100 ms) and a threshold of 10 events within 15 cycles (300 ms).

A sensor reports 4 events in the first 100 ms, 3 in the second and 6 in the third.

| Interval | Aggregation sends | Threshold sum | Result |
|---|---|---|---|
| 1 | one event, count 4 | 4 | Dropped, 4 is below 10 |
| 2 | one event, count 3 | 7 | Dropped, 7 is below 10 |
| 3 | one event, count 6 | 13 | Forwarded, 13 is at least 10 |

The bus carries **one** message instead of 13. Now read its count: it says **6**, not 13. The
threshold filter adds up the counts for its decision, but it does not change the event that passes.
The first 7 events are gone.

Check the end of the third interval. The aggregated event and the threshold reset fall into the same
main function call. In the package's source, the aggregation sends its event first and the threshold
counter is cleared afterwards. With the opposite order, the event would start a new sum at 6 and be
dropped.

If you need the full number, use a longer aggregation interval. With 300 ms, the aggregation itself
sends one event with count 13.

#### 4. Elsewhere

Dem also counts, debounces and stores events. The difference is the reader: a workshop reads faults
to repair the car, a security team reads security events to find an attack across many cars. AUTOSAR
Adaptive has its own IdsM for high-performance computers. Without AUTOSAR, a central gateway can
watch the bus traffic, but it cannot see what happens inside an ECU.

**Related**
- [02 · Secure onboard communication](02_secure_onboard_communication.md) is a typical sensor
- [01 · Csm, CryIf and the crypto driver](01_csm_cryif_crypto_driver.md)
- [Diagnostic stack](../../10_Diagnostic-Stack/README.md)
- [Reference package · Security](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/14_Security/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
