---
id: ecu-asw-fuel-and-injection-n-03-injection-corrections
title: Injection corrections
kind: concept
packages: [NeoInjCor, NeoInjHyd, NeoInjVlv, NeoEpm]
sources:
  code:
    - { package: NeoInjCor, path: "NeoInjCor/NeoFBC_Equal/neofbc_equal.c" }
    - { package: NeoInjCor, path: "NeoInjCor/NeoFBC_WheelLrn/neofbc_wheellrn.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_AddBal/neoinjvlv_addbal.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoIVAdj_Co/neoivadj_co.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjHyd_NCA/neoinjhyd_nca.c" }
    - { package: NeoInjHyd, path: "NeoInjHyd/NeoInjVlv_CalcET/neoinjvlv_calcet.c" }
status: draft
---

# Cornell Notes

## Topic: Injection corrections

### Cue Column
- Why do two equal injectors deliver different quantities?
- What can the engine speed tell about one cylinder?
- What is the difference between a tolerance and a drift?
- Why does a learned value change only in small steps?
- How is one correction shared between several pulses?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  E["Expected value"] --> C{"Compare"}
  M["Measured value"] --> C
  C -->|"plausible"| L["Learn a small part<br/>of the difference"]
  L --> S["Store it in<br/>non-volatile memory"]
  S --> K["Correct the<br/>next pulses"]
  K -.->|"next measurement"| M
  classDef app fill:#cfe8ff,color:#152f43
  classDef mem fill:#e6d9ff,color:#302448
  class E,M,C,L,K app
  class S mem
```
*A learned correction is a slow loop. It keeps its result while the ignition is off.*

The set points of [note 02](02_injection_setpoints.md) assume a perfect injector. A real one differs:

- **Tolerance**: two new injectors are not exactly equal. The difference exists from the first day.
- **Drift**: one injector changes over its life. Surfaces wear, and deposits make holes smaller.

A few milligrams decide about noise and smooth running, so the software corrects both. There are three classic sources of
information:

| Source | What it tells | When it is known |
|---|---|---|
| Measurement in the injector factory | Tolerance of this one injector | Before the first start |
| Engine speed | Differences between the cylinders | While the engine runs |
| Electrical signal of the injector | When the valve or needle really moved | After a pulse |

##### The idea of learning

One measurement is noisy. The software therefore takes over only a part $k$ of the difference:

$$\text{learned}_{new} = \text{learned}_{old} + k \cdot (\text{measured} - \text{learned}_{old})$$

A small $k$ is slow but calm. A large $k$ is fast but follows every disturbance. Three more rules belong to every good
learning function: learn only in suitable conditions, reject implausible measurements, and limit the learned value.

#### 2. In the Reference Package

The name `NeoInjCor` covers only one half. The corrections are spread over two packages:

```mermaid
flowchart TB
  W["Crank speed<br/>NeoEpm"] --> F["NeoInjCor<br/>cylinder balancing"]
  F -->|"mg per cylinder"| B
  subgraph H["NeoInjHyd"]
    B["NeoInjVlv_AddBal<br/>share between pulses"] --> C["NeoInjVlv_CalcET<br/>duration"]
    A["NeoIVAdj_Co<br/>factory values"] --> C
    N["NeoInjHyd_NCA<br/>learned values"] --> C
  end
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#4a3f10
  class F,B,C,A,N app
  class W cdd
