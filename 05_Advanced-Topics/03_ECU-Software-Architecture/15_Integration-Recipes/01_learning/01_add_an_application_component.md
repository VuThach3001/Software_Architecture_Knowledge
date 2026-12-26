---
id: ecu-integration-recipes-n-01-add-an-application-component
title: Add an application component
kind: recipe
packages: [NeoElDev, NeoConf, configuration_output, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.2.2.3, 4.2.2.6" }
  code:
    - { package: NeoElDev, path: "NeoElDev/NeoBattU_DD" }
    - { package: NeoConf, path: "NeoConf/NeoOsShell/neo_osarschedextn_schedcfg.neosched" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_Report.html" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_NeoSched_Reduced.txt" }
    - { package: logs, path: "_neolog/neobuild/fileinfo.csv" }
    - { package: logs, path: "_neolog/neobuild/module/data/neomsgcp_crossref.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Add an application component

### Cue Column
- Which files does a small legacy component consist of?
- Which two entries does a process need before it runs?
- Which files does the build generate for the component?
- How do I prove that a task really calls the function?
- How do I see who sends and who receives a message?

### Notes Section

#### 1. Essence

![Four cards: write eight files, generate the headers, schedule the process, call it in the task](assets/01_add_an_application_component-file-to-task.svg)
*From the first file to the running function. The fourth card is the goal, not the first.*

An **application component** in this note is a legacy function component. It has C functions without
parameters, called *processes*, and it exchanges data through global *messages*. The AUTOSAR form with
ports is the subject of [note 02](02_add_a_native_component.md).

AUTOSAR has the same basic problem. A runnable entity does nothing until one of its events is mapped to an
OS task (SWS_RTE 4.2.2.6). So writing the function is only half of the work. The other half is to
tell the build that it exists and when it runs. The general idea is in
[Runnables and events](../../../../02_Software/19_AUTOSAR/03_Software-Components-and-VFB/01_learning/09_runnables_and_events.md).

#### 2. In the Reference Package

The recipe follows `NeoElDev/NeoBattU_DD`, the device driver for the battery voltage. It is a good pattern,
because it has only eight files and three processes: one for the init task and two for cyclic tasks. Six of the files are
in the table below. The other two describe its fault checks ([note 06](06_add_a_fault_check.md)).

##### What you need first

- The raster of each process, and the core and task that own it.
- For each input: the name of the message and the process that sends it.
- The package that shall own the component.

##### The steps

`FanDemo` and all names that start with it are invented.

| # | File | Change | Check |
|---|---|---|---|
| 1 | `fandemo.c`, `fandemo_pub.h`, `fandemo_priv.h` | Write one `void f(void)` function per process and declare it in `_pub.h` | The compiler log of the file has no message |
| 2 | `fandemo_neoparvar.xml` | Describe messages, parameters and processes, and list them as elements of the component. Say for each process which messages it reads and writes | The file is in `neoparvar_files.lst`, and `fandemo_dat.h` exists |
| 3 | `fandemo_inf.h` | Include what you import, and the two generated headers for data and messages | The compiler finds every name |
| 4 | `fandemo_confdata.xml` | Add one `NEO_PROCESS_REQUIRE` item per process | The schedule report lists the process of your component |
| 5 | `__Fan/fan.h` | Include `fandemo_pub.h`, so that others need only one header | A user of the component compiles |
| 6 | `neo_osarschedextn_schedcfg.neosched` | Add a `Process` line at the right place in each task block | The line is also in the reduced schedule |
| 7 | Component list | Register the component and its files | The C file has a row in `fileinfo.csv` |
| 8 | – | Build | The generated task body calls the process |

Three steps need an explanation.

**Step 3.** The message header belongs to a group of components, not to one component. In the example its name
starts with `neobattu`, while the data header starts with `neobattu_dd`.

**Steps 4 and 6 belong together.** The component file says "this process needs a task". The schedule says
"this task calls the process". A process needs both. The project may maintain the schedule file with a
tool, so ask before you edit it by hand. The background is in
[Processes and rasters](../../09_OS-and-Scheduling/01_learning/07_processes_and_rasters.md).

**Step 7.** The build takes its file groups from the catalogue of the version control workspace. The component list in the
root folder is an export of it, so do not edit that file. Which action in the version control client registers a new file is
not visible in the package (to verify). The inventory `fileinfo.csv` has a row for five of the eight files: the C file, three
headers and the data description. The first build phase reads the three others.

##### What is generated

```mermaid
flowchart LR
  PV["Data description"] --> DS["Data stage"]
  DS --> H["fandemo_dat.h<br/>fan_msg.h"]
  CD["Process requirement"] --> SE["Scheduling extension"]
  SC["Schedule file"] --> SE
  SE --> RT["RTE generator"]
  RT --> TB["Task body<br/>calls the process"]
  C["fandemo.c"] --> O["Object file"]
  H --> O
  O --> L["Linked image"]
  TB --> L
  classDef app fill:#cfe8ff,color:#17324d
  classDef rte fill:#ffe4b3,color:#4d3410
  classDef os fill:#e0e0e0,color:#222222
  class PV,CD,C,H app
  class RT,TB rte
  class SC,SE os
```
*Three inputs meet in the image: the code, the data headers and the call in the task.*

The scheduling extension turns the component into an AUTOSAR component type and each process into a
runnable. So the RTE generator writes an `Rte_<component>.h` for it too. The C code of the example does not need it.

##### Verify from the end

Go backwards from the result:

1. **Task body.** Search the process in `_neogen/neobuild/filegroup/src_files/rtegen`. The three processes of the
   example appear in three task files. This is the proof that somebody calls the code.
2. **Schedule report.** `_neoout/neo_OsArSchedExtn_Report.html` lists the tasks of each process.
   [Reading the schedule report](../../09_OS-and-Scheduling/01_learning/15_reading_the_schedule_report.md) explains
   the tables.
3. **Message list.** `neomsgcp_crossref.txt` in the log folder of the data stage shows for each message every
   process that sends or receives it, with priority and core. A second part lists the processes of each task
   with the mark S, R or SR. Use this part to see the order.

##### What to check

| Check | Why | Where |
|---|---|---|
| Component and schedule both name the process, with the same spelling | A process needs both entries | Schedule report, then the task body |
| The sender runs before the receiver in the task | Otherwise the receiver works with the value of the last cycle | Task body, or the information "received before sent" in `ice_user.log` |
| The process stands in the task with the right raster | Filters and timers depend on it | Name of the task file |

An old value is not always a mistake. Some orders are intended, so decide it for each message.

#### 3. Worked Example

`FanDemo` controls a cooling fan. All values are invented.

| Item | Value |
|---|---|
| Init process | `FanDemo_Proc_Ini`, once in the init task |
| Cyclic process | `FanDemo_Proc`, every 100 ms |
| Input message | `FanDemo_tCool`, coolant temperature, sent by a sensor process in the same task |
| Output message | `FanDemo_rDuty`, fan duty in % |

```c
void FanDemo_Proc(void)          /* invented example */
{
    sint16 tCool = FanDemo_tCool;            /* 0.1 degC per bit */
    FanDemo_rDuty = (tCool > 900) ? 100u : 30u;
}
```

The developer adds the process above the sensor process in the task block. The message list shows FanDemo as
receiver at an earlier place than the sender. What is the effect?

1. The sensor process writes in cycle *n*.
2. FanDemo reads in cycle *n + 1*, before the next write. So the value is about 100 ms old.
3. The coolant warms up by 0.5 °C per second. The error is 0.5 × 0.1 = **0.05 °C**.

For a fan this is harmless. For a fast pressure signal, the same order could matter. The developer moves the
line below the sensor process and builds again. The information "received before sent" for `FanDemo_tCool` is
gone.

#### 4. Elsewhere

| Question | Legacy component here | AUTOSAR component | Zephyr module |
|---|---|---|---|
| Who knows the file? | Component list and inventory | Same build system, plus the SWC description | `CMakeLists.txt` |
| Who calls the code? | Line in the schedule file | Event mapped to a task | Thread or work item in the code |
| Who declares the data? | XML data description | Ports and data types | C header |

The Zephyr way needs fewer files. In return, nobody can see all calls of all tasks in one place.

**Related**
- [Anatomy of an application component](../../01_Architecture-Overview/01_learning/07_anatomy_of_an_application_component.md) · [Header suffix roles](../../01_Architecture-Overview/01_learning/08_header_suffix_roles.md)
- [Message headers](../../05_Code-Generation/01_learning/07_message_headers.md) · [Application architecture](../../12_Application-Software/01_Application-Architecture/README.md)
- Next: [Add a native component](02_add_a_native_component.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
