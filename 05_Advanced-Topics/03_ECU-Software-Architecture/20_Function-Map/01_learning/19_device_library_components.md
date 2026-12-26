---
id: ecu-function-map-n-19-device-library-components
title: "Function map: device library components"
kind: concept
packages: [NeoDELib]
sources:
  code:
    - { package: NeoDELib, path: "NeoDELib" }
status: reviewed
---

# Cornell Notes

## Topic: Function map: device library components

### Cue Column
- What is the difference between a building block and a finished device?
- Which blocks bring a raw signal into the software?
- Where do all raw values of a sensor meet?
- Which block chooses the set point when several requesters want the same actuator?
- Which blocks are servers that others call for a small calculation?

### Notes Section

#### 1. Essence

An engine has many sensors, valves, flaps and pumps. Each needs the same small steps: read a pin, smooth the value, convert it to a physical
unit, check it. In the other direction: choose a wish, limit it, switch a power stage. It would be a waste to write these steps again for
every device.

This note shows a set of **building blocks** for them. Each block is one small AUTOSAR component with **ports**, the defined places where
data goes in and out. A block does not know any device. A **composition** connects several blocks to one complete sensor or actuator, like
bricks in a wall. The same block can then work in many devices, each time with its own memory and its own calibration.

```mermaid
flowchart LR
    PIN["Analogue, PWM,<br/>SENT or digital<br/>input"] --> READ["Read the<br/>raw value"]
    READ --> ARB["Choose the source<br/>and smooth it"]
    ARB --> PHY["Convert to a<br/>physical value"]
    PHY --> SUB["Offer a value<br/>with quality"]
    READ --> CHK["Electrical and<br/>signal checks"]
    REQ["Wish of<br/>a function"] --> SP["Choose the<br/>set point"]
    SP --> LIM["Limit the<br/>movement"]
    LIM --> OUT["Convert to<br/>a duty cycle"]
    OUT --> PS["Drive the<br/>power stage"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef ecu fill:#d9f2d9,color:#193c2c
    class READ,ARB,PHY,SUB,CHK,REQ,SP,LIM,OUT app
    class PIN,PS ecu
```
*Top: the way of a sensor value. Bottom: the way of an actuator request. Every blue box is one or more building blocks.*

#### 2. In the Reference Package

A block in this map shows what the library offers. It does not mean that a project uses it. The neighbours come from the connections in the
library's own compositions and from the calls in the code. "From" names the block that gives a value or a service, "to" names the block that
uses it. SENT is a digital sensor protocol, and PWM is a signal whose on-time carries the value.

##### NeoDELib: from the pin to a raw value

| Component | What it does | Works with |
|---|---|---|
| `NeoDASwCpt_AdcInp` | Reads an analogue sensor voltage and checks its electrical range | to `NeoDASwCpt_ElecRawArbn`, to `NeoDASwCpt_DigInp`, to `NeoDASwCpt_AdcInpMon` |
| `NeoDASwCpt_AdcInpMon` | Judges the check results of the analogue input and reports faults | from `NeoDASwCpt_AdcInp` |
| `NeoDASwCpt_RdntAdcInpAdpr` | Reads the two voltages of a signal that is wired twice | to `NeoDASwCpt_RdntAdcInp` |
| `NeoDASwCpt_RdntAdcInp` | Compares two voltages of one signal and passes on the main one | from `NeoDASwCpt_RdntAdcInpAdpr` |
| `NeoDASwCpt_ElecDiagCoorr` | Tells the PWM input when its electrical diagnosis is meaningful | to `NeoDASwCpt_PwmInp` |
| `NeoDASwCpt_PwmInp` | Measures period and duty cycle of a PWM sensor signal | from `NeoDASwCpt_ElecDiagCoorr`, to `NeoDASwCpt_ElecRawArbn`, to `NeoDASwCpt_PwmInpMon` |
| `NeoDASwCpt_PwmInpMon` | Judges the check results of the PWM input and reports faults | from `NeoDASwCpt_PwmInp` |
| `NeoDASwCpt_SentAcqn` | Fetches the value and extra messages of a SENT sensor | to `NeoDASwCpt_ElecRawArbn`, to `NeoDASwCpt_PhyCnvn`, to `NeoDASwCpt_SentAcqnMon` |
| `NeoDASwCpt_SentAcqnMon` | Judges the check results of the SENT reception and reports faults | from `NeoDASwCpt_SentAcqn` |
| `NeoDASwCpt_SentAdvcdMon` | Checks the status and type information that a SENT sensor sends | – |
| `NeoDASwCpt_DigInp` | Reads a switch from a digital pin or from an analogue voltage | from `NeoDASwCpt_AdcInp`, to `NeoDASwCpt_DigPlausChk` |
| `NeoDASwCpt_DigPlausChk` | Compares a switch with a second signal that must fit to it | from `NeoDASwCpt_DigInp` |

