---
id: ecu-bsw-io-services-n-01-io-signal-services
title: IO signal services
kind: concept
packages: [NeoIoSrv, NeoIoExtDev, Mcal, NeoDELib, NeoEngM, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_IOHardwareAbstraction, section: "7.2.1, 7.4.2, 7.10.2.1" }
  code:
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoSigDio" }
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoSigIfAdapt" }
    - { package: NeoIoExtDev, path: "NeoIoExtDev/neo_IoExtNull" }
    - { package: Mcal, path: "Mcal/neo_IoMcuDio" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_GlbSrvElecDd" }
    - { package: NeoConf, path: "NeoConf/NeoIoSrv/neo_IoSigDio/neo_IoSigDio_EcucValues.arxml" }
    - { package: configuration_output, path: "_neoout/neo_IoSigDio_Cfg.c" }
    - { package: configuration_output, path: "_neoout/neo_IoSigDio_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/neo_IoSigPwm_PBcfg.c" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_OsOverallConf.xml" }
status: draft
---

# Cornell Notes

## Topic: IO signal services

### Cue Column
- Where is a signal defined, and who gets a copy of the definition?
- How does one function reach a pin for one signal and an external chip for the next?
- What is an empty driver for?
- How long does a request take from the application to the output?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Caller<br/>knows only a signal id"] --> B["Signal service<br/>neo_IoSigDio"]
  B --> C["Signal table<br/>one row per signal"]
  C --> D["Device table<br/>one row per driver"]
  D --> E["Pin driver"]
  D --> F["External chip driver"]
  D --> G["Empty driver"]
  classDef app fill:#cfe8ff,color:#152f43
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  classDef off fill:#e0e0e0,color:#222222
  class A app
  class B,C,D,F ecu
  class E mcal
  class G off
```
*Two generated tables stand between the caller and the hardware.*

An **IO signal** is one electrical input or output, seen as a name and a value. The caller asks for "lamp
relay, active". It does not ask for a port, a pin or a chip.

A **signal service** is the module that offers this view for one kind of signal: digital, PWM, analog and so on.
The idea and its AUTOSAR rules are in the general topic
[IO hardware abstraction and CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md).
This note opens the digital service of the reference package.

#### 2. In the Reference Package

##### One service per kind of signal

`NeoIoSrv` has 19 modules: 13 signal services or helpers (`neo_IoSig…`) and 6 diagnosis modules (`neo_IoDiag…`).
These five signal services choose their driver through a **device table**:

| Service | Signals | Drivers in the device table |
|---|---|---|
| Digital | 29 | Pin driver, three external chips, empty driver |
| PWM | 16 | Three external chips, empty driver |
| Analog | 43 | Three entries, one of them empty |
| Input capture | 1 | Capture driver, empty driver |
| Half bridge | 7 | Two external chips, empty driver |

The numbers come from the generated configuration. The services for supply voltages and for the clock use similar tables.
The PWM service has no table entry for a microcontroller pin, so a PWM request always goes to a chip driver
or to the empty driver.

##### Defined once

A signal is one container in the configuration of its service. The container holds:

- the name and the direction,
- **connected to**: one text with the device type, the device number and the pin,
- the inversion, the initial state and the initialisation strategy,
- for outputs: the reaction to overload and the settings for the diagnosis.

Nobody types the signal into the chip driver. A build step called a **forwarder** does this. It reads the
device type from the "connected to" text, finds the matching driver, and creates a signal container in the
configuration of that driver. As soon as one signal has diagnosis settings, it also gives the signal list to the
diagnosis service.

```mermaid
flowchart TB
  S["Signal container<br/>written by hand"] --> F["Forwarder of the signal service"]
  F --> X["Configuration of the device driver"]
  F --> Y["Configuration of the diagnosis service"]
  X --> Z["Configuration of the serial channel"]
  S --> H["Signal id and signal table"]
  classDef hand fill:#cfe8ff,color:#152f43
  classDef gen fill:#e0e0e0,color:#222222
  class S hand
  class F,X,Y,Z,H gen
```
*One container feeds every module on the way to the hardware.*

A text search for one real output shows the effect. Its name is in **one** configuration file and in 15
files of `_neoout`: C, header, ARXML and report files of the signal service, the diagnosis service, the chip driver and
the serial channel, plus two generated device files that use the signal.

The file of the digital service does not hold all 29 signals. It has 24 containers. One of them is
excluded by a variant condition, and six more signals are added from the configuration of two other modules.

##### Two tables at run time

The generated signal table has one row per signal with three fields:

| Field | Meaning |
|---|---|
| Local id | The number of the signal inside its driver |
| Device type | Index into the device table |
| Inversion | Pointer to a small function that returns true or false |

The device table holds one pointer per driver. Each points to a structure with four function pointers:
get, set, switch off, set direction. All drivers offer the same structure. A simplified version of the call:

```c
Std_ReturnType Sig_Set(uint16 id, uint8 state)
{
    const SigRow *row = &sigTable[id];
    if (row->isInverted()) {
        state = (state == ACTIVE) ? IDLE : ACTIVE;
    }
    return devTable[row->devType]->set(row->localId, state);
}
```

The real function also checks the id and the initialisation, and reports a wrong call to `Det`.

##### The empty driver as a pattern

One application is built for many ECU variants, and not every variant has the same hardware. Without help, the
application would need an `#if` around each call.

The **empty driver** solves this. It has the same four functions as every other driver, but no hardware behind them.
A write returns `E_OK` and does nothing. A read returns "idle". So the same application code builds and runs in
every variant, and only the generated table differs. The price: **`E_OK` does not prove that an output exists.** Look
at the device type in the generated table.

##### Set and switch off are different requests

The device structure has two functions that can end the activity of an output:

| Function | Meaning | Typical caller |
|---|---|---|
| Set | "The signal shall have this logical value" | Normal control |
| Switch off | "The stage shall be off, whatever was requested before" | Protection, see [note 04](04_device_diagnosis.md), or the normal end of a request |

Two functions keep the two reasons apart. Each driver can then do what fits its hardware.

#### 3. Worked Example

The output `DemoOut1` is invented: a small load that is switched by an external chip. The tasks and periods
are the ones that such an output has in the package. The ids are invented, and inversion is left out.

**Request path**

| Step | Who | Task | Core | Period |
|---|---|---|---|---|
| 1 | Application decides "on" | `NeoTask_C0_Q1_100ms` | 0 | 100 ms |
| 2 | Device coordination checks the conditions | `NeoTask_C0_Q1_20ms` | 0 | 20 ms |
| 3 | Device driver part makes on or off from it | `NeoTask_C0_Q1_50ms` | 0 | 50 ms |
| 4 | Power-stage driver calls the service through a small adapter | `NeoTask_C1_Q1_1ms` | 1 | 1 ms |

**Inside step 4**

1. The call is "set signal 4 to active".
2. Row 4 of the signal table: local id 2, device type 1, not inverted.
3. Row 1 of the device table: the chip driver.
4. The driver's set function runs with local id 2. It changes one bit in the data frame of the serial channel.
5. The hardware sends the frame to the chip, and the chip switches the load.

Steps 1 to 4 of the call are normal function calls in the same 1 ms run. No task change is needed.

**How long can it take?** Each step waits at most one period of the next task: $20 + 50 + 1 = 71$ ms after the
decision in step 1. Run times and jitter are ignored. The signal service adds almost nothing. The delay
comes from the tasks above it.

Now the load moves to a microcontroller pin in the next hardware version. Only the "connected to" text
changes. The generator writes a new row 4 with another device type. Steps 1 to 4 of the request path stay the same.

#### 4. Elsewhere

AUTOSAR describes the IO hardware abstraction as components with ports and recommends one port for each ECU signal.
The caller then uses the RTE instead of a C function with an id.

| | AUTOSAR R19-11 | Reference package |
|---|---|---|
| Access | Port of an ECU abstraction component | Direct C call with a signal id |
| Choice of the driver | Left to the integrator | Two generated tables |
| Missing hardware | Not described here | Empty driver |

Small projects often use a third way: macros that map a signal name to a pin at compile time. This is
faster and needs no tables. But every change of the wiring needs new code for all callers.

**Related**
- [02 · IO diagnosis services](02_io_diagnosis_services.md)
- [03 · External IO chips](03_external_io_chips.md)
- [MCAL in the package](../../10_MCAL/README.md)
- [Package pages: IO services](../../../18_Package-Atlas/13_IO-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
