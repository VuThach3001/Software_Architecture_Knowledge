---
id: c-n-29-date-and-time
title: Date and time
kind: concept
packages: [NeoOs, NeoConf, NeoBswLib]
sources:
  ref:
    - { title: "ISO C11 (draft N1570)", section: "7.27", url: "https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf" }
    - { title: "POSIX.1-2017", section: "clock_gettime, gmtime_r, time", url: "https://pubs.opengroup.org/onlinepubs/9699919799/functions/clock_gettime.html" }
    - { title: "MISRA C:2012", section: "Rule 21.10" }
  code:
    - { package: NeoOs, path: "NeoOs/neo_OsShell/neo_OsShell_Driver_Arm.c", symbols: [Os_Cbk_Now_SystemTimer] }
    - { package: NeoConf, path: "NeoConf/NeoOs/Os/Os_EcucValues.arxml", symbols: [OsScheduleTable] }
    - { package: NeoBswLib, path: "NeoBswLib/neo_TrapLog", symbols: [neo_TrapLog_Handler] }
status: reviewed
---

# Cornell Notes

## Topic: Date and time

### Cue Column
- Which question does each clock answer: calendar time, elapsed time, CPU time?
- How do `time_t`, `struct tm` and text convert into each other?
- Which two members of `struct tm` surprise everybody?
- Why is the result of `localtime` dangerous to keep?
- Why should you not measure a timeout with `time()`?
- How do you compare tick counters so that an overflow does no harm?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    C["system clock"] -->|"time()"| T["time_t<br/>one number"]
    T -->|"gmtime()"| U["struct tm<br/>UTC"]
    T -->|"localtime()"| L["struct tm<br/>local time"]
    L -->|"mktime()"| T
    U -->|"strftime()"| X["text"]
    L -->|"strftime()"| X
