---
id: ecu-bsw-diagnostic-communication-n-05-diagnostic-application-layer
title: Diagnostic application layer
kind: concept
packages: [NeoDiaApl, NeoDiaBas, NeoComDia, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.5.1.8, 7.7, 7.8, 10.2.5.7.6" }
  code:
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_DID/neoecudiagappl_did_manual.c" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_DID/neoecudiagappl_did_manual.h" }
    - { package: NeoDiaApl, path: "NeoDiaApl/NeoEcuDiagAppl_RC" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoSignals_Std/neosignals_std_get.c" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoSignals_Std/neosignals_std_cnvfromintlin_s64.c" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoAVS_Std" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoATS_Std" }
    - { package: NeoComDia, path: "NeoComDia/DcmDspUDS_RDBI/DcmDspUds_Rdbi.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmDspUDS_UDS/DcmDspUds_Did_Support.c" }
    - { package: configuration_output, path: "_neoout/neosignals_report.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Diagnostic application layer

### Cue Column
- How does a value inside the software get a number that a tester can ask for?
- What is the difference between a single DID and a value that comes from a list?
- How can a long list search run without blocking a cyclic task?
- How long does a read take when the identifier is far down the list?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  D["Dcm service handler"] --> S["Single DID<br/>own read function"]
  D --> R["Catch-all range<br/>one read function"]
  S --> V["Variable or RTE call"]
  R --> L["Long list<br/>identifier to signal number"]
  L --> N["Signal service<br/>address and conversion"]
  N --> V
  classDef svc fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#4a3c00
  class D svc
  class S,R,L,V app
  class N cdd
```
*Left: code for each record. Right: one function and a list for many values.*

Dcm knows how to answer a request, but not what the number of an engine value is. The application layer closes
this gap. It contains the functions that Dcm calls for data identifiers (DIDs) and routines, and lists that connect
numbers with variables.

#### 2. In the Reference Package

##### Configuration next to the code

In `NeoDiaApl`, the folder `NeoEcuDiagAppl_DID` holds C files for groups of DIDs. Next to many of them is a piece of
Dcm configuration in the AUTOSAR ECU configuration format (ECUC).
The Dcm generator merges all these fragments.

The fragments can hold more containers than the generated table has rows. *Variation points* are the reason. A
container can carry a condition, for example "only if this function is part of the product". The generator evaluates
it and leaves out what the product does not need. The **invented** training project of [note 01](01_package_tour.md) shows
the effect:

| | Containers in the fragments | Condition is false | Rows in the generated table |
|---|---|---|---|
| Single DIDs | 26 | 6 | 20 |
| Routines | 7 | 2 | 5 |
| DID ranges | 3 | 1 | 2 |

So a DID that you find in a fragment is not always in the ECU. Check the generated table.

##### Lists instead of code

`NeoDiaBas` keeps three large lists of things that a tester may want to touch. A generator builds each list from
configuration and writes a report:

| List | Purpose |
|---|---|
| Signals | Read a value |
| Actuator values | Replace a value for a short time |
| Adjustment values | Change a value that the software uses |

Most entries of the signal list are plain variables with an address, a data type and a conversion. Others are
*virtual*: a function calculates them on request. A third kind collects single bits from several places into one value.

##### From raw value to answer

The signal service reads the raw value and converts it. For linear conversions it uses integers only:

external = ((raw · factor) >> norm) + offset

The result is limited to the range that fits into the configured length. A factor of 0.02 can be stored as factor
655 with norm 15, because 655 / 2¹⁵ ≈ 0.01999. A raw value of 4,000 then gives (4,000 · 655) >> 15 = **79**, while the
exact result is 80. The price of the fast calculation is a small rounding error.

##### A search in slices

The catch-all range of [note 03](03_uds_services.md) needs a list of pairs: identifier and signal number. If such a list
is long and not sorted, a complete search can take too much time for one run of a cyclic task. The usual solution has three
parts:

1. The function searches only a fixed number of entries per call, a *slice*.
2. If it has not found the entry, it returns "pending" and remembers where to continue.
3. Dcm calls it again in the next main call (7.5.1.8).

The slice limits the run time of one call. The price is a later answer.

A second question is easy to miss. Dcm asks a range for more than the value. R19-11 has three functions for it: is
the DID available, how long is it, and what is the value (10.2.5.7.6). If each function starts its own search, the tester
waits three times. If the first one remembers the position, the other two answer at once.

The two ways of the diagram differ in what they cost. A single DID has its own configuration entry and its own function, and Dcm
finds it with a binary search. A value from the list shares one function with all others, but somebody has to search.

##### Callouts of the core

The core also asks the product at fixed points: when a protocol starts, before a response leaves, when a session
changes. [Note 01](01_package_tour.md) shows the folder with these callouts.

#### 3. Worked Example

The training project has a long list with 100 pairs. The slice size is 25 entries per call. The tester sends `22 A2 34`.
The identifier is invented. It is in the list at position 60, counted from zero. How many main calls does the answer
need?

**One search.** The slice number is ⌊60 / 25⌋ + 1 = **3**. The function finds the entry in the third slice, so one
search needs 3 calls.

**Design A: every question searches again.** We assume that each new search starts in the next main call. Three
questions need 3 · 3 = **9 calls**.

**Design B: the position is remembered.** The first question needs 3 calls. The other two are answered in the same
call. The sum is **3 calls**.

The main function runs every 10 ms, and call *n* comes between (n − 1) · 10 and n · 10 ms after the request:

| Position in the list | Slice n | Design A: 3n calls | Answer | Design B: n calls | Answer |
|---|---|---|---|---|---|
| 0–24 | 1 | 3 | 20–30 ms | 1 | 0–10 ms |
| 60 | 3 | 9 | 80–90 ms | 3 | 20–30 ms |
| 99 | 4 | 12 | 110–120 ms | 4 | 30–40 ms |

From [note 02](02_session_and_service_dispatch.md) we know that in the training project five or more calls cause a pending
response. With design A, the identifier at position 60 therefore gives `7F 22 78` first and the value later. One `78` is
enough, because P2\* is several seconds. With design B, no identifier of the list needs a `78`.

An identifier that is in no list needs all 4 slices of the first search. After 4 calls the tester gets `7F 22 31`.

The example shows two things. The time of a linear search depends on the position in the list. And it is worth more to
avoid a repeated search than to make the slices larger.

#### 4. Elsewhere

A *hash table* or a sorted list would find the entry in a few steps, so no slices would be needed. The list must then be
sorted by a tool, and nobody may edit single entries by hand. Another alternative is
ReadMemoryByAddress, where the tester sends an address instead of an identifier. This needs no list in the ECU, but the
tester must know the memory map of exactly this software version.

**Related**
- [02 · Session and service dispatch](02_session_and_service_dispatch.md)
- [03 · UDS services](03_uds_services.md)
- [07 · Diagnostic data description](07_diagnostic_data_description.md)
- [Fault management](../../09_Fault-Management/README.md)
- [Package pages of the system services](../../../18_Package-Atlas/15_System-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