```
*Balancing corrects a quantity. The injector corrections change the way from quantity to duration.*

##### Cylinder balancing: `NeoInjCor`

The package has four C files. The main one is `NeoFBC_Equal`. The idea can be explained without its details:

1. Each combustion accelerates the crankshaft a little. A cylinder with less fuel accelerates it less.
2. This pattern repeats with every working cycle, so with every turn of the camshaft. **Band-pass filters** pick out exactly
   these repeating parts of the speed. Slow speed changes by the driver do not pass.
3. A controller for each cylinder calculates a quantity that makes the parts smaller. The result is limited.

The tasks are engine-synchronous, because the signal belongs to angles and not to time.

There is a trap. The speed is measured with a toothed wheel, and its teeth are not perfect. A tooth that is a bit too
wide looks like a slow engine at the same place in every turn. `NeoFBC_WheelLrn` learns these errors. Without it, the balancing
would correct the wheel and not the fuel.

##### Sharing one correction

The balancing gives one number for each cylinder. But there are several pulses. `NeoInjVlv_AddBal` solves this:

- Each pilot gets a part in proportion to its own quantity.
- The main injection gets **the rest**, not its own calculated share.

So rounding errors and limits at the small pulses do not change the sum. The component applies this step late, in the
interrupt that calculates the duration. The newest balancing value is used.

##### Injector corrections: `NeoInjHyd`

| Component | Type | Principle |
|---|---|---|
| `NeoIVAdj_Co` | Tolerance | The factory measures each injector and gives it a code. The workshop enters the code with a tester. The ECU stores it and calculates corrections from it |
| `NeoInjHyd_NCA` | Drift | Compares measured switching events of the injector with the expected ones. It contains a controller and learning functions. Learned values are kept in non-volatile memory |

`NeoInjHyd_NCA` divides its work over many rasters. A 2 ms and a 10 ms process are close to the measurements, and processes with 100 ms and
1,000 ms do the slow parts. An engine-synchronous process belongs to it too. This fits the idea above: measuring is
quick, learning may be slow.

After a replacement of an injector, the old code and the old learned values no longer fit. The workshop must enter the new code, and
the learned values must be reset.

#### 3. Worked Example

We continue with 4 mg pilot and 36 mg main for the cylinder with TDC at 360°. All numbers are **invented**.

**Step 1: balancing.** This cylinder accelerates the crankshaft too little. The controllers give +2 mg here
and −1 mg for each of the other two cylinders. The sum is zero, so the engine torque does not change.

| Pulse | Set point | Correction | Corrected |
|---|---|---|---|
| Pilot | 4 mg | 2 · 4 ÷ 40 = 0.2 mg | **4.2 mg** |
| Main | 36 mg | Rest: 2 − 0.2 = 1.8 mg | **37.8 mg** |
| Sum | 40 mg | 2.0 mg | 42.0 mg |

**Step 2: learned drift.** The injector delivers only a part $r$ of the nominal quantity. New: $r$ = 1.000. The measurements now show
0.945. With $k$ = 0.2:

| Measurement | Learned value |
|---|---|
| Start | 1.000 |
| 1 | 1.000 + 0.2 · (0.945 − 1.000) = 0.989 |
| 5 | 0.963 |
| 10 | 0.951 |
| Many | 0.945 |

**Step 3: use it.** The nominal injector delivers 50 mg per ms. The main pulse needs:

$$\frac{37.8}{50} = 0.756 \text{ ms} \qquad \frac{0.756}{0.945} = 0.8 \text{ ms}$$

0.8 ms is the duration in the example of the injector driver.

**What does one bad measurement do?** Suppose one value is 0.70, because of a disturbance. Without a plausibility check, the learned
value would jump to 0.945 + 0.2 · (0.70 − 0.945) = 0.896. The pulse would become 0.756 ÷ 0.896 = 0.844 ms, and the quantity would be 5.5 % too
large. A check against the expected range simply throws such a value away.

#### 4. Elsewhere

| Alternative | Idea |
|---|---|
| Tighter manufacturing | Less software, more expensive injectors |
| Pressure sensor in each injector | The pressure drop shows the quantity directly |
| Lambda control in gasoline engines | The oxygen in the exhaust shows the error of the total quantity. It also uses a fast controller and a slow learned value |

The same pattern appears in the [driver of the high-pressure pump valve](../../../11_Basic-Software/12_Complex-Drivers/README.md): a nominal
value from maps, plus a learned offset from memory.

**Related**
- [02 · Injection setpoints](02_injection_setpoints.md)
- [04 · Injection hydraulics](04_injection_hydraulics.md)
- [Memory stack](../../../11_Basic-Software/02_Memory-Stack/README.md) (where learned values survive)

### Summary Section
<!-- Written by me, from memory, after practising. -->