```
*`time_t` is for storing and calculating, `struct tm` for people. The only standard way back, `mktime`, expects local time.*

**Three different clocks**

| Question | Function | Property |
|---|---|---|
| What time is it? | `time`, C11 `timespec_get` | Calendar time; can jump when the clock is set |
| How long did it take? | POSIX `clock_gettime(CLOCK_MONOTONIC, …)` | Never goes back; no relation to a date |
| How much CPU time did I use? | `clock()`, divide by `CLOCKS_PER_SEC` | Stands still while the program waits |

Measuring a timeout with `time()` is a classic error: a correction of the system clock makes the timeout far too long or too
short. `clock()` is no replacement, since a waiting program uses no CPU time. (The Microsoft C library returns elapsed time from `clock`,
against the standard.)

**`time_t`** is an arithmetic type whose meaning ISO C leaves open; `difftime(end, start)` gives seconds in every case. POSIX defines it as seconds since
1970-01-01 00:00 UTC, without leap seconds. As a signed 32-bit number it ends in January 2038; new systems use 64 bits. The danger lies in old
file formats and protocols with a 32-bit field.

**`struct tm`** has plain `int` members with two traps: `tm_mon` runs from 0 to 11, and `tm_year` counts from 1900. `tm_wday` starts
with Sunday = 0, and `tm_sec` may be 60 for a leap second. For `mktime`, set `tm_isdst` to −1, so that the library itself finds out whether summer time applies.

**`mktime` also calculates.** It accepts values outside the normal range and puts them in order: 61 January becomes 1 March in a leap year. It
ignores the `tm_wday` and `tm_yday` you pass and fills them in. That makes it the simplest way to add days or to find a weekday.

![time_t 1700000000 is split into the fields of struct tm and printed as text. Year and month have an offset.](assets/29_date_and_time-time-to-fields.svg)
*One moment in three forms: number, fields, text. `mktime` goes the other way and repairs the fields.*

**Text.** `strftime` writes into *your* buffer and checks its size; it returns 0 if the text does not fit. Use `%Y-%m-%d %H:%M:%S` (ISO 8601 order: it sorts
correctly as text). Avoid `ctime` and `asctime`: fixed English format, a newline at the end, and undefined behaviour for years after 9999.

**Common mistakes**
- **Keeping the pointer.** `gmtime`, `localtime`, `ctime` and `asctime` return pointers to a static object that the next call overwrites. Copy the
  structure, or use `gmtime_r` and `localtime_r` (POSIX, C23).
- **Storing local time.** In autumn one hour exists twice. Store UTC and convert only for display.
- **A day has 86,400 seconds.** Not on the two days when the clock changes. Calculate with `tm_mday` and noon.

**Embedded: ticks instead of dates.** A small controller has a free-running counter, not a calendar. A 32-bit counter overflows after

| Tick | Overflow after |
|---|---|
| 1 ms | 49.7 days |
| 1 µs | 71.6 minutes |
| 1 ns | 4.3 seconds |

An overflow does no harm if you subtract *unsigned* values and compare the difference:

```c
if ((uint32_t)(now - start) >= timeout) { /* right */ }
if (now >= start + timeout)             { /* wrong after an overflow */ }
```

The difference is correct as long as the real time span is shorter than one full turn of the counter. A real calendar needs a real-time clock (RTC) that
runs on a battery, or time from a network.

#### 2. In the Reference Package
- The time base is a hardware counter, not a calendar: `SystemTimer` has ticks of 1 ns, and the OS reads it through `Os_Cbk_Now_SystemTimer`
  ([Target port layer](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/06_target_port_layer.md)).
- Schedule tables count these ticks: in an invented project, a table of 10,000,000 ticks lasts 10 ms
  ([OS configuration values](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/02_os_configuration_values.md)).
- An RTC is started with the I/O diagnosis block
  ([State manager init lists](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/07_state_manager_init_lists.md)), and
  the trap log stores the system time of an exception
  ([Trap logging](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/12_trap_logging.md)).

These notes show no use of `time.h`. The RTC's data format is not described there (to verify).

#### 3. Worked Example
**When does a 32-bit `time_t` end?** The largest value is $2^{31} - 1$ = 2,147,483,647 s.

1. Full days: 2,147,483,647 / 86,400 = 24,855, remainder 11,647 s.
2. The remainder: 11,647 s = 3 h (10,800 s) + 14 min (840 s) + 7 s.
3. Day 24,855 after 1970-01-01 is 2038-01-19. So the last second is **2038-01-19 03:14:07 UTC**.

[dates.c](../02_example/29_date_and_time/dates.c) confirms it with `gmtime` and `strftime`. It also adds 30 days to 31 January 2024:

```c
struct tm day = { 0 };
day.tm_year = 2024 - 1900;
day.tm_mon = 0;               /* January                       */
day.tm_mday = 31 + 30;        /* 61 January                    */
day.tm_hour = 12;             /* noon: safe at a clock change  */
day.tm_isdst = -1;
if (mktime(&day) == (time_t)-1) { return 1; }
```

The result is `2024-03-01, Friday`, day 61 of the year: February 2024 has 29 days.

**Overflow of a tick counter.** `start` = 0xFFFFFFF0, `now` = 0x00000010. The unsigned difference is 0x20 = 32 ticks, although `now` is
the smaller number.

#### 4. Elsewhere

| Environment | Calendar time | Elapsed time |
|---|---|---|
| Linux, POSIX | `clock_gettime(CLOCK_REALTIME)` | `CLOCK_MONOTONIC` |
| Windows | `GetSystemTimePreciseAsFileTime` | `QueryPerformanceCounter` |
| C++ | `std::chrono::system_clock` | `std::chrono::steady_clock` |
| FreeRTOS | Not included | `xTaskGetTickCount` |

MISRA C:2012 Rule 21.10 bans the date and time functions of the standard library: too much in them is unspecified or left to the implementation.

**Related**
- [01 Fixed-width and platform types](01_fixed_width_and_platform_types.md) · [18 Character and string I/O](18_character_and_string_io.md) · [24 Profiling and static analysis](24_profiling_and_static_analysis.md) · [36 Thread synchronisation](36_thread_synchronization.md)

### Summary Section
(I write this part myself, from memory, after practising.)
