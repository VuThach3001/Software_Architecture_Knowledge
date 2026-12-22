---
id: ecu-asw-vehicle-and-powertrain-n-10-field-data-management
title: Field data management
kind: concept
packages: [NeoFieDataMngt]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.1.4, 7.2.2.2" }
  code:
    - { package: NeoFieDataMngt, path: "NeoFieDataMngt/NeoVehFDE_BascLib/neovehfde_basclib.c" }
    - { package: NeoFieDataMngt, path: "NeoFieDataMngt/NeoVehFDE_RecBasc/neovehfde_recbasc.c" }
status: draft
---

# Cornell Notes

## Topic: Field data management

### Cue Column
- What can a manufacturer learn from the use of its products?
- Why does an ECU store a histogram and not all samples?
- How can several small counters share a few bytes?
- How can one memory cell hold a minimum when an empty cell contains zero?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    S["Signal<br/>many samples"] --> R["Reduce"]
    R --> C["Counter<br/>how often?"]
    R --> X["Extreme value<br/>how far?"]
    R --> H["Histogram<br/>how long in<br/>which range?"]
    R --> P["Snapshot<br/>what was it like<br/>at one moment?"]
    C --> N["Non-volatile<br/>memory"]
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

`NeoFieDataMngt` collects and stores statistics about the use of the product. This note looks only at the part with
the basic statistics, because it shows the storage ideas best:

| Component | Job |
|---|---|
| `NeoVehFDE_RecBasc` | Updates a fixed set of basic statistics |
| `NeoVehFDE_BascLib` | Helper functions: find the class, read and write a packed number |

What is collected is a decision of each project.

##### One update, four steps

```mermaid
flowchart LR
    V["New value"] --> K["Find the class<br/>or the place"]
    K --> R["Read the<br/>stored number"]
    R --> U["Count, or keep<br/>the larger one"]
    U --> L["Limit to the<br/>highest value"]
    L --> W["Write back,<br/>if changed"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class V,K,R,U,L,W app
```
*The same path serves counters, histograms and extreme values.*

The library offers two ways to find a class. With classes of **equal width** the index is a division. With
**individual borders** the function searches in a sorted list. In both cases the first and the last class are open,
so each value has a place.

##### Numbers without gaps

A number has as many **bits** as it needs, not 8, 16 or 32. A 20-bit counter, for example, can start in the middle
of a byte. The helper functions read up to five bytes, shift the number into place, and write the bytes back. The
bits of the neighbours in the first and the last byte stay as they are.

Why five bytes? A number can have up to 32 bits. If it does not start at the beginning of a byte, it touches five.

##### A full counter stays full

A counter **stops at its highest value**. An overflow to zero would turn "very often" into "never". A full counter
at least says "this often or more".

##### A minimum stored as a maximum

The third trick is about the minimum. An empty memory contains zeros. For a maximum this is a good start, because
no value is smaller than zero. For a minimum it is bad for the same reason: a stored zero would never be replaced.

`NeoVehFDE_RecBasc` therefore stores the minimum **inverted**. It flips all bits of the new value and keeps the
larger of the new and the stored inverted value. The smallest value gives the largest inverted value. So the same
start value works for both. A reader must flip the bits again.

A small example with 8 bits: the values 90 and 70 become 255 − 90 = 165 and 255 − 70 = 185. The memory keeps 185,
and 255 − 185 = 70 is the minimum.

##### Memory

The statistics live in a RAM copy. The component changes only this copy and tells the NVRAM manager that it has
changed. The NVRAM manager writes it to the non-volatile memory at shutdown (`SWS_NVRAMManager` 7.2.2.2). So
thousands of updates cost one write. For the NVRAM manager the statistics are one block of a fixed size. It knows
nothing about classes or counters (7.1.4). See
[Memory Stack](../../../11_Basic-Software/02_Memory-Stack/README.md).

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

**Step 4: memory.** Each counter has 20 bits. Six counters without gaps need 120 bits = **15 bytes**.

A recording with 2 bytes per sample needs 10 × 3,600 × 2 = 72,000 bytes for **one hour**. The histogram always
has 15 bytes.

**Step 5: how long is it enough?** A 20-bit counter ends at 1,048,575. If the part always stays in one class,
the counter is full after 104,858 s, or about **29 hours**. That is too short for a vehicle. Two solutions:

- 32 bits per counter: 24 bytes, and about 13.6 years of operation.
- Count only once per 10 s: still 15 bytes, and 100 times longer, about 2,900 hours.

The second solution needs no extra memory and loses very little, because this temperature changes slowly.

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
