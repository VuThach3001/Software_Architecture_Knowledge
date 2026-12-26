---
id: ecu-mechanisms-in-practice-n-09-power-stage-faults-and-test-pulses
title: Power-stage faults and test pulses
kind: concept
packages: [NeoIoExtDev, NeoIoSrv, NeoDEDia, NeoDELib, NeoDSMBas, NeoConf]
sources:
  spec:
    - { release: R19-11, document: TR_AIDesignPatternsCatalogue, section: "3.8.3.1" }
    - { release: R19-11, document: SWS_IOHardwareAbstraction, section: "7.1.2, 7.11.2, 7.11.3" }
    - { release: R19-11, document: SWS_PWMDriver, section: "7.7, 10.2.4" }
  code:
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoDiagPs" }
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoSigPwm" }
    - { package: NeoDEDia, path: "NeoDEDia/NeoDiaActr_ElecPsDiag" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdActrVdMonLib" }
    - { package: NeoConf, path: "NeoConf/NeoIoSrv/neo_IoSigPwm" }
status: reviewed
---

# Cornell Notes

## Topic: Power-stage faults and test pulses

### Cue Column
- Which faults of a low-side output are visible while it is on, and which while it is off?
- What does 100 % duty mean for the load?
- Why can a duty of 1 % hide a fault?
- What is the difference between "tested" and "no fault"?
- What does a test pulse show, and why does the load not move?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  B["Battery"] --> L["Load<br/>relay coil"]
  L --> P["Output pin"]
  P --> S["Switch in the chip"]
  S --> G["Ground"]
  S -.->|"on: look at the current"| A["Short to battery<br/>Over-temperature"]
  P -.->|"off: look at the voltage"| C["Short to ground<br/>Open load"]
  classDef hw fill:#e0e0e0,color:#222222
  classDef ecu fill:#d9f2d9,color:#193c2c
  class B,L,P,S,G hw
  class A,C ecu
```
*A low-side stage. The chip measures current while the switch is on and voltage while it is off.*

A **low-side** output has its switch between the load and ground. The other end of the load is at battery voltage.
The chip that contains the switch can also measure. But each fault looks different from a good circuit only in one state:

| Fault | On | Off | What the load does |
|---|---|---|---|
| Short to battery | **Visible**: the current does not go through the load, so it is very high | Hidden: the pin is at battery voltage, as it should be | Never works |
| Short to ground | Hidden: the pin is at ground, as it should be | **Visible**: the pin should go up, but stays low | Always on |
| Open load | Only if the chip also checks for a too small current | **Visible**: a small test current moves the free pin to a middle voltage | Never works |
| Over-temperature | **Visible**: a stage with current gets hot | Rare: without current there is little heat | Stops after a while |

For a **high-side** switch, which lies between battery and load, the two short circuits change places.

The general rule: **a fault is visible only when it changes something that the chip measures at this moment.**

#### 2. In the Reference Package

##### Who takes part

| Step | Package | Task |
|---|---|---|
| 1 | `NeoIoExtDev` | The chip driver reads the fault bits |
| 2 | `NeoIoSrv` | `neo_IoDiagPs` hands them over with a common layout |
| 3 | `NeoDEDia` | The diagnosis object checks and reports them |
| 4 | `NeoDSMBas` | One fault check per fault type counts the time ([note 04](04_from_bad_signal_to_stored_fault.md)) |
| 5 | `NeoDELib` | The device layer decides what the output does |

The IO signal in `NeoConf` holds the pin, the polarity, the period, the start value and the lengths of the test pulse. Generators turn it into tables. The device list
connects the output with its fault checks.

##### Polarity: what does 100 % mean?

The **duty** is the active part of each PWM period. The number describes the *signal*, not the load:

| Active level switches the stage | Duty 0 % | Duty 100 % |
|---|---|---|
| on | Stage always off | Stage always on |
| off | Stage always **on** | Stage always **off** |

Both are common. So find three facts first: the polarity of the signal, an inversion in the software, and the reaction of the
chip to the level. The start value needs the same facts, so that the load is off after reset.

##### Why duty near 0 % or 100 % is a problem

The chip needs time to measure. After each switching it must wait until the disturbance is over and the voltage is stable.
If a phase is shorter than this **minimum time**, its faults are not tested.
At exactly 0 % or 100 % one phase does not exist.

##### "Tested" is not "no fault"

| Fault bit | Tested bit | Meaning |
|---|---|---|
| 0 | 1 | Good |
| 1 | 1 | Fault |
| 0 | 0 | **Unknown** |
| 1 | 0 | Also unknown: without the tested bit the fault bit does not count |

"Unknown" must not heal a fault and must not create one.

##### Two filters

1. The **chip filter** works in microseconds. It hides switching disturbances. Its value is in the data sheet.
2. The **software filter** works in milliseconds. It hides loose contacts and short supply dips. Its value is a calibration.

Only tested results may fill the software filter. So the real time depends on how often the output is in the right state.

##### Test pulse

Some outputs stay in one state for hours. Others are switched off *because* of a short to battery, and then nobody can see that the wire is repaired.
A **test pulse** solves both cases: the driver switches the stage on for a very short time, then off, then restores the wanted state.

The pulse has three limits:

- longer than the minimum times of the chip,
- shorter than the reaction of the load,
- rare enough, because each pulse into a real short circuit heats the stage.

Each project decides when it asks for pulses.

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| Short to battery is found, open load never | Duty: is the stage always on? | No off phase |
| Open load is found, short to battery never | Duty: is the stage always off? | No on phase |
| All faults stay "unknown" | Communication with the chip ([note 10](10_smart_chip_registers_and_start_up.md)) | No new data |
| Fault is found on the test bench, not in the car | Length of each phase at the real duty | Phase shorter than the minimum time |
| Load is on when the software says off | Polarity, inversion, then short to ground | Wrong meaning of the duty, or a real fault |
| Confirmation takes much longer than the filter time | Share of tested results | The filter waits for the right state |
| Open load is reported with a good wire | Resistance of the load, test current | A load with high resistance holds the pin too weakly |

#### 3. Worked Example

All names and numbers are invented. `FanDemo_Rly` is a low-side output of the chip `DemoPsc`. The relay coil has 60 Ω and the battery 12 V.

**Currents.** Good circuit: 12 V / 60 Ω = 0.2 A. With a short to battery only the switch and the wire are left, together 0.4 Ω: 12 / 0.4 = 30 A in theory.
A chip limit of 1 A lies between the two. The chip protects itself long before the software reacts.

**Voltages in the off phase.** The chip knows three ranges:

| Pin voltage | Result |
|---|---|
| Above 6 V | Good: the coil pulls the pin up |
| 1.5 V to 6 V | Open load: only the test current acts |
| Below 1.5 V | Short to ground |

**Shortest and longest duty.** The relay holds with less current than it needs to close, so FanDemo uses PWM with a period of 2 ms = 2000 µs.
`DemoPsc` needs at least 60 µs on and 150 µs off. The active level switches the stage on.

- Shortest duty: 60 / 2000 = **3 %**
- Longest duty: 1 − 150 / 2000 = **92.5 %**

In the AUTOSAR scale (32768 = 100 %) these are 983.04 and 30310.4. Round to the safe side: 984 and 30310.

With the opposite polarity the duty is the off part: 150 / 2000 = 7.5 % to 1 − 60 / 2000 = 97 %. Never copy duty limits from one signal to
another. With a period of 1.5 ms the first pair becomes 4 % and 90 %: a higher frequency makes the window smaller.

**Filter time.** The software reads every 20 ms, and each tested read counts for 20 ms. A fault is confirmed after 160 ms of tested, bad results, so after 8 reads. There is a short to battery.

- Output always on: reads at 0, 20, … 140 ms are tested. Confirmed at **140 ms** after the first bad read.
- Output 60 ms on, 100 ms off, repeating: three tested reads per 160 ms. Reads at 0, 20, 40, then 160, 180, 200, then 320, 340 ms. Confirmed at **340 ms**.

If the software counted the untested reads as "good", the filter would be reset in each off phase and the fault would never be confirmed.

**Test pulse.** The output is now off. The pulse is 100 µs on and 200 µs off, longer than 60 µs and 150 µs. Does the relay move? The coil has 0.3 H, so its time
constant is 0.3 / 60 = 5 ms. After 100 µs the current is

$$I = 0.2 \cdot (1 - e^{-0.1/5}) \approx 0.004\ \mathrm{A}$$

This is about 2 % of the normal current: the relay does not move. A short circuit has almost no inductance, so its current is there at once.

FanDemo gives one pulse every 400 ms and needs 4 good results. After a repair the first good pulse comes at most 400 ms later, the fourth after
400 + 3 × 400 = **1600 ms** at most. The stage is on for 100 µs of 400 ms, which is 0.025 % of the time.

#### 4. Elsewhere

The AUTOSAR pattern catalogue names the same three wire faults and says that they can occur in the on state or in the off state (3.8.3.1). The IO hardware abstraction may
cut off an output to protect the hardware, but the recovery is decided by the software component (7.1.2).

Without a smart chip, an input pin can read the output back. This finds a short circuit, but only in the state where the wanted and the real level differ.
So the table of part 1 is still valid. An open load needs an extra resistor or a current measurement.

**Related**
- [08 · An actuator with position control](08_actuator_with_position_control.md)
- [IO services](../../11_Basic-Software/11_IO-Services/README.md) · [Fault management](../../11_Basic-Software/09_Fault-Management/README.md)
- [IO hardware abstraction in general](../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
