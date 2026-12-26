---
id: ecu-asw-exhaust-aftertreatment-n-11-tampering-detection
title: Tampering detection
kind: concept
packages: [NeoEGTaDet]
sources:
  code:
    - { package: NeoEGTaDet, path: "NeoEGTaDet" }
status: reviewed
---

# Cornell Notes

## Topic: Tampering detection

### Cue Column
- What does the law call tampering?
- How does tampering differ from a defeat device?
- Which duties do manufacturers have under Euro 7?
- Why do a few manipulated vehicles matter for a whole fleet?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  L["Emission law"] --> D["Ban of<br/>defeat devices"]
  L --> T["Ban of<br/>tampering"]
  L --> P["Duty to protect<br/>the vehicle"]
  D --> M["Manufacturer"]
  P --> M
  T --> O["Workshops, traders<br/>and other operators"]
  classDef law fill:#e6d9ff,color:#302448
  classDef who fill:#e0e0e0,color:#222222
  class L,D,T,P law
  class M,O who
```
*The law speaks to two groups. The vehicle maker must build an honest and protected vehicle. Those who trade or repair vehicles must leave the emission control alone.*

**Tampering** means that somebody inactivates or modifies a system of a vehicle, so that the vehicle no longer fulfils the emission law. Euro 7 defines it broadly. It covers engine, pollution control, traction battery, odometer and the
diagnostic systems, including their software and their data (Regulation (EU) 2024/1257, Article 3(45)).

##### Three words that are easy to mix up

| Word | Who acts? | Idea | Text |
|---|---|---|---|
| Defeat device | Manufacturer | A design element that senses the driving situation in order to weaken the emission control | Regulation (EC) No 715/2007, Article 3(10), ban (with exceptions) in Article 5(2) |
| Manipulation device | Manufacturer | A design element that makes the vehicle look compliant in the test although it is not on the road, or that manipulates data | Euro 7, Article 3(41), ban in Article 4(5) |
| Tampering | The definition names nobody. The ban addresses economic operators and independent operators, for example workshops. | Inactivation or modification of a system | Euro 7, Article 3(45), ban in Article 12(1) |

In the US one paragraph covers both sides: section 203(a)(3) of the Clean Air Act (42 U.S.C. 7522). Part A forbids everybody to remove or disable
emission control. Part B forbids to make, sell or install parts when a principal effect is to bypass it.

##### Duties of the manufacturer under Euro 7
Article 4 of the regulation goes further than a ban:

1. The vehicle must be designed so that its weak points are **minimised** during its whole life (paragraph 7).
   The list includes the fuel and reagent injection, the engine and its control unit, the odometer and the OBD and OBM systems.
2. When a weak point is found, the manufacturer must take all possible measures to remove it, for example with a **software update** (paragraph 8).
3. Protection must not become an excuse. The manufacturer may not refuse the information and tools for compatible replacement parts, unless it shows that
   the refusal is a proportionate measure (paragraph 9).
4. Data on emissions and battery durability have to be transmitted securely, with cybersecurity as in UN Regulation No. 155 (paragraph 11).

Point 3 shows a real conflict of goals. A completely closed system would be easy to protect, but it would also stop honest repairs.

##### Protection has several layers

| Layer | Example | Topic in this repo |
|---|---|---|
| Law | Penalties, inspections, market surveillance | This note |
| Access | Only authorised tools can change software | [Security](../../../11_Basic-Software/14_Security/README.md) |
| Integrity | Software and data are checked with cryptography | [Crypto stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md) |
| Communication | Messages between ECUs are authenticated | [Protected communication](../../../11_Basic-Software/07_Protected-Communication/README.md) |
| Function | EU law for heavy-duty vehicles asks to monitor failures that may come from tampering (Regulation (EU) No 582/2011, Annex XIII, point 9) | General aim only |

No layer is enough alone.

#### 2. In the Reference Package

The package is `NeoEGTaDet`, exhaust-gas tampering detection. It belongs to the exhaust system.

This repository is public. This note stops at the name and the purpose. For the general mechanisms read the topics in the table above and
[fault management](../../../11_Basic-Software/09_Fault-Management/README.md).

#### 3. Worked Example

Are a few vehicles important? Take an invented fleet of 100 vehicles with particulate filters. Each engine produces 1.0 mg/s of soot, and a filter
holds 99 %.

| Fleet | Calculation | Soot in the air |
|---|---|---|
| All filters present | 100 × 0.01 | 1.0 mg/s |
| 2 filters removed | 98 × 0.01 + 2 × 1.0 | 2.98 mg/s |

1. Two vehicles of 100 triple the soot of the whole fleet.
2. Their share is 2.0 ÷ 2.98 = 67 %.

Compare it with a technical improvement. Better filters with 99.5 % would lower the soot of the 98 honest vehicles from 0.98 to 0.49 mg/s. This saves 0.49 mg/s. To repair the two
manipulated vehicles saves 1.98 mg/s, four times as much.

The cleaner the normal vehicle becomes, the more a single manipulated vehicle counts.

#### 4. Elsewhere

| Area | Similar problem |
|---|---|
| Odometer | A lower number raises the price of a used car. Euro 7 names it in the same definition. |
| Tachograph in trucks | Driving times must be recorded honestly, so the device is sealed |
| Electricity meter | The user has a benefit from a false value, so the housing is sealed and the data are signed |

**Related**
- [10 · Inducement](10_inducement.md)
- [05 · Particulate filter](05_particulate_filter.md)
- [Automotive Concepts](../../../../02_Automotive_Concepts/README.md), for the basics of OBD laws

Public sources: EUR-Lex and legislation.gov.uk for the EU texts, US Code for the US.

### Summary Section
<!-- Written by me, from memory, after practising. -->
