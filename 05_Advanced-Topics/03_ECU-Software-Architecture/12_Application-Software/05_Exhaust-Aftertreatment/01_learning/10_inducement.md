---
id: ecu-asw-exhaust-aftertreatment-n-10-inducement
title: Inducement
kind: concept
packages: [NeoIndcMngt]
sources:
  code:
    - { package: NeoIndcMngt, path: "NeoIndcMngt" }
status: reviewed
---

# Cornell Notes

## Topic: Inducement

### Cue Column
- Why does the law want the vehicle to motivate its user?
- What is the difference between an OBD lamp and an inducement?
- Which texts of the EU and the UN contain the rules?
- Why does the software of such a function need to adapt to the market?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  U["User<br/>pays and refills"] --> V["Vehicle with<br/>SCR system"]
  V --> A["Clean air<br/>for everybody"]
  L["Law"] --> M["Manufacturer<br/>builds inducement in"]
  M --> V
  V -->|"information and<br/>motivation"| U
  classDef phy fill:#e0e0e0,color:#222222
  classDef law fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  class U,A phy
  class L,M law
  class V app
```
*The user has the cost, and everybody has the benefit. Inducement connects the two.*

**Inducement** means that the vehicle motivates its user to keep the NOx control working. The word comes from the law. It is needed because of
a special property of SCR: the engine runs without urea just as well as with it. An empty fuel tank stops the car. An empty reagent tank changes
nothing that the driver can feel, but the NOx is no longer reduced.

So the law does not rely on good will alone. It asks the manufacturer to inform the user and to ensure that the reagent is used.

##### Not the same as other reactions of a vehicle

| Reaction | Protects | Reason |
|---|---|---|
| OBD lamp | The air | A part is broken, and a workshop should repair it |
| Limp-home mode | People and the engine | A technical risk |
| Inducement | The air | The user has to act for the emission control. The vehicle itself could drive normally. |

This makes the design unusual, because the function addresses a vehicle that is technically able to drive. The legal texts describe in detail how such a
system has to behave.

##### Where the rules are

| Text | Scope | Content |
|---|---|---|
| Regulation (EU) 2017/1151, Annex XVI | Cars and vans, EU, before Euro 7 | Requirements for vehicles that use a reagent. It refers to UN Regulation No. 83, Appendix 6. |
| Regulation (EU) No 582/2011, Annex XIII | Heavy-duty vehicles, EU | Correct operation of NOx control measures, with a warning system (point 4) and an inducement system (point 5) |
| Regulation (EU) 2024/1257 ("Euro 7"), Article 3(70) and Article 4(6)(f) | Cars, vans and heavy vehicles, EU | Defines and requires a **low-reagent driver warning system** |
| 40 CFR 1036.111 | Heavy-duty engines, US | Inducements related to SCR |

The EU text for heavy-duty vehicles knows two stages. The first one, *low-level inducement*, reduces the maximum engine torque by 25 %. The
second one, *severe inducement*, limits the vehicle speed to 20 km/h (Regulation (EU) No 582/2011, Annex XIII, points 5.3 and 5.4, version of
1 July 2013).

Euro 7 applies to new types of cars and vans from 29 November 2026, and to new types of heavy vehicles from 29 May 2028 (Article 21).

##### The rules are moving
In the US the environmental agency EPA finalized a change on 18 December 2026. For newly manufactured diesel vehicles it replaces the required
limits of engine power and vehicle speed by audible and visible notifications (EPA web page of the final rule, read in December 2026).

This shows an important point for software: the rules depend on **market, vehicle class and model year**, and they change. A design has to allow for
that.

> [!NOTE]
> The legal cases and their details are in the texts above. For real work, use the version that is valid for your market.

#### 2. In the Reference Package

The package is `NeoIndcMngt`, inducement management. It belongs to the exhaust system.

This repository is public. This note therefore stops at the name and the purpose of the package. General topics
that help to read any function of this kind are [fault management](../../../11_Basic-Software/09_Fault-Management/README.md),
[communication services](../../../11_Basic-Software/04_Com-Services/README.md) and [engine coordination](../../06_Engine-Coordination/README.md).

#### 3. Worked Example

Why does the law care so much? Compare the same invented vehicle with and without a working SCR system. It uses the exhaust of
[note 01](01_exhaust_model.md) and drives for one hour.

1. NOx from the engine: 1.0 mmol/s × 46 mg/mmol = 46 mg/s.
2. In one hour: 46 × 3600 = 165.6 g.
3. With SCR, 5 % is left: 8.3 g.

| | NOx per hour |
|---|---|
| SCR works | 8.3 g |
| SCR does not work | 165.6 g |

One vehicle without a working system emits as much as **20 vehicles** with one. Now take a fleet of 100 vehicles in which 5 do not work:

1. 95 × 8.28 = 787 g, and 5 × 165.6 = 828 g.
2. The 5 vehicles emit more than the other 95 together.

So a small number of vehicles decides about the result of the whole fleet. This is why the law cares about each of them.

#### 4. Elsewhere

| Area | How it creates motivation |
|---|---|
| Seat belt | An acoustic reminder |
| Periodic inspection | No sticker without a passed test |
| Economy | A tax or toll that depends on the emission class |

**Related**
- [11 · Tampering detection](11_tampering_detection.md)
- [Automotive Concepts](../../../../02_Automotive_Concepts/README.md), for the basics of OBD laws

Public sources: EUR-Lex and legislation.gov.uk for the EU texts, the Code of Federal Regulations and EPA for the US.

### Summary Section
<!-- Written by me, from memory, after practising. -->
