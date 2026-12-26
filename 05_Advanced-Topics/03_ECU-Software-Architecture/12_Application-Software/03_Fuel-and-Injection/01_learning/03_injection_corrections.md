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
status: reviewed
---

# Cornell Notes

## Topic: Injection corrections

### Cue Column
- Why do two equal injectors deliver different quantities?
- What can the engine speed tell about one cylinder?
- What is the difference between a tolerance and a drift?
- Why does a learned value change only in small steps?
- Which rules can share one correction between several pulses?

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
  F -->|"correction<br/>per cylinder"| H
  subgraph H["NeoInjHyd"]
    A["NeoIVAdj_Co<br/>factory values"] --> C["From quantity<br/>to duration"]
    N["NeoInjHyd_NCA<br/>learned values"] --> C
  end
  classDef app fill:#cfe8ff,color:#152f43
  classDef cdd fill:#fff3b0,color:#4a3f10
  class F,C,A,N app
  class W cdd
```
*Balancing looks at the engine. The injector corrections look at one injector.*

| Component | Package | Job |
|---|---|---|
| `NeoFBC_Equal` | `NeoInjCor` | Balances the cylinders |
| `NeoFBC_WheelLrn` | `NeoInjCor` | Learns the errors of the toothed wheel |
| `NeoInjVlv_AddBal` | `NeoInjHyd` | Brings the balancing value to the pulses |
| `NeoIVAdj_Co` | `NeoInjHyd` | Tolerance: values from the injector factory |
| `NeoInjHyd_NCA` | `NeoInjHyd` | Drift: learned values of the injector |

The rest of this part explains the general idea behind each job. It does not describe the control law of the product.

##### Cylinder balancing

Each combustion accelerates the crankshaft a little. A cylinder with less fuel accelerates it less. So the engine speed contains a pattern
that repeats with every working cycle. A textbook balancing works in three steps:

1. **Compare.** Take the speed rise of each cylinder and subtract the average of all cylinders. A speed change by the driver acts on all
   cylinders and disappears in this difference.
2. **Correct slowly.** Give a weak cylinder a little more fuel and a strong one a little less, and look again after some cycles.
3. **Keep the sum.** All corrections together must be zero. Balancing makes the cylinders equal. It must not change the engine torque.

There is a trap. The speed is measured with a toothed wheel, and its teeth are not perfect. A tooth that is a bit too
wide looks like a slow engine at the same place in every turn. The balancing would then correct the wheel and not the fuel. So the wheel
errors must be known first.
[Torque correction](../../04_Combustion/README.md) in the combustion topic calculates such an error.

##### Sharing one correction

The balancing gives one value for each cylinder. But there are several pulses. Three simple rules are possible:

| Rule | Good | Weak |
|---|---|---|
| Only the main injection changes | The small pilot stays as planned | The ratio of the pulses changes |
| Each pulse changes by the same percentage | The ratio stays | Very small changes at the pilot |
| Each pulse changes by the same mass | Simple | Too much for a small pilot |

##### Tolerance and drift

**Tolerance** can be measured once. A common method: the factory measures each injector and prints a code on it. The workshop enters the
code with a tester, and the ECU calculates corrections from it.

**Drift** must be learned in the vehicle. The software compares what an injector does with what it should do, and stores the difference in
non-volatile memory. The measurement belongs to one short pulse, so it must be quick. The learning may be slow, because wear needs many
hours.

After a replacement of an injector, the old code and the old learned values no longer fit. The workshop must enter the new code, and
the learned values must be reset.

#### 3. Worked Example

We continue with 4 mg pilot and 36 mg main for the cylinder with TDC at 360°. All numbers are **invented**.

**Step 1: balancing.** The speed rises after the three combustions are 18, 21 and 21 rpm. The average is 20 rpm. Our cylinder is the first
one. We choose a simple rule: 2.5 % more fuel for each rpm that is missing.

| Cylinder | Rise | Difference to the average | Correction |
|---|---|---|---|
| Ours | 18 rpm | −2 rpm | +5 % |
| Second | 21 rpm | +1 rpm | −2.5 % |
| Third | 21 rpm | +1 rpm | −2.5 % |

The sum is zero, so the engine torque does not change. We share the value by the second rule, with the same percentage for each pulse:

| Pulse | Set point | Corrected |
|---|---|---|
| Pilot | 4 mg | 4 · 1.05 = **4.2 mg** |
| Main | 36 mg | 36 · 1.05 = **37.8 mg** |
| Sum | 40 mg | 42.0 mg |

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

The same pattern appears in the [adaptation of a solenoid valve](../../../11_Basic-Software/12_Complex-Drivers/README.md): an expected
value, plus a learned offset from memory.

**Related**
- [02 · Injection setpoints](02_injection_setpoints.md)
- [04 · Injection hydraulics](04_injection_hydraulics.md)
- [Memory stack](../../../11_Basic-Software/02_Memory-Stack/README.md) (where learned values survive)

### Summary Section
<!-- Written by me, from memory, after practising. -->
