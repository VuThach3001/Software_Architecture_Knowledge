---
id: ecu-mechanisms-in-practice-n-01-why-a-change-has-no-effect
title: Why a change has no effect
kind: recipe
packages: [NeoConf, NeoComVeh, NeoDSMBas, configuration_output, generated_intermediates, logs]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "2.7.7.1, 2.7.9.1, 2.7.9.3" }
    - { release: R19-11, document: TPS_ECUConfiguration, section: "2.4.2.1" }
    - { release: R19-11, document: SWS_COM, section: "7.3.5.4" }
  code:
    - { package: logs, path: "_neolog/neobuild/fileinfo.csv" }
    - { package: logs, path: "_neolog/bsw" }
    - { package: NeoConf, path: "NeoConf" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_NetMtrx" }
    - { package: configuration_output, path: "_neoout" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/data/_merged_dat.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/neomsgcp/neomsgcp_copy.c" }
  ref:
    - { title: "Linux kernel documentation, Kconfig Language", url: "https://docs.kernel.org/kbuild/kconfig-language.html" }
status: reviewed
---

# Cornell Notes

## Topic: Why a change has no effect

### Cue Column
- Which six questions find the place where a change is lost?
- Which question should I ask first to save time?
- How do I prove that the build reads my file?
- Why is "the code is in the image" not the same as "the code runs"?
- Why should I search for the old value too?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  Q1{"1 Is the file known<br/>to the build?"} -->|yes| Q2{"2 Is it the<br/>right file?"}
  Q2 -->|yes| Q3{"3 Did the entry survive<br/>the generator?"}
  Q3 -->|yes| Q4{"4 Is it<br/>switched on?"}
  Q4 -->|yes| Q5{"5 Is nothing<br/>blocking it?"}
  Q5 -->|yes| Q6{"6 Do I read the<br/>right copy?"}
  classDef build fill:#ffe4b3,color:#4d3410
  classDef run fill:#cfe8ff,color:#17324d
  class Q1,Q2,Q3 build
  class Q4,Q5,Q6 run
```
*A change passes six gates. Three are in the build (orange), three are in the running ECU (blue). The first "no" is the place to repair.*

You change a value, build, flash and measure. Nothing is different. There is often no error message, because each tool did its
own job correctly. The change was lost between two tools.

A change travels along a chain: input file, generator, code, image, running function, measured value. Do not guess. Find the
**first station where the change is missing**. The cause is directly before this station.

Question 3 is in the middle of the chain. **Start there.** If the generated file contains your change, the questions 1 and 2 are
answered too. If not, go back to them. This halves the search.

Before the first question, check one more thing: is the new software really on the ECU? Compare the build identification that
the ECU reports with the one of your build.

#### 2. In the Reference Package

##### Where to look

| # | Question | Place |
|---|---|---|
| 1 | Known to the build? | The file list `fileinfo.csv` in `_neolog/neobuild`; for files that only the configuration step reads, its logs in `_neolog/bsw` |
| 2 | The right file? | `NeoConf` for project values, the component folder for the values of the component |
| 3 | Survived? | Generated code and reports in `_neoout` and `_neogen` |
| 4 | Switched on? | The start values in `_merged_dat.c`, then the same labels in the running ECU |
| 5 | Blocked? | The permissions of `NeoDSMBas` and the quality of the inputs |
| 6 | The right copy? | `neomsgcp_copy.c`, which copies messages for the tasks |

##### Question 1: is the file known to the build?

A build does not simply take every file in a folder. It works with a list. Each file has a **class** in this list, for example
"C source" or "configuration values". The class decides which tool gets the file. A project can ignore a file that is not in the
list without any message.

*Proof:* search the file name in the list. A second proof is a **deliberate mistake**: write a syntax error into the file and
build. If the build is still successful, nobody has read the file. Remove the mistake afterwards.

##### Question 2: is it the right file?

The same setting can exist in several places: a proposal of the component, a value of the project, and an old copy with a
similar name. A rule decides who wins. A generated file is always the wrong place, because the next build writes it again.

*Proof:* search the name of the **entry** in all input files, not only in the file that you know.

##### Question 3: did the entry survive the generator?

A generator can drop an entry that it has read:

- A condition is false in your variant.
- Another entry has a higher priority.
- A name in the entry is unknown. A project can treat this as a warning only.

*Proof:* use a **marker**, on the test bench only. Choose a value that fits the data type and exists nowhere else, for example
29873, and search it in the generated files. Search the **old** value too. If it still stands at your variable, a second place exists.

##### Question 4: is it switched on?

"Built" means that the code is in the image. "Active" means that it runs. Between both can stand:

- a switch label with the value 0,
- a label that the software reads only at start, so the change needs a restart,
- a calibration data set that replaces your start value after the build,
- a branch that belongs to another situation than your test.

*Proof:* measure the switch label in the ECU, not in the file. Then read the condition around your line.

##### Question 5: is something blocking it?

The function runs, but it has no permission, or it does not trust the quality of its input. Or a later function overwrites the
result. See [note 03](03_signal_quality_and_substitute_values.md) and [note 05](05_find_what_blocks_a_function.md).

*Proof:* measure the permission and the quality together with the value.

##### Question 6: do I read the right copy?

A value can exist several times: a raw value, a converted value, and one copy per task. With deferred processing, Com itself returns
the previous value until its main function has unpacked the new data (SWS_COM 7.3.5.4).

*Proof:* measure at the writer first, then at the reader. [Note 14](14_share_data_between_tasks_and_cores.md) explains the copies.

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| Generated files are identical to those of the old build | File list, then other files with the same entry | The file is not read, or another file wins |
| The new value is in the file, but not in the generated code | Report and warnings of the generator | Condition, priority or unknown name |
| New **and** old value are in the generated code | The branch around each of them | Two sources for two situations |
| The code is right, the measured parameter is old | The data set in the ECU | Calibration data replaced the start value |
| It works only after a restart | The place where the label is read | Read once at start |
| It works at the writer, not at the reader | The copy of the reader's task | Old copy, or another writer |

#### 3. Worked Example

All names and numbers are invented. The fan ECU *FanDemo* receives `Demo_FanSpdReq` in the PDU `Demo_Climate_01`. The application
value `FanDemo_rReq` has 0.1 % per bit. Its substitute value is 30 %, so 30 / 0.1 = **300**. The new value shall be 40 %, so
40 / 0.1 = **400**.

An engineer changes 300 to 400, builds and flashes. The build identification in the ECU is the new one. The test: stop the PDU and
read `FanDemo_rReq` after 600 ms. The time-out is 500 ms, so the substitute value must be there. The result is still **300**.

| Step | Question | What the engineer does | Answer |
|---|---|---|---|
| 1 | Known? | Searches the file name in the file list and in the logs of the configuration step | Yes, the configuration step reads it |
| 2 | Right file? | Searches `FanDemo_rReq` in all inputs | Yes, only this file describes it |
| 3 | Survived? | Searches 400 in the generated conversion function | Yes, 400 is there once |
| 4 | Switched on? | Reads the branch around the 400 | **No, not in this test** |

In step 4 the engineer sees two branches:

| Situation | Written value | Comes from |
|---|---|---|
| A frame arrives, but the raw value is 254 or 255 | 400 | *Evaluation* of the signal |
| The time-out is over | 300 | *Start value* of the application variable |

The change was in the evaluation. The test stopped the PDU, so only the second branch ran. The change works, but in another
situation.

**The counter-check** needs no new build. Send the frame `00 00 FF 00 00 00 00 00`. Byte 2 is 255, "not available". Now
`FanDemo_rReq` is 400. This proves the explanation.

**The repair.** Set the start value to 400 too, and repeat both tests. Consider the side effect: the variable now also has 400
before the first frame arrives.

**The shortcut.** A search for the *old* value 300 in step 3 shows the second branch at once.

#### 4. Elsewhere

**AUTOSAR.** The questions stay the same, the names change:

- The configuration of one module may be split over several files, and a tool merges them (TPS_ECUConfiguration 2.4.2.1). So
  question 2 exists there too.
- The standard assumes that generators check the configuration that they need (TR_Methodology 2.7.7.1). They cannot know that you
  wanted another value.
- A pre-compile parameter needs a new compilation (2.7.9.1). A post-build parameter lives in separate configuration data
  (2.7.9.3). If you load only one of both, half of your change is missing.

**Linux and Zephyr.** Kconfig has the same trap. If the `depends on` condition of an option is false, the option does not take
the value from your configuration line. Look into the final `.config`, not into your input fragment.

**Related**
- [02 · From raw value to physical value](02_raw_value_to_physical_value.md)
- [Workspace and Build Pipeline](../../02_Workspace-and-Build-Pipeline/README.md) · [Configuration Process](../../03_Configuration-Process/README.md)
- [Integration Recipes](../../15_Integration-Recipes/README.md)
- General: [ECU Configuration](../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
