---
id: ecu-bsw-diagnostic-communication-n-05-diagnostic-application-layer
title: Diagnostic application layer
kind: concept
packages: [NeoDiaApl, NeoDiaBas, NeoComDia, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.5.1.8, 7.7, 7.8" }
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
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/data/neobassvrappl_rdsg_dat.h" }
status: draft
---

# Cornell Notes

## Topic: Diagnostic application layer

### Cue Column
- How does a value inside the software get a number that a tester can ask for?
- What is the difference between a single DID and a value that comes from a list?
- What does the code do so that a long list search does not block the 5 ms task?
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
Dcm configuration in the AUTOSAR ECU configuration format (ECUC). In the whole package,
27 such fragments define DIDs and routines. The Dcm generator merges them.

A text search in the fragments finds more containers than the generated table has rows:

| | Containers in the fragments | Rows in the generated table |
|---|---|---|
| Single DIDs | 187 | 149 |
| Routines | 42 | 35 |
| DID ranges | 15 | 7 |

The difference comes from *variation points*. A container can carry a condition, for example on the type of engine.
The generator evaluates it and leaves out what this product does not need.

##### Lists instead of code

`NeoDiaBas` keeps three large lists of things that a tester may want to touch. A generator builds each list from
configuration and writes a report:

| List | Purpose |
|---|---|
| Signals | Read a value |
| Actuator values | Replace a value for a short time |
| Adjustment values | Change a value that the software uses |

The signal report counts 1,161 entries. Most of them (1,102) are plain variables with an address, a data type and a
conversion. Another 54 are *virtual*: a function calculates them on request. The last 5 collect single bits from several places.

##### From raw value to answer

The signal service reads the raw value and converts it. For linear conversions it uses integers only:

external = ((raw · factor) >> norm) + offset

The result is limited to the range that fits into the configured length. A factor of 0.02 can be stored as factor
655 with norm 15, because 655 / 2¹⁵ ≈ 0.01999. A raw value of 4,000 then gives (4,000 · 655) >> 15 = **79**, while the
exact result is 80. The price of the fast calculation is a small rounding error.

##### A search in slices

The catch-all range of [note 03](03_uds_services.md) uses two lists:

1. a short list for adjustment values, searched completely in one call,
2. a list of 2,000 pairs of identifier and signal number, searched in slices of 300 entries.

After the first list, the function returns "pending". Each further call searches one slice. The limit keeps each run
of the 5 ms task short.

The two ways differ in what they cost. A single DID has its own configuration entry and its own function, and Dcm finds
it with a binary search. A value from the list shares one function with all others, but each read has to search.

##### Callouts of the core

The core also asks the product at fixed points: when a protocol starts, before a response leaves, when a session
changes. [Note 01](01_package_tour.md) shows the folder with these callouts.

#### 3. Worked Example

The tester sends `22 A2 34`. The identifier is invented. It is in the list of pairs at position 700, counted from
zero. How many main calls does the answer need?

**One search.** The slice number is ⌊700 / 300⌋ + 1 = **3**. The function finds the entry in the third slice.

**Four searches.** The generic code asks four questions, and each one runs the search again:

| Question | Asked by |
|---|---|
| Is the DID supported? | Length round |
| How long is it? | Length round |
| How long is it? | Data round |
| What is the value? | Read function of the range |

**All calls.** The first call checks the short list and returns "pending". The four searches need 4 · 3 = 12 calls.
Each new search starts in the call in which the one before ends. The read function needs one more call, because it first
reports the length and then reads:

1 + 4 · 3 + 1 = **14 calls**

| Position in the list | Slice n | Calls 4n + 2 | Answer after completion of the request |
|---|---|---|---|
| 0–299 | 1 | 6 | 25–30 ms |
| 700 | 3 | 14 | 65–70 ms |
| 1,999 | 7 | 30 | 145–150 ms |
| In the short list | – | 2 | 5–10 ms |

From [note 02](02_session_and_service_dispatch.md) we know that in the default session four or more calls cause a
pending response. Every identifier from the long list therefore gives `7F 22 78` first and the value later. One `78` is enough here, because P2\*
is several seconds.

An identifier that is in no list needs all 7 slices of the first search: 1 + 7 = 8 calls. Then the tester gets a
`78`, followed by `7F 22 31`.

The table shows the price of a linear search: the time depends on the position in the list.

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
