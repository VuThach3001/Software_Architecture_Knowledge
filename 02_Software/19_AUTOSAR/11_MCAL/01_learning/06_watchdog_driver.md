---
id: ar-mcal-n-06-watchdog-driver
title: Watchdog driver
kind: concept
packages: [Mcal, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_WatchdogDriver, section: "1, 7.5, 7.6, 7.7, 8.3.1, 8.3.2, 8.3.3" }
    - { release: R19-11, document: SWS_WatchdogInterface, section: "1, 7.1, 8.3.2" }
  code:
    - { package: Mcal, path: "Mcal/Wdg" }
    - { package: configuration_output, path: "_neoout/WdgIf_Cfg.c" }
    - { package: configuration_output, path: "_neoout/WdgM_Cfg.c" }
    - { package: configuration_output, path: "_neoout/neo_Emm_Report.txt" }
    - { package: NeoConf, path: "NeoConf/NeoSftyHw/neof_NeoSftyHw_ErrHndlgSrv/neof_NeoSftyHw_ErrHndlgSrv_Emm_Cbk.c" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_OsOverallConf.xml" }
status: draft
---

# Cornell Notes

## Topic: Watchdog driver

### Cue Column
- What does the driver do that the watchdog manager does not?
- What is a trigger condition?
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

`WdgIf`, the watchdog interface, only passes each call to the right driver by device number.

#### 2. In the Reference Package

There are six driver instances, one per core. Each core initialises its own instance first
of all its drivers, except core 0, which prepares the timer module before it. All six
have the same settings.

| Setting | Value |
|---|---|
| Permission after init | 500 ms |
| Fast mode timeout | 30 ms |
| Slow mode timeout | 10,000 ms |
| Largest accepted trigger condition | 10,700 ms |
| Off mode | Not allowed |
| Window | Not used |

When the hardware runs out, it does not reset the chip itself. The alarm goes to the error module
`neo_Emm`, which interrupts all six cores. The handler stores the reason and **resets the chip at once**.
If the handler cannot run, the hardware runs out a second time. Then the error module resets
the chip without software.

The package differs from the standard in several points:

| Topic | R19-11 | Reference package |
|---|---|---|
| Who services | A timer interrupt or a Gpt callback is suggested (7.6, 7.7) | A 10 ms task on each core |
| Counter is 0 | New trigger conditions are ignored (8.3.3) | A new condition refills the counter |
| Error reports | Development errors and extended production errors | Through the development error module |
| External watchdog | Same API as an internal one (7.5) | Extra vendor functions in `WdgIf`, not one of the six devices |

The second row looks dangerous, but the numbers explain it. The driver counts in steps of
one third of the fast timeout, so 10 ms. The manager gives 19 ms in its normal mode, to all six
devices. An integer division gives 19 / 10 = 1. The counter goes from 1 to 0 in every cycle. With
the standard's rule, the driver would lock itself after the first service.

The external watchdog sits in a separate supply chip. It asks questions, and a safety component
must send the right answers over the fast serial link of the power stages. The calls pass through a
second function table in `WdgIf`, but not through the MCAL watchdog driver.

#### 3. Worked Example

`WdgM_MainFunction` runs in the 10 ms task of core 2 and gives permission to all six devices.
Suppose core 2 hangs. When does the watchdog of core 0 reset the chip?

| Time | What happens on core 0 |
|---|---|
| 0 ms | Last permission arrives: counter = 1 |
| up to 10 ms | The next service uses it: counter = 0. The hardware timer starts again at 30 ms. |
| 10 ms later | The task still runs, but the counter is 0. No service. |
| 30 ms after the last service | The hardware runs out: alarm, interrupt, reset by the handler |
| 60 ms after the last service | Only if the handler failed: second alarm, direct reset |

Core 0 is healthy the whole time and still loses its watchdog. That is wanted: the manager checks
tasks on all six cores, so its silence must stop every core.

The worst case is $10 + 30 = 40$ ms after the last permission, or $10 + 60 = 70$ ms if the handler
fails. **These times are calculated from the configuration, not measured.** They leave out task
jitter and the run time of the handler. The real reset can come earlier: the first of the six
watchdogs to run out resets the whole chip, and the external watchdog may react too.

Now the start-up. The init gives $500 / 10 = 50$ services and also sets the hardware timeout to
500 ms. The manager later changes to its normal mode with 19 ms and 30 ms. If it never does, the
services stop after 500 ms and the hardware runs out up to 500 ms later: about 1 s in total, again
calculated.

#### 4. Elsewhere

A single-core ECU usually has one internal watchdog and follows the standard more closely: a timer
interrupt services it, and the counter lasts for several services. An external
watchdog behind SPI can use the same driver API, so `WdgIf` can offer both as two devices.
The manager then does not notice the difference.

**Related**
- [05 · SPI handler driver](05_spi_handler_driver.md)
- [Watchdog stack](../../13_Watchdog-Stack/README.md)
- [Watchdog hardware](../../../03_Microcontrollers/05_Watchdog/README.md)
- [Shutdown and after-run](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md)
- [Safety software](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/13_Safety/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
