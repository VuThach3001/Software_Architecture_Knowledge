---
id: ar-mcal-n-06-watchdog-driver
title: Watchdog driver
kind: concept
packages: [Mcal, NeoWdgS, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_WatchdogDriver, section: "1, 7.5, 7.6, 7.7, 8, 8.3.1, 8.3.2, 8.3.3" }
    - { release: R19-11, document: SWS_WatchdogInterface, section: "1, 7.1, 8.3, 8.3.2" }
  code:
    - { package: Mcal, path: "Mcal/Wdg" }
    - { package: NeoWdgS, path: "NeoWdgS/WdgIf" }
    - { package: configuration_output, path: "_neoout/WdgIf_Cfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: Watchdog driver

### Cue Column
- What does the driver do that the watchdog manager does not?
- What is a trigger condition?
- How can one source file serve a watchdog on every core?
- How long does the ECU live after the manager stops?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  M["WdgM<br/>Is the software healthy?"] -->|"permission for x ms"| F["WdgIf<br/>Which device?"]
  F --> D["Wdg<br/>counts the permission down"]
  D -->|"service while permission lasts"| H["Watchdog hardware"]
  H -->|"no service in time"| R["Reset"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class M svc
  class F ecu
  class D mcal
```
*The manager gives permission. The driver spends it. The hardware acts when nobody comes.*

A hardware watchdog is a timer that resets the microcontroller when it is not **serviced** in time.
If the software hangs, the service stops and the reset brings the ECU back to a known state.

Older designs let the manager service the hardware directly. AUTOSAR splits the job in two:

| Module | Task |
|---|---|
| Watchdog manager (WdgM) | Checks the program flow and decides whether the software is healthy |
| Watchdog driver (Wdg) | Services the hardware at the right moments |

The link between them is the **trigger condition**: a time in milliseconds.
After `Wdg_SetTriggerCondition(100)` the driver is allowed to service for 100 ms. The driver turns
this into a counter. Each service uses up a part of it. At zero, the driver stops, and the hardware
resets the chip (SWS_WatchdogDriver 7.7 and 8.3.3).

Why two steps? The hardware may need an exact service time, sometimes inside a **window**. A timer
interrupt can meet it. The manager runs in a task, and tasks have jitter. The permission covers it.

`Wdg_SetMode` selects one of three modes:

| Mode | Use |
|---|---|
| Fast | Short timeout, normal operation |
| Slow | Long timeout, for example during a long start-up |
| Off | No supervision. A safety ECU may forbid it. |

After `Wdg_Init` the driver starts in its default mode with an initial timeout (8.3.1). This gives the manager time
to start. From then on, only new trigger conditions keep the service alive. The driver converts each condition from
milliseconds to counts itself (8.3.3).

`WdgIf`, the watchdog interface, only passes each call to the right driver by device number.

#### 2. In the Reference Package

This part shows the structure and the files of the driver.

There is one driver instance per core, and each core initialises its own instance. All instances share the
same fixed code. Only their data and their function names differ.

```mermaid
flowchart LR
  T["WdgIf device table"] -->|"entry 0"| A["Functions of instance 0<br/>generated"]
  T -->|"entry 1"| B["Functions of instance 1<br/>generated"]
  A -->|"with data of instance 0"| C["Shared driver code<br/>in Mcal/Wdg"]
  B -->|"with data of instance 1"| C
  C --> H["Watchdog hardware<br/>of that core"]
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class T ecu
  class A,B,C,H mcal
```
*Two instances as an example. The generated functions are thin: they only add the data of their instance.*

The standard asks for this naming: with more than one instance, the API names must be made unique (8). So no caller sees
a function called just `Wdg_SetTriggerCondition`. The device table of `WdgIf` hides the long names.

| Place | Kind of data |
|---|---|
| `Mcal/Wdg` | Fixed code: init, mode change, trigger condition, service routine, access to the hardware registers |
| Generated C file per instance | The variables of the instance, for example its counter and state, and its thin functions |
| Generated post-build file per instance | The settings of the fast and the slow mode, and which mode is the default |
| Generated report per instance | The same settings as readable text |
| `_neoout/WdgIf_Cfg.c` | The device table: two function pointers per instance |

This split has two benefits:

1. **Less code.** The logic exists once, no matter how many cores the chip has.
2. **No shared counter.** Each instance has its own variables, so each core keeps its own permission.

To read the driver, start at a thin function of one instance, note which data it passes on, and then follow the
shared function in `Mcal/Wdg`.

An ECU can also have an external watchdog with its own functions. The
[watchdog interface](../../13_Watchdog-Stack/README.md) topic shows the pattern.

This note makes no statement about the supervision settings of a particular build.

#### 3. Worked Example

> [!NOTE]
> All values in this example are invented. The watchdog stack topic uses the same ones. They do not come from the
> reference package.

| Setting | Invented value |
|---|---|
| Trigger condition | 120 ms |
| Service period of the driver | 25 ms |
| Hardware timeout | 80 ms |

An invented ECU has two cores. The manager runs on core 1 and gives permission to both watchdogs. Suppose core 1
hangs. When does the watchdog of core 0 run out?

The driver divides the condition by its period and drops the remainder: $120 / 25 = 4.8$, so the counter is 4.

| Time | What happens on core 0 |
|---|---|
| 0 ms | The last permission arrives: counter = 4 |
| 15 ms | Service, counter = 3 |
| 40 ms | Service, counter = 2 |
| 65 ms | Service, counter = 1 |
| 90 ms | Service, counter = 0. The hardware timer starts again at 80 ms. |
| 115 ms | The service routine still runs, but the counter is 0. No service. |
| 170 ms | The hardware runs out: 90 + 80 |

Core 0 is healthy the whole time and still loses its watchdog. That is the purpose of the permission: when
the manager is silent, nobody can say that the software is healthy.

The first service can come at any time in the 25 ms after the permission. The last one therefore comes after 75
to 100 ms, and the hardware runs out after $75 + 80 = 155$ to $100 + 80 = 180$ ms. These times are calculated. They
leave out task jitter.

**What does the division do to other conditions?** Only whole periods count:

| Trigger condition | Counter | Latest time until the hardware runs out |
|---|---|---|
| 20 ms | 0 | The driver never services. The permission is worth nothing. |
| 65 ms | 2 | 50 + 80 = 130 ms |
| 120 ms | 4 | 100 + 80 = 180 ms |
| 125 ms | 5 | 125 + 80 = 205 ms |

Going from 120 to 125 ms adds a whole service and 25 ms of life. Going from 100 to 120 ms adds nothing. So a
condition should be a multiple of the service period, and a review should look at the counter.

#### 4. Elsewhere

A single-core ECU usually has one internal watchdog and one driver instance. The standard suggests a hardware timer or a
Gpt callback for the service (7.6). An external watchdog behind SPI or DIO can offer the same driver API (7.5), so
`WdgIf` can present both as two devices. The manager then does not notice the difference.

The reaction also differs between chips. On some, the timeout resets the chip directly. Others report it to an
error unit first, and the configuration of that unit selects the reaction.

**Related**
- [05 · SPI handler driver](05_spi_handler_driver.md)
- [Watchdog stack](../../13_Watchdog-Stack/README.md)
- [Watchdog hardware](../../../03_Microcontrollers/05_Watchdog/README.md)
- [Shutdown and after-run](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md)
- [Safety software](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/13_Safety/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
