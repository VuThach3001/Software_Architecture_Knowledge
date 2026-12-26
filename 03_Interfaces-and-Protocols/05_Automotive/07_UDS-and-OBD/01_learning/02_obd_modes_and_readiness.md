---
id: uds-and-obd-n-02-obd-modes-and-readiness
title: OBD modes and readiness
kind: concept
packages: [NeoDiaBas, NeoComPtc]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.4.4.6.3, 7.5.2.6.2, 7.5.3.3, 7.5.3.4, 7.5.3.5, 7.5.3.6" }
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.9.3, 7.9.4, 7.9.5.7" }
  code:
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_srv1" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_srv37" }
    - { package: NeoComPtc, path: "NeoComPtc/neo_DiagAdapt" }
  ref:
    - { title: "ISO 15031-5 Road vehicles - Communication between vehicle and external equipment for emissions-related diagnostics - Part 5: Emissions-related diagnostic services" }
    - { title: "SAE J1979 E/E Diagnostic Test Modes" }
    - { title: "California Code of Regulations, title 13, section 1968.2", section: "(c), (d)(9.2), (g)(4.1), (g)(4.4)", url: "https://www.law.cornell.edu/regulations/california/13-CCR-1968.2" }
    - { title: "OBD-II PIDs, Wikipedia", url: "https://en.wikipedia.org/wiki/OBD-II_PIDs" }
status: reviewed
---

# Cornell Notes

## Topic: OBD modes and readiness

### Cue Column
- Why can a cheap tester read the engine faults of every car?
- What does each of the services 01 to 0A answer?
- How do two bytes become a code like P0301?
- What is the difference between a pending, a confirmed and a permanent code?
- What do the four bytes of PID 01 say?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  T["Any OBD tester"] --> Q["What is happening?<br/>01 values · 02 freeze frame"]
  T --> F["What is broken?<br/>07 pending · 03 confirmed · 0A permanent"]
  T --> R["Were the tests finished?<br/>01 with PID 01, readiness"]
  T --> C["Start again<br/>04 clear"]
  C -.->|"resets"| R
  classDef ext fill:#e0e0e0,color:#222222
  classDef svc fill:#e6d9ff,color:#302448
  class T ext
  class Q,F,R,C svc
