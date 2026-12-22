---
id: ecu-bsw-com-services-n-08-communication-coordinator
title: Communication coordinator
kind: concept
packages: [NeoComCo, NeoComServices, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_NetworkManagementInterface, section: "7.1, 7.7.2" }
  code:
    - { package: NeoComCo, path: "NeoComCo_Lyr/neocomco_lyr_commusrif.c" }
    - { package: configuration_output, path: "_neoout/neocomco_lyr_commusrif_cfg.c" }
    - { package: NeoComCo, path: "NeoNmAppl_Adpr/neonmappl_adpr.c" }
    - { package: NeoComCo, path: "NeoNmAppl_UsrData/neonmappl_usrdata.c" }
    - { package: configuration_output, path: "_neoout/neonmappl_std_comm_lcfg.c" }
    - { package: configuration_output, path: "_neoout/neonmappl_usrdata_activebits_cfg.c" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_FrSyncnJob3.c" }
status: draft
---

# Cornell Notes

## Topic: Communication coordinator

### Cue Column
- Who decides that this ECU still needs the bus?
- How does one bit from a function become a ComM request?
- How do other ECUs learn why the network stays awake?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  F["Functions that need the bus"]
  N["Nm callbacks"]
  O["Older request interface"]
  W["Demand word, 32 bits"]
  B["Demand per bus"]
  P["Demand per partial network"]
  S["Low voltage limits"]
  C["ComM users"]
  F --> W
  N --> W
  O --> E["Wake-up state machine"]
  E --> W
  W --> B
  W --> P
  S --> B
  B --> C
  P --> C
  classDef app fill:#cfe8ff
  classDef cdd fill:#fff3b0
  classDef srv fill:#e6d9ff,color:#302448
  class F app
  class N,O,W,B,P,S,E cdd
  class C srv
```
*Many reasons go into one word of bits. From there the package builds the requests to ComM.*

An engine ECU needs the bus for many reasons. The ignition is on. A pump still runs. A tester is
connected. Another node has woken the network. ComM can collect such requests, one *user* per reason. It
does not know what a reason means for the car.

`NeoComCo` fills that gap. It gathers the reasons, applies the rules of the project and then talks to
ComM. It also does the reverse: it tells the rest of the car why this ECU is awake.

#### 2. In the Reference Package

##### Four small modules

| Module | Job | Runs in |
|---|---|---|
| `NeoComCo_Lyr` | Demand word, rules, requests to ComM | `NeoTask_FrSyncnJob3` |
| `NeoNmAppl_Std` | Wake-up state machine, Nm callbacks, measured states | `NeoTask_FrSyncnJob3` |
| `NeoNmAppl_Adpr` | Old state values and an old request interface | `NeoTask_C2_Q1_10ms` |
| `NeoNmAppl_UsrData` | Content of the network-management message | `NeoTask_C2_Q1_10ms` |

The package has 51 files and only 3 C files. `NeoNmAppl_Std` has none at all: its code is produced from
templates into `_neoout`.

##### From a bit to a request

A function calls the request function of the layer with its user number and *full* or *no* communication.
The function sets or clears **one bit in a 32-bit word**, with an atomic access. It returns `E_OK` in
every case and does not call ComM.

The real work happens later, in the FlexRay job task. The process runs six steps:

1. Calculate the demand per bus and per partial network from the 32 bits.
2. Add further demands.
3. Calculate suppressions.
4. Send the requests to ComM.
5. Calculate vetos.
6. Send the vetos.

In this program the generated functions for steps 2, 5 and 6 are empty. Their places in the sequence are
kept for other projects.

**Step 1 uses calibration data.** For each of the 32 bits there is a calibration value that says which
buses it wakes, and an array of 7 bytes that says which partial networks it needs. Seven bytes hold
7 × 8 = 56 bits, and there are 56 partial networks. So the relation "this function needs that network" is
not fixed in the code. It can be changed in calibration. Each partial-network demand also has a minimum
time. It starts when the demand appears, and the demand stays on at least that long.

**Step 3 has one rule here.** At low battery voltage the request for the LIN bus is removed. The rule has
two thresholds, so the request does not toggle near the limit.

**Step 4 always sends everything.** Each cycle calls `ComM_RequestComMode` for 4 bus users, one of them
reserved, and for 56 partial-network users, with *full* or *no*. ComM gets the complete picture each time and no request can
get lost.

| Question | The standard says | This package does |
|---|---|---|
| Who calls ComM? | Each user for itself, often through the RTE | One module for most reasons, in one place |
| When does a request take effect? | With the next ComM main function | One job cycle for the demand word, then ComM |
| Relation of function and partial network | ComM configuration | Calibration array, then ComM users |

##### Older software keeps its interface

Older application code does not know ComM. It calls "I need communication" again and again, as long as the
need exists. There is no call for "I am done".

`NeoNmAppl_Adpr` translates this. Each call only **increments a counter**. The state machine checks
whether the counter has moved since its last run. If yes, the demand is on. If it stops moving, a delay
time runs and then the demand goes off. The caller needs no bookkeeping, and a function that stops
running cannot keep the bus awake for ever.

This demand has no bit of its own. The state machine puts it into **the same bit as the ignition**, bit 0.
So bit 0 can be set while the ignition is off.

The same module turns the AUTOSAR Nm states into the old state numbers. Repeat message and synchronise
both become *start*, because the old interface had no better match.

##### The message that explains itself

`NeoNmAppl_UsrData` fills the free bytes of the network-management PDU with ordinary Com signals:

- The wake-up reason and the ignition state
- "Diagnosis is active"
- "Minimum awake time is running"
- One bit each for seven functions that currently need the bus

The last group is generated. For each of the seven functions the code reads the demand bit and sends it
twice, on FlexRay and on CAN. That gives 7 × 2 = 14 send calls. The hand-written part has 11 more, so the
package makes 25 calls of `Com_SendSignal` in total.

This is useful in the garage. A car that does not sleep drains its battery. A bus trace shows which ECU
sends network management, and these bits show **which function** in that ECU is the cause.

#### 3. Worked Example

The driver switches the ignition off. A cooling function wants to run for another 60 seconds and needs
one CAN node for it. The time is invented.

| Step | Where | What happens |
|---|---|---|
| 1 | Function | Requests *full* with its user number, its bit is set |
| 2 | Ignition logic | Clears its own bit |
| 3 | Job task, step 1 | One bit left. Its calibration selects the CAN bus and one partial network |
| 4 | Job task, step 4 | ComM: CAN *full*, that partial network *full*, others *no* |
| 5 | 10 ms task | The bit of the cooling function goes into the network-management message |
| 6 | After 60 s | The function requests *no*, its bit is cleared |
| 7 | Next job cycle | The minimum time is long over. ComM gets *no* for all users of this chain |
| 8 | ComM, Nm | The network is released. The bus sleeps when no other node needs it |

**How fast is step 7?** The job runs every 5 ms. The bit is cleared at some moment between two runs. ComM
therefore hears about it within about **5 ms**. Compared with the timers of network management this is
nothing.

**The bus does not sleep. What now?** Read the demand word in the debugger.

- The word is 0: this ECU has no reason left. Look at the other nodes.
- One bit is set: find its user number in the generated header. That names the function. For bit 0, check
  the ignition first and the older interface second.
- The bit flickers: some code sets and clears it with different opinions. Look for two callers.

> [!TIP]
> Write down the word as a hexadecimal number. `0x0000_0208` has bits 3 and 9 set, so exactly two functions still ask.

#### 4. Elsewhere

Smaller projects let every software component request its mode through the RTE, and ComM combines the
requests. That needs no extra module. A central demand word pays off when many old functions, calibration
rules and low-voltage rules come together. In a service-oriented car the same question moves to a
central computer, which asks: which services need which part of the network?

**Related**
- [Network management, general note](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/07_network_management.md)
- [Mode Management](../../01_Mode-Management/README.md)
- [Generated task bodies](../../../09_OS-and-Scheduling/01_learning/10_generated_task_bodies.md)
- [04 · Network management interface](04_network_management_interface.md)
- [07 · Vehicle communication layers](07_vehicle_communication_layers.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
