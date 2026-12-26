---
id: ecu-bsw-io-services-n-02-io-diagnosis-services
title: IO diagnosis services
kind: concept
packages: [NeoIoSrv, NeoIoExtDev, NeoDEDia, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_IOHardwareAbstraction, section: "7.1.2, 7.11.2, 7.11.3" }
  code:
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoDiagPs" }
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoDiagAdapt" }
    - { package: NeoDEDia, path: "NeoDEDia/NeoDiaActr_ElecPsDiag" }
    - { package: configuration_output, path: "_neoout/neo_IoDiagPs_Cfg.h" }
    - { package: configuration_output, path: "_neoout/neo_IoDiagPs_Cfg.c" }
    - { package: configuration_output, path: "_neoout/neo_IoDiagPs_PBcfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: IO diagnosis services

### Cue Column
- Why is an error bit useless without its "tested" bit?
- What does a test pulse do, and why is it needed?
- How does the diagnosis service find the right driver?
- Why must exactly one layer evaluate the result?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  L["Load and wires"] --> C["Power stage<br/>measures"]
  C --> D["Chip driver<br/>collects bits"]
  D --> S["Diagnosis service<br/>neo_IoDiagPs"]
  S --> U["Device diagnosis<br/>evaluates"]
  U -.->|"asks for a test pulse"| S
  classDef hw fill:#e0e0e0,color:#222222
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef app fill:#cfe8ff,color:#152f43
  class L,C hw
  class D,S ecu
  class U app
```
*The fault bits travel up. The request for a test travels down.*

A **power stage** is the transistor that switches a load. It can detect four electrical faults:

| Fault | Meaning |
|---|---|
| Short circuit to battery | The output wire touches the supply voltage |
| Short circuit to ground | The output wire touches ground |
| Open load | The wire is broken or the load is missing |
| Over-temperature | The transistor is too hot |

Not every fault is visible at every moment. Take a stage that connects the load to ground. A short to battery
shows as a high current, but only while the stage is **on**. A broken wire shows as a wrong voltage,
but only while the stage is **off**.

So each fault needs two bits: **error** and **tested**. "No error, tested" is a good result. "No error, not
tested" is no result at all.

#### 2. In the Reference Package

##### The module and its tables

`neo_IoDiagPs` offers three main functions for digital and PWM outputs: read the diagnosis, request a test pulse,
and switch the small diagnosis current on or off. The third one belongs to the open-load test.

It finds the driver in two steps, a little different from the signal service:

```mermaid
flowchart LR
  A["Signal id"] --> B["Index table<br/>one small number per signal"]
  B -->|"0"| C["Dummy entry"]
  B -->|"1, 2, 3 …"| D["Diagnosis entries"]
  D --> E["Driver function"]
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef off fill:#e0e0e0,color:#222222
  class A,B,D,E ecu
  class C off
```
*Signals without diagnosis, for example inputs, share one dummy entry. The big entries exist only where they are needed.*

The index table is as long as the signal table, but each row is only one number. A diagnosis entry is bigger. It
holds the driver functions, the local id in that driver, up to four event ids and some options. Digital and PWM
signals have separate tables.

The service has no task of its own. It runs when somebody calls it, in the task of the caller.

##### What the driver returns

The answer is one 32-bit word. Its bits form five groups:

| Group | Content |
|---|---|
| New | The driver has fresh data since the last read |
| Error | One bit per fault type |
| Tested | One bit per fault type |
| Communication | The link to the chip failed |
| Test pulse | Requested, running, finished, aborted |

Reading clears the collected fault bits in the chip driver of our example. Two readers would therefore
take results away from each other. One output needs exactly one reader.

##### One place evaluates

Raw bits become a fault only after an **evaluation**: a state machine with states such as "no fault", "pre-fault",
"fault" and "healing", and a report to the fault management. The package offers two designs for this:

| Design | Who evaluates | Who reports |
|---|---|---|
| Service design | State machine inside `neo_IoDiagPs` | The service, one `Dem` event per fault type |
| Device design | Diagnosis object in `NeoDEDia` | The device layer, one fault check per fault type |

Only one of them may be responsible for an output. Two evaluators would count the same fault twice and could disagree
about its state.

This topic follows the device design. The diagnosis object asks an adapter, `neo_IoDiagAdapt`. The adapter gets the
word from the service, converts the bits to an older layout and hands them over. The service then carries raw
data, and [note 04](04_device_diagnosis.md) shows the evaluation.

The lesson for reading such code: a function in the source shows what is *possible*. The generated table and the
caller show what *happens*.

##### Test pulse

An output can stay in one state for hours. Then some faults are never tested. A **test pulse** solves this:
the driver switches the stage on for a very short time, then off for a very short time, and then restores the wanted
state. The chip can measure in both states. The load is too slow to react.

The configuration decides per signal if test pulses are allowed and how long the active and the idle part
last. The unit is microseconds. A slow relay does not notice a pulse of some hundred microseconds. A fast
valve could move, so the pulse length must fit the load.

#### 3. Worked Example

`DemoOut1` is an invented output with a stage that connects the load to ground. The bit layout below is invented too.

| Bits | 3 | 2 | 1 | 0 |
|---|---|---|---|---|
| Error | Over-temp. | Open load | Short to ground | Short to battery |

Tested bits use the same order in bits 4 to 7. Bit 8 is "new", bit 9 is "communication error".

The output is **off**. A read gives `0x164`:

1. `0x164` = 1 0110 0100 in binary. Bit 8 is set: the data is new.
2. Bits 4 to 7 are `0110`: open load and short to ground were tested.
3. Bits 0 to 3 are `0100`: the open-load error is set.
4. Result: **open load is a fault. Short to ground is good. The other two are unknown.**

Now the diagnosis asks for a test pulse. The stage is on for a moment and then off again. The next word is `0x174`:
new, the first three fault types tested, and still only the open-load error. The pulse added the answer for short to
battery: good. Over-temperature is still unknown.

A third read gives `0x200`. The communication bit is set and nothing is tested. This read says nothing about
the output. The old results must not be changed to "good".

#### 4. Elsewhere

The AUTOSAR specification leaves the diagnosis of an output to the integrator. It shows two examples: reading the
output back through a second pin, and a power-stage chip that delivers its faults over SPI. In both, the software
component gets the diagnosis through a port.

The specification also draws a line. The IO hardware abstraction may switch off an output to protect
the hardware. It must not decide about the recovery. The reference package keeps this line: the
evaluation and the decision to switch on again are above `NeoIoSrv`.

Without a smart chip, the read-back pin is the usual solution. It is cheap, but it cannot tell a
broken wire from a missing supply without extra measurements.

**Related**
- [01 · IO signal services](01_io_signal_services.md)
- [04 · Device diagnosis](04_device_diagnosis.md)
- [IO hardware abstraction in general](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md)
- [Fault management](../../09_Fault-Management/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