##### NeoDELib: from the raw value to the physical value

| Component | What it does | Works with |
|---|---|---|
| `NeoDASwCpt_ElecRawArbn` | Chooses the raw value from the possible inputs and has it smoothed | from `NeoDASwCpt_AdcInp`, from `NeoDASwCpt_SentAcqn`, to `NeoDASwCpt_PhyCnvn` |
| `NeoDASwCpt_FirFil` | Averages the last samples with a weight for each one | to `NeoDASwCpt_ElecRawArbn`, to `NeoDASwCpt_PhyCnvn`, to `NeoDASwCpt_ActrGovrQly` |
| `NeoDASwCpt_JitCmp` | Holds a value steady while it only trembles a little | to `NeoDASwCpt_ElecRawArbn` |
| `NeoDASwCpt_LpFil` | Smooths a value with a first-order low-pass filter | from `NeoDASwCpt_TiPerdSrv`, to `NeoDASwCpt_ElecRawArbn`, to `NeoDASwCpt_PhyCnvn` |
| `NeoDASwCpt_TiPerdSrv` | Tells a block how much time lies between two of its runs | to `NeoDASwCpt_LpFil` |
| `NeoDASwCpt_ElecGrdtChk` | Checks the raw value of a sensor for sudden jumps | from `NeoDASwCpt_ElecRawArbn` |
| `NeoDASwCpt_SigIntlDiag` | Recognises faults that a sensor reports through special signal values | from `NeoDASwCpt_ElecRawArbn` |
| `NeoDASwCpt_PhyCnvn` | Converts the raw value into a physical value with the sensor curve | from `NeoDASwCpt_ElecRawArbn`, from `NeoDASwCpt_PhyRngChk`, to `NeoDASwCpt_SubFct` |
| `NeoDASwCpt_PhyRngChk` | Checks whether a physical value lies in its possible range | to `NeoDASwCpt_PhyCnvn` |
| `NeoDASwCpt_SubFct` | Offers the measured value or a substitute, together with its quality | from `NeoDASwCpt_PhyCnvn` |

##### NeoDELib: from the wish to the set point

| Component | What it does | Works with |
|---|---|---|
| `NeoDASwCpt_SigIvt` | Turns a request around, so that a request to open becomes a request to close | to `NeoDASwCpt_SpArbn` |
| `NeoDASwCpt_AdvcdTstrSrv` | Brings the request of a workshop tester to the actuator | to `NeoDASwCpt_SpArbn` |
| `NeoDASwCpt_ActrCoorr` | Requests the cleaning movement of an actuator when the situation suits | to `NeoDASwCpt_ActrClng` |
| `NeoDASwCpt_MultiVbr` | Moves a set point back and forth between two positions | to `NeoDASwCpt_ActrClng` |
| `NeoDASwCpt_ActrClng` | Runs the movements that clean an actuator or prepare its learning | from `NeoDASwCpt_ActrCoorr`, from `NeoDASwCpt_MultiVbr`, to `NeoDASwCpt_SpArbn` |
| `NeoDASwCpt_SpArbn` | Chooses one set point from function, tester and cleaning requests | from `NeoDASwCpt_SigIvt`, from `NeoDASwCpt_ActrClng`, to `NeoDASwCpt_GrdtLimn` |
| `NeoDASwCpt_GrdtLimn` | Limits how fast the set point of an actuator may change | from `NeoDASwCpt_SpArbn`, from `NeoDASwCpt_ActrClng` |

