---
id: ecu-bsw-com-services-n-04-network-management-interface
title: Network management interface
kind: concept
packages: [NeoComServices, NeoComCo, NeoCanStack, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_NetworkManagementInterface, section: "7.1, 7.2, 7.7.2, 8.3.1.3, 8.3.3.8, 8.4.1.1, 8.4.1.6, 8.4.1.7, 8.4.2.2, 8.5.1" }
  code:
    - { package: configuration_output, path: "_neoout/Nm_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Nm_Cfg.c" }
    - { package: NeoComServices, path: "Nm/Nm_NetworkRequest.c" }
    - { package: NeoComServices, path: "Nm/Nm_BusSleepMode.c" }
    - { package: NeoComServices, path: "Nm/Nm_Extensions.c" }
    - { package: NeoComServices, path: "Nm/Nm_MainFunction.c" }
    - { package: configuration_output, path: "_neoout/neonmappl_std_nm_lcfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: Network management interface

### Cue Column
- What does Nm add between ComM and the bus-specific modules?
- When does Nm need a main function of its own?
- How does a sleeping network tell the ECU that somebody else woke it?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  CM["ComM"]
  NM["Nm: function table per bus type"]
  CN["CanNm"]
  FN["FrNm"]
  UC["User callbacks in NeoComCo"]
  CM -->|"request, release"| NM
  NM -->|"channel on CAN"| CN
  NM -->|"channel on FlexRay"| FN
  CN -->|"state change, bus sleep"| NM
  FN -->|"state change, bus sleep"| NM
  NM -->|"network mode, bus sleep"| CM
  NM -->|"user callbacks"| UC
  classDef srv fill:#e6d9ff,color:#302448
  classDef cdd fill:#fff3b0
  class CM,NM,CN,FN srv
  class UC cdd
```
*Nm is a switchboard. Calls go down to one bus module, and events come back up to ComM and to the user callbacks.*

Network management answers one question for all nodes on a bus: does anybody still need it? Each bus
type has its own module for that. `CanNm` and `FrNm` know the messages and the timers.

`Nm` sits on top and hides the difference. ComM says "request the network of channel 1" and does not
care which bus it is. Nm can also have a second job, the *coordinator*. It lets several buses fall asleep
together. That job is optional.

#### 2. In the Reference Package

##### A very thin module

`Nm_Cfg.h` defines the channels of the project. Each channel has a bus type, and the bus type decides which
module does the work: `CanNm` or `FrNm`. LIN has no network management of its own, because the master
controls the schedule.

`Nm_NetworkRequest.c` shows the normal pattern of the whole module:

1. Check the handle and translate it to the local channel.
2. Read the bus type of that channel.
3. Call the function from the table for that bus type.

The table in `Nm_Cfg.c` has the same set of functions for all bus types. Where a bus module does not
offer a service, a small dummy function stands in and returns `E_NOT_OK`. The caller gets a clear answer
and the table has no empty pointer.

Several functions of Nm are options. A project selects them in the configuration:

| Option | What it adds |
|---|---|
| State change notification (§7.7.2) | The user hears about every state change |
| Remote sleep indication | The user hears that all other nodes are ready to sleep |
| User data through Com | The free bytes of the message come from Com signals |
| State report | A Com signal tells other nodes why this node keeps the network awake |
| Coordinator (§7.2) | Several buses go to sleep together |

##### Does Nm need a rhythm of its own?

The answer depends on one option. `Nm_MainFunction.c` serves the coordinator.

| Question | The standard says |
|---|---|
| What is the main function for? | The coordinator uses it for its timers. Its cycle time must then be configured (§7.2) |
| Who runs the timers of one bus? | The bus module, in its own main function |
| Who starts Nm's other work? | The caller or a callback of the bus module |

Without a coordinator, all work of Nm happens inside the call of somebody else. If you look for a delay
between ComM and the bus, look at the tasks around Nm: the ones that run ComM and the bus module. In your
project, check the coordinator option first, then the cycle time, then the task list.

##### Events on the way up

A bus module reports a new state to Nm. Nm then does up to three things:

- It passes the big changes to ComM: network mode, prepare bus sleep and bus sleep.
- It calls the **user callback** for the state change.
- For a change into *repeat message* or *normal operation*, it writes a code into a Com signal. This is the
  state report. Other nodes can see why this ECU keeps the network awake.

The user callbacks are generated into `neonmappl_std_nm_lcfg.c`, and the project gives them a real job.
They feed the **network demand** of the ECU. The principle, with the callback names of the standard:

| Event | Nm callback | Useful reaction |
|---|---|---|
| Another node has started the network | `Nm_NetworkStartIndication`, `Nm_StateChangeNotification` | Set a demand: this ECU takes part |
| All other nodes are ready to sleep | `Nm_RemoteSleepIndication` | Remove that demand |
| Another node needs the network again | `Nm_RemoteSleepCancellation` | Set the demand again |

This is the interesting design choice. In the plain AUTOSAR picture ComM learns about a passive start
through its own channel states. Here the callback also turns the event into a request of a ComM *user*,
as if an application had asked. The logic that decides about communication then has one input format for
all reasons. Note 08 shows where these demands meet.

##### User data

The network-management message has free bytes. The setting "user data via Com" means that these bytes are
an ordinary Com PDU. Com packs the signals, PduR has one row per channel to the bus module, and the bus
module fetches the bytes when it sends. Nobody has to call `Nm_SetUserData` for this.

#### 3. Worked Example

The car sleeps. Another ECU starts a FlexRay bus. Follow the reaction in an invented project.

```mermaid
sequenceDiagram
  participant F as FrNm
  participant N as Nm
  participant U as User callback
  participant D as Demand logic, NeoComCo
  participant C as ComM
  F->>N: state change, bus sleep to synchronise
  N->>U: state change callback
  U->>D: demand for this bus = full
  Note over D: evaluated in the next job task
  D->>C: request full communication for the user
  F->>N: state change, synchronise to repeat message
  N->>C: ComM_Nm_NetworkMode
```
*The first event creates a demand. The second one tells ComM that the network runs.*

Read two details from the diagram.

**ComM hears about it twice, for different reasons.** `ComM_Nm_NetworkMode` reports a fact: the channel
is in network mode. The user request states a wish: keep it that way.

**The wish has its own delay.** The callback runs when `FrNm` detects the change. The demand logic runs
at a fixed place in a periodic task, once per activation. With an invented period of 10 ms, the request
reaches ComM up to about 10 ms after the callback.

Now the opposite case. The bus should sleep and stays awake. Work through the layers in this order:

1. Which state does the bus module report? `Nm_GetState` gives the same view for both buses.
2. If it is *normal operation*, this ECU itself still requests the network. Look at the demand word.
3. If it is *ready sleep*, this ECU has released it. Another node keeps the bus awake.
4. The state report signal of the other node, if it sends one, tells how it got there.

#### 4. Elsewhere

A gateway ECU between several buses often switches the coordinator on. Then `Nm_MainFunction` gets a real
cycle and holds one bus awake until all buses of the group are ready. Ethernet adds `UdpNm` as one more
column in the same table. In small ECUs with a single bus, Nm is almost pure forwarding.

**Related**
- [Network management, general note](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/07_network_management.md)
- [Mode Management](../../01_Mode-Management/README.md)
- [CAN Stack](../../03_CAN-Stack/README.md)
- [03 · PDU router](03_pdu_router.md)
- [08 · Communication coordinator](08_communication_coordinator.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
