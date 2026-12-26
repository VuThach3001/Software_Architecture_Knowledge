---
id: ecu-bsw-calibration-and-measurement-n-07-calibration-wake-up
title: Calibration wake-up
kind: flow
packages: [NeoCalSup, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.2.9.1.2" }
  code:
    - { package: NeoCalSup, path: "NeoCalSup/neo_CalWup/neo_CalWup_Init.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_CalWup/neo_CalWup_Os.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Dme/neo_Dme.c" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Startup.c" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Cfg.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: reviewed
---

# Cornell Notes

## Topic: Calibration wake-up

### Cue Column
- What does the engineer lose when the ECU switches off?
- Which OS feature keeps the engine application silent?
- Which software still runs in this mode, and which does not?
- Why is a new start the clean way back to normal operation?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  O["ECU off"] --> S["Startup"]
  S --> Q{"Which mode?"}
  Q -->|"normal"| N["Normal operation<br/>full application"]
  Q -->|"calibration<br/>wake-up"| C["Small task set<br/>calibration only"]
  C -->|"new start"| S
  classDef app fill:#cfe8ff,color:#17324d
  classDef drv fill:#fff3b0,color:#4a4010
  classDef os fill:#e0e0e0,color:#222222
  class N app
  class C,Q drv
  class O,S os
```
*The ECU decides once per start. There is no direct way from one mode to the other.*

Changed parameters live in RAM. Without supply, normal RAM forgets them. And an ECU without
supply does not answer a tool. Yet an engineer wants to prepare the next data set while the engine
stands still.

**Calibration wake-up** solves this. The ECU runs, but the engine application does not. The tool can
read and prepare data, and no control function reacts to half-prepared values.

> [!NOTE]
> How the ECU decides on this mode, how long it stays in it and when it leaves it are part of the access
> rules. These notes do not describe them.

#### 2. In the Reference Package

##### One OS, two application modes

The state manager calls `neo_CalWup` during the driver initialisation, before the OS runs. Two results
are possible:

- **Normal start.** The function returns, and the startup goes on with the remaining drivers.
- **Calibration wake-up.** The function starts the OS with the application mode `NEO_CALIBRATION_WAKEUP`.
  This call never returns, so the rest of the normal startup does not run.

One core decides. The other cores wait in a loop until the result is known. Then each one follows
with the same application mode or continues normally. Without this wait the cores could start in
different modes.

The application mode is a standard OS feature. It selects the tasks that start automatically. Here
this is one init task that belongs only to this mode. No other start condition is needed to keep the engine
application silent: its tasks are simply never activated.

##### The small task set

```mermaid
flowchart TB
  I["Ini"] --> E["IniEnd<br/>starts the schedule table"]
  E --> A["Base task<br/>one on each core"]
  A -->|"every n-th run"| B["Slow task"]
  A -->|"every m-th run"| D["Slower task"]
  classDef os fill:#e0e0e0,color:#222222
  class I,E,A,B,D os
```
*The cyclic tasks of the mode, simplified. The slower rasters have no timer of their own.*

| Part | What it does in this mode |
|---|---|
| Ini, IniEnd | initialise a few services, then start the cycle |
| base task of one core | main function of the XCP module, basic services, activation of the slower tasks |
| base task of every core | cache handling of `neo_Dme`, as in note 03 |
| slower tasks | few basic services |
| background task | copy jobs of `neo_Dme` |

The file names in the folder `rtegen` show the tasks of this mode with their cores and periods.

The engine application is not in this list. No torque, injection or air function runs, so nobody
reacts to a half-prepared map.

What the notes 03 and 04 say about the write path stays valid. The same functions copy the blocks, write
the entries and invalidate the caches. Even the measurement goes on, because the task end hooks still
copy the measured values.

##### Why the way back is a new start

The initialisation of the application never ran. Neither did the part of the driver initialisation that
follows the decision. A switch to the normal task set would find tasks, drivers and data in an unusual
state. A new start costs a moment and gives a known state.

#### 3. Worked Example

**One more cell.** All numbers of this part are invented. In note 04 the engineer raised one cell of
`Demo_trqLim_MAP` to 240 Nm. Now the engine is off, and the ECU runs in calibration wake-up. The engineer
also raises the cell at 3,000 rpm and 90 °C from 210 to 230 Nm.

| Question | Calculation | Result |
|---|---|---|
| index of the cell | 2 × 3 + 2 | 8 |
| flash address | 0x9004_2A42 + 8 × 2 | 0x9004_2A52 |
| RAM address | 0x7000_7000 + 0xA52 | 0x7000_7A52 |
| new raw value | 230 / 0.1 | 2300 |

The block is already in RAM, so nothing is copied. No engine function interpolates the map in this mode.
But the engineer can calculate what the application would read at 2,500 rpm and 65 °C:

- At 2,000 rpm: 175 Nm, as before.
- At 3,000 rpm: 240 + 0.5 × (230 − 240) = 235 Nm.
- Between them: 175 + 0.5 × (235 − 175) = **205 Nm** instead of 200 Nm.

At the end the engineer saves the data set on the PC. RAM is not a safe place for a day of work.

**Rate division.** These numbers are invented too. A 5 ms task activates a 20 ms task every fourth time and a
100 ms task every twentieth time. The counters start at 2 and 7. So the 20 ms task is activated in the 5 ms
cycles 2, 6, 10 and so on, and the 100 ms task in the cycles 7, 27 and 47. After one common start both
never meet in one cycle, because one series is even and the other is odd. This spreads the load.

#### 4. Elsewhere

A simple project can do without this mode. The engineer keeps the ignition on, or loads all changes
again after each start. A phone solves a related problem with a recovery mode: a second, small system
starts instead of the normal one, and a restart leads back.

**Related**

- [Overlay RAM and data sets](04_overlay_ram_and_data_sets.md): the data that should stay alive.
- [Init, shutdown and special tasks](../../../09_OS-and-Scheduling/01_learning/13_init_shutdown_and_special_tasks.md): the schedule table of this mode.
- [Startup and shutdown](../../../08_Startup-and-Shutdown/README.md): the point where the state manager decides.
- [Calibration support package tour](01_calibration_support_package_tour.md): back to the overview.

### Summary Section

<!-- Written by me, from memory, after practising. -->
