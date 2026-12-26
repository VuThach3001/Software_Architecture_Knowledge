---
id: ecu-bsw-io-services-n-04-device-diagnosis
title: Device diagnosis
kind: flow
packages: [NeoDEDia, NeoDELib, NeoIoSrv, NeoDSMBas, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_IOHardwareAbstraction, section: "7.1.2, 7.11.3" }
  code:
    - { package: NeoDEDia, path: "NeoDEDia" }
    - { package: NeoDEDia, path: "NeoDEDia/NeoDiaActr_ElecPsDiag" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_StdActrVdMonLib" }
    - { package: NeoDELib, path: "NeoDELib/NeoDELib_GlbSrvElecDd" }
    - { package: NeoIoSrv, path: "NeoIoSrv/neo_IoDiagAdapt" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDDRC" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_OsOverallConf.xml" }
status: reviewed
---

# Cornell Notes

## Topic: Device diagnosis

### Cue Column
- What does the device diagnosis add to the raw bits of the chip?
- When is a reading not usable, and what happens then?
- How does an electrical fault become a request to switch off?
- Where does the time go between a fault and the switch-off?

### Notes Section

#### 1. Essence

![A switched output and its diagnosis: request on core A, output and fault bits on core B, decision on core A](assets/04_device_diagnosis-output-and-back.svg)
*One output, two cores in this invented schedule. The decision in step 4 changes the output in step 2.*

```mermaid
flowchart LR
  A["Raw bits<br/>error, tested"] --> B["Diagnosis object<br/>one per output"]
  B --> C["Fault check<br/>one per fault type"]
  C -->|"debounced state"| B
  B --> D["Switch-off request"]
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef svc fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  class A ecu
  class B,D app
  class C svc
```
*The object reports to the fault check and reads the confirmed state back.*

One bad reading is not a fault. A plug can shake, the battery voltage can drop for a moment.
**Device diagnosis** turns raw bits into a confirmed statement about one device. It answers three questions:
is the reading usable, has the fault lasted long enough, and what happens to the output?

A **fault check** is the entry of one possible fault in the fault management. It holds the debounce state.
See [Fault management](../../09_Fault-Management/README.md) for what happens after it.

#### 2. In the Reference Package

##### Two generations in one package

`NeoDEDia` holds library functions. Two generations of the power-stage diagnosis live side by side:

| | Older handlers | Newer diagnosis object |
|---|---|---|
| Form | One handler per output type | One object for digital, PWM and others |
| Used by | Hand-written device drivers | Generated device files |

The generated files come from a list of devices. Each entry names the device and its features, for example
"digital output". The generator writes the same template for each device and fills the switches with constants. That is
why these files contain lines such as `#if (1 == 1)`.

##### The object

At initialisation the object gets the signal id and up to four fault checks: short to battery, short
to ground, open load and over-temperature. After that, one function is called in each run:

1. Check that a diagnosis makes sense at this moment. If not, start again from the first state.
2. Read the word through the adapter `neo_IoDiagAdapt`.
3. For each fault type: is there a communication error, or is the tested bit missing? Then report nothing.
4. Otherwise report 0 % or 100 % to the fault check, together with the elapsed time.
5. Read the state of all fault checks and choose the next state of the object.
6. Decide if a test pulse is needed.

```mermaid
stateDiagram-v2
  state "No test" as NT
  state "Wait" as W
  state "No fault" as OK
  state "Pre-fault" as PF
  state "Fault" as F
  state "Healing" as H
  [*] --> NT
  NT --> W: first run
  W --> OK: second run
  OK --> PF: error seen
  PF --> F: debounced
  PF --> OK: error gone
  F --> H: error gone
  H --> OK: healed
```
*The usual way through the states. The fault check decides when "debounced" and "healed" are true.*

Two points are easy to miss:

- **Step 3 is not a gap.** An untested fault keeps its old state. Reporting "good" would heal a real
  fault without a test.
- **The object does not count.** Time and limits belong to the fault check. The object only passes on the
  elapsed time. If a test pulse took three runs, it passes on the time of these runs.

In "pre-fault" and "healing" the object asks for a test pulse in each run, to decide quickly. After a
confirmed fault it waits longer between the pulses. Over-temperature has its own, separate waiting time.
Calibration sets both times and the maximum number of pulses.

##### Conditions for a useful reading

The generated device file calls a monitoring function in `NeoDELib`. This function runs the object and also looks
at the surroundings of the output.

The principle is general: **a measurement is only as good as its conditions.** At a very low supply voltage, for
example, a healthy load can look broken. The result would then be wrong, not only uncertain. So a diagnosis first
checks its conditions and evaluates the bits after that.

##### The loop closes

If a fault check is debounced, the monitoring function sets a switch-off request. The power-stage driver on
another core reads the request in its next run and calls the switch-off
function of the signal service. A switch-off request wins over the normal request.

This is the slow, deliberate reaction of the software. A smart chip can also protect its stage itself, and that is
much faster.

| Question | AUTOSAR R19-11 | Reference package |
|---|---|---|
| Who may switch off to protect hardware? | IO hardware abstraction | The chip itself, and the device layer |
| Who decides about recovery? | The responsible software component | The device layer, with the fault check |
| How does the diagnosis get there? | Through a port | C call through an adapter |

#### 3. Worked Example

The output `DemoOut1` is the invented one of [note 01](01_io_signal_services.md). The steps and their order come from the
package. All numbers and the cores A and B are **invented**: the chip process runs every 20 ms, the diagnosis object every
30 ms and the power-stage driver every 2 ms. All tasks start at 0 ms, and the fault check needs 180 ms of error. Test pulses
and run times are left out. The schedule report shows the real tasks of a project.

The fault check first compares the time that it has collected with the limit. Only then it adds the time of the new
report. So the first report starts the count, and the limit is seen one report after it was filled.

The output is on. At 13 ms its wire touches the battery voltage. (The chip's own protection is left out.)

| Time | Task and core | What happens |
|---|---|---|
| 13 ms | – | Short circuit. The chip measures it |
| 20 ms | 20 ms task, core B | Chip driver sends the next read commands |
| 40 ms | 20 ms task, core B | Chip driver stores error and tested bit |
| 60 ms | 30 ms task, core A | Object reads the word and reports 100 % with 30 ms. Collected after it: 30 ms. State: pre-fault |
| 90, 120, 150, 180, 210 ms | the same | Collected: 60, 90, 120, 150, then 180 ms. State: still pre-fault |
| 240 ms | the same | The check finds 180 ms. The fault is confirmed. Switch-off request in the same run |
| 242 ms | 2 ms task, core B | Power-stage driver switches the output off |

From the short circuit to the switch-off by software: $242 - 13 = 229$ ms.

Where does the time go?

- 27 ms until the bits are stored,
- 20 ms until the 30 ms task looks at them,
- 180 ms until the debounce time is complete,
- 2 ms for the change to the other core.

A faster chip process would save only a small part. The debounce time is the big part, and it is there on purpose.
Short circuits that damage the stage are too fast for this path. That is why the chip protects itself.

#### 4. Elsewhere

With pure AUTOSAR modules, the software component reads the fault through a port and calls
`Dem_SetEventStatus` with "prefailed" or "prepassed". `Dem` debounces, and `FiM` tells the component
which functions are inhibited. The parts are the same as here: raw result, debouncing, reaction. Only the borders are
different.

`NeoDELib` also contains a component version of the digital power-stage driver, with ports instead of direct calls.
The path in this note does not use it.

A very simple ECU skips the debouncing and switches off at the first error bit. This reacts faster,
but one disturbance on the wire is then enough to lose the function.

**Related**
- [02 · IO diagnosis services](02_io_diagnosis_services.md)
- [03 · External IO chips](03_external_io_chips.md)
- [Fault management](../../09_Fault-Management/README.md)
- [Package pages: IO services](../../../18_Package-Atlas/13_IO-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
