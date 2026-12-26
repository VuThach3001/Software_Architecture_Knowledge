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
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_OsOverallConf.xml" }
status: reviewed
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

`NeoIoSrv` has one module per kind of signal (`neo_IoSig…`) and a few modules for the diagnosis of outputs
(`neo_IoDiag…`). Five signal services choose their driver through a **device table**: digital, PWM, analog, input capture
and half bridge. The services for supply voltages and for the clock use similar tables.

The next table shows a possible assignment. It belongs to an **invented** ECU for a small electric drive:

| Service | Signals (invented) | Drivers in the device table |
|---|---|---|
| Digital | 10 | Pin driver, power-stage chip, empty driver |
| PWM | 3 | Pin driver, power-stage chip |
| Analog | 15 | Microcontroller ADC, empty driver |
| Input capture | 2 | Capture driver |
| Half bridge | 1 | Half-bridge chip |

A driver can appear in several tables. The power-stage chip switches both digital and PWM outputs.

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

To see the effect, search the workspace for the name of one output. You find it in **one** configuration file and in many
files of `_neoout`: C, header, ARXML and report files of the signal service, the diagnosis service, the chip driver and
the serial channel.

Do not expect that the file of a service holds every signal of this kind. A variant condition can exclude a container, and other
modules can add signals from their own configuration. The complete list is in the generated table.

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

The output `DemoOut1` is invented: a small load that is switched by an external chip. The order of the steps is the one of
the package. The ids, the periods and the cores A and B are **invented**, and inversion is left out. For a real output, look up
the process of each step in `_neoout/neo_OsArSchedExtn_OsOverallConf.xml`. The entry names its task.

**Request path**

| Step | Who | Core (invented) | Period (invented) |
|---|---|---|---|
| 1 | Application decides "on" | A | 200 ms |
| 2 | Device coordination checks the conditions | A | 10 ms |
| 3 | Device driver part makes on or off from it | A | 30 ms |
| 4 | Power-stage driver calls the service through a small adapter | B | 2 ms |

**Inside step 4**

1. The call is "set signal 4 to active".
2. Row 4 of the signal table: local id 2, device type 1, not inverted.
3. Row 1 of the device table: the chip driver.
4. The driver's set function runs with local id 2. It changes one bit in the data frame of the serial channel.
5. The hardware sends the frame to the chip, and the chip switches the load.

Steps 1 to 4 of the call are normal function calls in the same run of the 2 ms task. No task change is needed.

**How long can it take?** Each step waits at most one period of the next task: $10 + 30 + 2 = 42$ ms after the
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