##### NeoDELib: from the set point to the power stage

| Component | What it does | Works with |
|---|---|---|
| `NeoDASwCpt_ActrHldILimn` | Lowers the output while an actuator only holds its position | from `NeoDASwCpt_SpArbn`, to `NeoDASwCpt_ActrOutpCnvn` |
| `NeoDASwCpt_ActrOutpCnvn` | Converts the actuator request into a duty cycle for the power stage | from `NeoDASwCpt_ActrHldILimn`, to `NeoDASwCpt_PwrStgDrvrPwm`, to `NeoDASwCpt_PwrStgDrvrDig` |
| `NeoDASwCpt_PwrStgDrvrDig` | Switches a digital power stage and starts its electrical diagnosis | from `NeoDASwCpt_ActrOutpCnvn` |
| `NeoDASwCpt_PwrStgDrvrPwm` | Drives a PWM power stage and starts its electrical diagnosis | from `NeoDASwCpt_ActrOutpCnvn` |
| `NeoDASwCpt_PwrStgDrvrHalfBrdg` | Drives a half-bridge power stage and starts its electrical diagnosis | from `NeoDASwCpt_ActrOutpCnvn` |
| `NeoDASwCpt_SnsrMdl` | Estimates the position of an actuator from its set point, as a substitute value | from `NeoDASwCpt_SpArbn`, from `NeoDASwCpt_ActrOutpCnvn` |
| `NeoDASwCpt_ActrGovrQly` | Rates how well a position controller follows its set point | from `NeoDASwCpt_FirFil` |
| `NeoDASwCpt_DiagGndKng` | Decodes fault messages that a smart actuator sends over its control line | – |

#### 3. Worked Example

**Task:** a new sensor sends its value over SENT, and the physical value looks noisy. A colleague asks where the smoothing belongs.

1. Start where the signal enters. `NeoDASwCpt_SentAcqn` fetches the samples from the sensor. It can pass them
   to the averaging filter, but it does not calculate the average.
2. The map says: to `NeoDASwCpt_ElecRawArbn`. This block chooses the raw value and has it smoothed. It does not smooth itself: it calls
   `NeoDASwCpt_FirFil`, `NeoDASwCpt_JitCmp` and `NeoDASwCpt_LpFil`.
3. The next block is `NeoDASwCpt_PhyCnvn`. It also uses the averaging filter and the low-pass filter, but now for the physical value.
4. So there are two places: before the conversion for electrical noise, and after it for the physical value. Compare the values before and
   after `NeoDASwCpt_PhyCnvn` to see which place fits.
5. Look at `NeoDASwCpt_TiPerdSrv` too. The low-pass filter asks it for the time between two runs. With a wrong time the filter is too slow
   or too fast.

You looked at seven blocks, and you did not need to know the device.

#### 4. Elsewhere
AUTOSAR describes the same idea with component types and prototypes: the type is the block, and each prototype in a composition is one use of
it. The design pattern for sensors and actuators in the AUTOSAR catalogue also divides a device into electrical driver, device driver and
virtual device. Model-based tools offer the same reuse as library blocks with parameters. The older way in the same package is a template that
a generator copies for each device. [Note 20](20_device_library_functions.md) shows the functions behind these templates.

**Related**
- [Device library functions](20_device_library_functions.md) · [How to read the function map](01_how_to_read_the_map.md)
- [Device encapsulation layer](../../12_Application-Software/01_Application-Architecture/01_learning/03_device_encapsulation_layer.md)
- [Package page NeoDELib](../../18_Package-Atlas/08_Device-Encapsulation/01_learning/04_NeoDELib.md)
- [IO signal services](../../11_Basic-Software/11_IO-Services/01_learning/01_io_signal_services.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
