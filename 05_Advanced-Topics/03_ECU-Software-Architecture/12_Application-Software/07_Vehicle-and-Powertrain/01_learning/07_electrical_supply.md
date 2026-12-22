---
id: ecu-asw-vehicle-and-powertrain-n-07-electrical-supply
title: Electrical supply
kind: concept
packages: [NeoElSS, NeoElDev]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "3.2, 5.3.3, 6.3.4" }
  code:
    - { package: NeoElDev, path: "NeoElDev/NeoBattU_DD/neobattu_dd.c" }
    - { package: NeoElDev, path: "NeoElDev/NeoBattU_VD/neobattu_vd.c" }
    - { package: NeoElSS, path: "NeoElSS/NeoAlt_Demand/neoalt_demand.c" }
    - { package: NeoElSS, path: "NeoElSS/NeoCoESS_Dem/neocoess_dem.c" }
    - { package: NeoElSS, path: "NeoElSS/NeoCoESS_RcptMng/neocoess_rcptmng.c" }
status: draft
---

# Cornell Notes

## Topic: Electrical supply

### Cue Column
- Why does the engine software care about the generator?
- What happens when the consumers need more power than the generator gives?
- How can a short voltage spike be removed without a slow filter?
- Why do actuators need a correction for the battery voltage?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    E["Engine"] -->|"torque"| G["Generator"]
    G -->|"current"| N["On-board<br/>network"]
    B["Battery"] <-->|"buffer"| N
    N --> C["Consumers"]
    N -->|"voltage"| S["Engine software"]
    S -->|"torque reserve,<br/>speed wish"| E
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    classDef eab fill:#d9f2d9,stroke:#4a7a5a,color:#193c2c
    class E,S app
    class G,N,B,C eab
```
*The generator takes torque from the engine. The voltage tells the software how the network is doing.*

The **generator** turns mechanical power into electrical power. The **battery** is a buffer. When the
consumers need more than the generator gives, the battery supplies the rest. When there is a surplus, the
battery is charged.

The engine software has three reasons to look at the electrical supply:

1. **Torque.** The generator is a load on the crankshaft. A sudden consumer means a sudden torque.
2. **Voltage.** Injectors, valves and motors behave differently at 11 V and at 14 V.
3. **Energy.** The generator can work more when the vehicle slows down and less when the driver wants full
   power. This is called **recuperation**.

AUTOSAR counts the torque of the generator among the ancillary torque losses (`EXP_AIPowertrain` 3.2). The
battery voltage is a common value that is needed for the operation of the engine (5.3.3). The coordination of
electrical energy belongs to the vehicle level (6.3.4).

#### 2. In the Reference Package

Two packages share the work. `NeoElDev` holds the **devices** and measures. `NeoElSS` holds the **supply
system** and decides.

##### Measuring the battery voltage

```mermaid
flowchart LR
    A["ADC"] --> R["Read<br/>1 ms"]
    R --> B["Ring buffer<br/>last samples"]
    B --> K["Choose by rank,<br/>convert<br/>10 ms"]
    K --> V["Battery<br/>voltage"]
    V --> F["Filter and<br/>correction factor<br/>10 ms"]
    classDef eab fill:#d9f2d9,stroke:#4a7a5a,color:#193c2c
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class A,R,B,K eab
    class V,F app
```
*A fast part collects samples. A slower part makes one good value out of them.*

`NeoBattU_DD` has two parts in two tasks. The first part runs every 1 ms and only writes a sample into a ring
buffer. The second part runs every 10 ms. It compares the samples by size and takes the one with a chosen
**rank**, for example the second largest. Then a curve converts the raw value into volts.

Why not a mean value? Switching large consumers makes short spikes and dips. A mean value mixes them into the
result. A rank filter ignores them, as long as there are only a few in the buffer.

`NeoBattU_VD` follows. It offers a filtered voltage and a **correction factor**: nominal voltage divided by
actual voltage. A function that drives a valve multiplies its duty cycle with this factor. The mean voltage at
the coil, and with it the mean current, then stays about the same. Many functions read the factor, so the
formula exists only once.

##### Deciding about generator and energy

| Component | Job |
|---|---|
| `NeoAlt_Demand` | Torque that the generator takes from the engine |
| `NeoCoESS_Dem` | Torque of the supply for the accessory sum, and a wish for a higher idle speed |
| `NeoCoESS_RcptMng` | Energy management: when is generator work cheap? |

**Generator torque.** `NeoAlt_Demand` supports several ways to find the torque. One way uses a map. The most
direct one uses the physics: power divided by angular speed. A torque model of the engine needs such a value to
keep the speed calm when a consumer is switched on.

**Speed wish.** At idle a generator turns slowly and can deliver less. `NeoCoESS_Dem` can therefore express a wish
for a higher engine speed. It only expresses the wish. It does not set the speed itself
([note 05](05_speed_control.md)).

**Energy.** The idea behind `NeoCoESS_RcptMng` fits into one sentence: move the work of the generator to moments
in which the torque costs no fuel. While the vehicle slows down, the wheels drive the engine, and the generator
can use this energy. The details are a choice of the project.

#### 3. Worked Example

All values are invented.

**Balance.** The consumers need 900 W at 14 V. The generator delivers 1,000 W.

- Surplus: 1,000 − 900 = 100 W. The battery is charged with 100 / 14 = 7.1 A.
- A heater with 500 W is switched on. The network now misses 400 W. The battery gives 400 / 12.5 = **32 A** at
  12.5 V.
- A full battery with 60 Ah would last less than 60 / 32 = 1.9 h. The generator must deliver more.

**Torque.** The generator now delivers all 1,400 W with an efficiency of 70 %. It needs 1,400 / 0.7 = 2,000 W at
the shaft.

| Engine speed | Angular speed | Torque at the crankshaft |
|---|---|---|
| 800 rpm | 83.8 rad/s | **23.9 Nm** |
| 2,000 rpm | 209.4 rad/s | **9.5 Nm** |

The same electrical power costs 2.5 times more torque at idle. This is why idle speed is the critical point.

**Rank filter.** Six samples in volts: 13.9, 14.0, 10.2, 14.1, 22.5, 14.0.

- The mean value is 14.8 V. That is 0.8 V above the four normal samples.
- Sorted: 22.5, 14.1, 14.0, 14.0, 13.9, 10.2. The second largest is **14.1 V**. The spike and the dip have no
  effect.

**Correction factor.** A valve needs 60 % duty cycle at a nominal voltage of 14 V. The battery has only 12 V.
The factor is 14 / 12 = 1.167. The new duty cycle is 60 × 1.167 = **70 %**. Check the mean voltage: 0.60 × 14 V =
8.4 V and 0.70 × 12 V = 8.4 V.

#### 4. Elsewhere

Many vehicles have a separate energy manager in a body controller. It measures the battery current, knows the
state of charge and switches off comfort consumers. The engine ECU then receives a generator set point.

For the spike problem a **median** filter is a common alternative. It is a rank filter that takes the middle
value. A low-pass filter is simpler, but it lets a part of each spike through and adds a delay.

**Related**
- [05 · Speed control](05_speed_control.md)
- [09 · Temperature devices](09_temperature_devices.md)
- [IO Services](../../../11_Basic-Software/11_IO-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