```
*Three questions and one action. Clearing the faults also clears the proof that the tests have run.*

A fault in the exhaust system can raise the emissions without any change that the driver feels. So the law demands **on-board
diagnostics** (OBD): the vehicle tests its emission-related parts, switches on a **warning lamp** (MIL, malfunction indicator lamp) and gives the data to
everybody. Connector, protocol and scaling are fixed by standards. One tester therefore fits all cars. The legal side is in
[OBD legislation basics](../../../../05_Advanced-Topics/02_Automotive_Concepts/01_learning/06_obd_legislation_basics.md).

##### The ten services

| Service | Content |
|---|---|
| `01` | Current values |
| `02` | **Freeze frame**: values stored together with a fault |
| `03` | Confirmed trouble codes |
| `04` | Clear trouble codes, freeze frame and readiness |
| `05` | Results of oxygen sensor tests, not used on CAN |
| `06` | Results of the monitors, with their limits |
| `07` | Pending trouble codes |
| `08` | Control of a system or a test |
| `09` | Vehicle information, for example the vehicle identification number |
| `0A` | Permanent trouble codes |

A positive answer starts with service + `0x40`. In service `01` a **PID** (parameter identifier) of one byte selects the value. The tester
normally asks all ECUs at once. An ECU without this value stays silent.

##### Support bits and scaling

PID `00` asks "which of the PIDs `01` to `20` exist?". The answer has 32 bits, the highest bit first. The last bit stands for PID `20`,
which asks the same question for `21` to `40`.

| PID | Value | Formula, with data bytes A and B |
|---|---|---|
| `05` | Coolant temperature | A − 40 °C |
| `0C` | Engine speed | (256 × A + B) / 4 rpm |
| `0D` | Vehicle speed | A km/h |

[OBD values and support bits](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/19_Mechanisms-in-Practice/01_learning/13_obd_values_and_support_bits.md)
shows the way from a variable to such a byte.

##### A trouble code in two bytes

| Bits | Content |
|---|---|
| 15–14 | Letter: `00` = P powertrain, `01` = C chassis, `10` = B body, `11` = U network |
| 13–12 | Second character, 0 to 3. 0 means a standard code, 1 a code of the manufacturer. The meaning of 2 and 3 depends on the letter |
| 11–0 | Three hexadecimal characters |

For P0301 all four upper bits are 0, so the bytes are `03 01`. This code means "misfire in cylinder 1".

##### Three states of a code

| Code | Stored when | Cleared by `04`? |
|---|---|---|
| Pending | A monitor finds the fault for the first time | Yes |
| Confirmed | The fault is found again, typically in the second driving cycle. The lamp comes on. | Yes |
| Permanent | A confirmed code has switched on the lamp | **No** |

A **driving cycle** goes from an engine start to the engine stop. The time until the next start can belong to it. A **warm-up cycle** needs real heating. In
California the coolant must rise by about 22 °C or more and reach about 71 °C, or 60 °C for diesel engines.

The permanent code closes a loophole. Without it, somebody could clear the memory just before an inspection. The ECU removes this
code by itself, after its own tests have shown that the fault is gone.

##### Readiness: PID 01 byte by byte

"No fault stored" is good news only if the tests have really run. **Readiness** tells this for the time since the last clear. PID `01` has four data bytes:

| Byte | Bits | Content |
|---|---|---|
| A | 7 | Lamp is commanded on |
| A | 6–0 | Number of confirmed codes |
| B | 0, 1, 2 | Misfire, fuel system, components: 1 = supported |
| B | 3 | 0 = spark ignition, 1 = compression ignition |
| B | 4, 5, 6 | The same three groups: 1 = **not** complete |
| B | 7 | Reserved |
| C | 0–7 | Other groups: 1 = supported |
| D | 0–7 | The same groups: 1 = **not** complete |

For spark ignition, the bits of C and D mean: 0 catalyst, 1 heated catalyst, 2 evaporative system, 3 secondary air, 5 oxygen
sensor, 6 oxygen sensor heater, 7 exhaust gas recirculation or valve timing. Bit 4 is the petrol particle filter in the newest lists. Older
sources describe it differently.

For compression ignition they mean: 0 hydrocarbon catalyst, 1 NOx after-treatment, 3 boost pressure, 5 exhaust gas sensor, 6 particle filter,
7 exhaust gas recirculation or valve timing. So read bit 3 of B before you decode C and D.

Mind the direction: in B (bits 4 to 6) and D, **0 is the good value**. A group that is not supported also has 0, so always read the "supported" bits first.

The **in-use ratio** is a related number: it says how often a monitor really ran, compared with normal driving.

##### OBD on UDS

Newer rules move OBD to UDS (SAE J1979-2). Values then come with service `22` (PID `0C` becomes DID `F4 0C`), trouble codes with `19`, and
clearing with `14`. A code then has three bytes. In California, a
manufacturer may use this from model year 2023 and must use it from model year 2027.

#### 2. In the Reference Package

The Dcm in `NeoComDia` receives an OBD request. The adapter `neo_DiagAdapt` in `NeoComPtc` passes it to `NeoDiaBas`, which has one folder per
service or group of services. Services `03`, `07` and `0A` share a handler, because their answers have the same format.

- [OBD modes](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/08_Diagnostic-Communication/01_learning/04_obd_modes.md): adapter and support mask.
- [OBD base services](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/09_Fault-Management/01_learning/09_obd_base_services.md): where each service gets its data.

#### 3. Worked Example

An **invented** car with a petrol engine. The answers are shown without the transport protocol.

**Which PIDs exist?** `01 00` → `41 00 98 18 00 01`

| Byte | Bits | PIDs |
|---|---|---|
| `98` | `1001 1000` | `01`, `04`, `05` |
| `18` | `0001 1000` | `0C`, `0D` |
| `00` | `0000 0000` | none of `11` to `18` |
| `01` | `0000 0001` | `20`: ask again |

**Values.** `41 0C 0C B2`: the first `0C` is the PID. (256 × 12 + 178) / 4 = 812.5 rpm. `41 05 5A`: 90 − 40 = 50 °C. `41 0D 30`: 48 km/h.

**Status.** `01 01` → `41 01 82 07 65 05`

| Byte | Bits | Reading |
|---|---|---|
| A = `82` | `1000 0010` | Lamp on, 2 confirmed codes |
| B = `07` | `0000 0111` | Spark ignition. Misfire, fuel system and components are supported and complete. |
| C = `65` | `0110 0101` | Supported: catalyst, evaporative system, oxygen sensor, oxygen sensor heater |
| D = `05` | `0000 0101` | **Not complete**: catalyst, evaporative system |

So the catalyst and the evaporative system have no complete result since the last clear. Perhaps the memory was cleared a short time ago, or the
conditions for these tests did not occur yet.

**Which faults?** `03` → `43 02 03 01 C1 23`

1. `43` is the answer to `03`. On CAN, the next byte is the number of codes: 2. It fits byte A above.
2. `03 01`: the upper bits `0000` give P and 0. The code is **P0301**.
3. `C1 23`: `C` = `1100`. `11` gives U, `00` gives 0. The code is **U0123**.

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| `03` gives no code (`43 00`), but `0A` shows a code | Readiness, date of the last clear | Memory was cleared, the proof of repair is still missing |
| No code, but the inspection is refused | Bytes C and D | Too many groups are not complete |
| `07` shows a code, the lamp is off | Next driving cycle | Pending faults do not switch on the lamp |
| Your own decoder shows C0302 | Start position | It read `43 02`, the service and the count, as a code |

#### 4. Elsewhere

UDS diagnosis of the manufacturer covers all functions of a vehicle, but the manufacturer defines its content. OBD covers only
emission-related data, but the meaning of each byte is public. Trucks can use other forms: SAE J1939 with its own messages, or
WWH-OBD, which is based on UDS.

**Related**
- [01 · UDS services and sessions](01_uds_services_and_sessions.md)
- [DEM](../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/01_learning/03_dem.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
