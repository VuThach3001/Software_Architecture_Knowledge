---
id: ecu-asw-vehicle-and-powertrain-n-10-field-data-management
title: Field data management
kind: concept
packages: [NeoFieDataMngt]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.1.4" }
  code:
    - { package: NeoFieDataMngt, path: "NeoFieDataMngt/NeoVehFDE_BascLib/neovehfde_basclib.c" }
    - { package: NeoFieDataMngt, path: "NeoFieDataMngt/NeoVehFDE_RecBasc/neovehfde_recbasc.c" }
status: reviewed
---

# Cornell Notes

## Topic: Field data management

### Cue Column
- What can a manufacturer learn from the use of its products?
- Why does an ECU store a histogram and not all samples?
- Why should a full counter not start again at zero?
- How do you choose the size of a counter?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    S["Signal<br/>many samples"] --> R["Reduce"]
    R --> C["Counter<br/>how often?"]
    R --> X["Extreme value<br/>how far?"]
    R --> H["Histogram<br/>how long in<br/>which range?"]
    R --> P["Snapshot<br/>what was it like<br/>at one moment?"]
    C --> N["Stored<br/>statistics"]
    X --> N
    H --> N
    P --> N
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    classDef eab fill:#d9f2d9,stroke:#4a7a5a,color:#193c2c
    class S,R,C,X,H,P app
    class N eab
```
*Field data is not a recording. The ECU reduces many samples to a few numbers that answer a question.*

Engineers design a part for an assumed use: so many starts, so many hours at high temperature. **Field data**
shows how a product is used in reality. With it a manufacturer can

- check whether the assumed load was right,
- find out why a part wears earlier than expected,
- design the next generation neither too weak nor too heavy.

An ECU has little memory and a memory cell wears out with writing. It therefore cannot store everything. It
**reduces** the data at once. Four classes are enough for most questions:

| Class | Answers | Size |
|---|---|---|
| Counter | How often did it happen? | One number |
| Extreme value | What was the highest or lowest value? | One number |
| Histogram | How much time was spent in each range? | One counter per range |
| Snapshot | What did several signals look like at one moment? | A few values |

The question comes first, then the class. A histogram cannot tell the order of events. A counter cannot tell
how long something lasted.

#### 2. In the Reference Package

##### What the package holds

`NeoFieDataMngt` collects statistics about the use of the product. This note looks only at the part with
the basic statistics:

| Component | Job |
|---|---|
| `NeoVehFDE_RecBasc` | Updates a fixed set of basic statistics |
| `NeoVehFDE_BascLib` | Helper functions for the statistics |

What is collected is a decision of each project. The storage format is left out here on purpose. The following parts
explain in general how such statistics work.

##### One update, three steps

```mermaid
flowchart LR
    V["New value"] --> K["Find<br/>the class"]
    K --> U["Count, or keep<br/>the extreme value"]
    U --> L["Limit to the<br/>highest value"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class V,K,U,L app
```
*The general path of one sample into the statistics.*

There are two ways to find a class. With classes of **equal width** the index is a division. This is fast. With
**individual borders** the function searches in a sorted list. This fits signals that need fine classes in one range
and coarse ones in another. The first and the last class should be open, so that each value has a place.

##### A full counter stays full

A counter should **stop at its highest value**. An overflow to zero would turn "very often" into "never". A full counter
at least says "this often or more".

##### The start value of an extreme value

A maximum starts with the lowest possible value, and a minimum with the highest possible one. The first sample then
always replaces the start value. A wrong start value is a typical mistake: a minimum that starts at zero never
changes when all samples are positive.

##### How large must a counter be?

Two numbers decide: how often the function counts, and how long the product lives. The worked example shows the
calculation. If a counter is too small, there are two ways out. Use more bits, or count less often.

##### The view of the memory stack

For the NVRAM manager of AUTOSAR such statistics are only a block of bytes (`SWS_NVRAMManager` 7.1.4). It knows nothing
about classes or counters. The meaning of the bytes belongs to the application, and every tool that reads the data needs a
description of it. See [Memory Stack](../../../11_Basic-Software/02_Memory-Stack/README.md).

#### 3. Worked Example

All values are invented. A project wants to know how long a part spends in which temperature range. The
function runs every 100 ms.

**Step 1: classes.** Six classes, first border 10 °C, width 20 K. The first and the last class are open:

| Class | 0 | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|
| Range in °C | below 10 | 10–30 | 30–50 | 50–70 | 70–90 | 90 and more |

**Step 2: find the class.** For a value at or above the first border: `class = (value − 10) / 20 + 1`, without
the decimals, and at most 5.

- 64 °C: (64 − 10) / 20 = 2.7 → 2, plus 1 = class **3**.
- 95 °C: (95 − 10) / 20 = 4.25 → 4, plus 1 = class **5**.
- 150 °C: 7 + 1 = 8, limited to class **5**.

**Step 3: count.** The samples 8, 25, 31, 64, 95 and 49 °C fall into the classes 0, 1, 2, 3, 5 and 2. The
counters are then 1, 1, 2, 1, 0, 1. The sum is 6, one per sample.

**Step 4: memory.** Each counter has 16 bits. Six counters need 6 × 2 = **12 bytes**.

A recording with 2 bytes per sample needs 10 × 3,600 × 2 = 72,000 bytes for **one hour**. The histogram always
has 12 bytes.

**Step 5: how long is it enough?** A 16-bit counter ends at 65,535. If the part always stays in one class,
the counter is full after 6,554 s, or about **1.8 hours**. That is too short for a vehicle. Two solutions:

- 32 bits per counter: 24 bytes, and about 13.6 years of operation.
- Count only once per minute: still 12 bytes, and 600 times longer, about 1,092 hours.

The second solution needs no extra memory. It loses little when the temperature changes slowly. But 1,092 hours may
still be too short for a long vehicle life, so the first solution is the safe one here.

#### 4. Elsewhere

A simpler system has a fixed set of counters in the application code. It is easy to test and needs little run
time. A new question then needs a new software version.

A data logger in a test vehicle does the opposite. It records all samples and reduces them later on a
computer. This is right for a few vehicles and a short time.

**Related**
- [02 · Vehicle coordinator](02_vehicle_coordinator.md)
- [System Diagnosis](../../08_System-Diagnosis/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
