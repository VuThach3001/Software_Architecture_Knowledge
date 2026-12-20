# PID Controller

> ⬜ Optional · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
PID controllers and governors as used in engine control: boost pressure, rail pressure, idle and limiting speed.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️👶 What is a PID Controller? | DigiKey](https://www.youtube.com/watch?v=tFVAaUcOm4I)
  - [🎞️👶 How to Tune a PID Controller for an Inverted Pendulum | DigiKey](https://www.youtube.com/watch?v=hRnofMxEf3Q)
  - [🎞️ PID Controller Explained](https://www.youtube.com/watch?v=fv6dLTEvl74)
  - [🎞️ Understanding PID Control (YouTube Playlist)](https://youtube.com/playlist?list=PLn8PRpmsu08pQBgjxYFXSsODEF3Jqmm-y)
  - [🎞️ PID Controller Implementation in Software - Phil's Lab #6](https://www.youtube.com/watch?v=zOByx3Izf5U)
- 📝 Articles:
- 🔗 Links:

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- P, I and D terms
- Anti-windup
- Feed-forward plus feedback
- Governors

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | PID and governors in engine control | `01_learning/01_pid_and_governors_in_engine_control.md` | planned |

## In the Reference Package
- `NeoBstCtl` (boost pressure), `NeoFlSply` (rail pressure), `NeoSpdCtl` (speed governor).
- Package pages: [NeoBstCtl](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/02_Air-System/), [NeoFlSply](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/06_Fuel-System/), [NeoSpdCtl](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/07_Powertrain-and-Vehicle/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
