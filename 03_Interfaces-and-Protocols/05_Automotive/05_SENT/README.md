# SENT

> ⬜ Optional · Zone: Software ∩ Hardware · 🔗 Linked to the reference package · Added to the roadmap

## Overview
SENT (SAE J2716): a digital link with one signal wire from a sensor to the ECU. The numbers are in the time between falling edges.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- Tick and calibration pulse
- Status, data and CRC nibbles
- Pause pulse
- Two values in the fast channel, short and enhanced slow messages
- CRC-4 by hand

## Map
```mermaid
flowchart LR
  A["01 · Frame and nibbles<br/>decode the pulses"] --> B["SENT stack<br/>from the edge to the application"]
  A --> C["A SENT sensor<br/>from the data sheet"]
  classDef note fill:#cfe8ff,color:#152f43
  classDef other fill:#e0e0e0,color:#222222
  class A note
  class B,C other
```
*Decode one frame by hand first. Then see how software receives it and how a data sheet becomes a configuration.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name).

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [SENT frame and nibbles](01_learning/01_sent_frame_and_nibbles.md) · [practice](04_practice/01_sent_frame_and_nibbles.toml) | `01_learning/01_sent_frame_and_nibbles.md` | reviewed |

## In the Reference Package
- `NeoSentStack` (driver, interface and adapter).
- Notes: [SENT stack](../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/06_Other-Buses/01_learning/04_sent_stack.md), [A SENT sensor from the data sheet](../../../05_Advanced-Topics/03_ECU-Software-Architecture/19_Mechanisms-in-Practice/01_learning/07_sent_sensor_from_the_data_sheet.md)
- Package pages: [NeoSentStack](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
