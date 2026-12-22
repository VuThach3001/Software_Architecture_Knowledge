---
id: ecu-bsw-com-services-n-04-network-management-interface
title: Network management interface
kind: concept
packages: [NeoComServices, NeoComCo, NeoCanStack, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_NetworkManagementInterface, section: "7.1, 7.2, 7.7.2" }
  code:
    - { package: configuration_output, path: "_neoout/Nm_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Nm_Cfg.c" }
    - { package: NeoComServices, path: "Nm/Nm_NetworkRequest.c" }
    - { package: NeoComServices, path: "Nm/Nm_BusSleepMode.c" }
    - { package: NeoComServices, path: "Nm/Nm_Extensions.c" }
    - { package: NeoComServices, path: "Nm/Nm_MainFunction.c" }
    - { package: configuration_output, path: "_neoout/neonmappl_std_nm_lcfg.c" }
status: draft
---

# Cornell Notes

## Topic: Network management interface

### Cue Column
- What does Nm add between ComM and the bus-specific modules?
- Why does no task call the main function of Nm?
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
  NM -->|"four callbacks"| UC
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

##### Two channels, and a very thin module

`Nm_Cfg.h` defines two channels: one FlexRay channel handled by `FrNm`, one CAN channel handled by
`CanNm`. LIN has no network management. The table that translates network handles has three entries, and
the LIN entry is marked as not valid.

| Feature | Setting |
|---|---|
| Request and release, communication control | On |
| State change, remote sleep and receive indications to the user | On |
| User data, sent through Com | On |
| State report through a Com signal | On |
| Coordinator, bus synchronisation | Off |
| Car wake-up indication | Off |
| Synchronised shutdown of partial networks | Off |

`Nm_NetworkRequest.c` shows the normal pattern of the whole module:

1. Check the handle and translate it to the local channel.
2. Read the bus type of that channel.
3. Call the function from the table for that bus type.

The table in `Nm_Cfg.c` has the same set of functions for both bus types. Where a bus module does not
offer a service, a small dummy function stands in and returns `E_NOT_OK`. The caller gets a clear answer
and the table has no empty pointer.

##### A main function that does not exist

The folder contains `Nm_MainFunction.c`. Its whole body is compiled only with the coordinator. The
coordinator is off, the configured cycle time is 0, and no generated task calls the function.

| Question | The standard says | This package does |
|---|---|---|
| What is the main function for? | It is needed for the coordinator (§7.2) | Coordinator off, function compiled out |
| Who runs the timers? | The bus modules | `CanNm` and `FrNm` main functions, called by tasks |
| Who starts Nm's work? | The caller or a bus callback | Same |

So Nm has no rhythm of its own. If you look for a delay between ComM and the bus, look at the tasks
around it: the 10 ms task on core 2 runs `CanNm`, and `NeoTask_FrSyncnJob3` runs `FrNm`.

##### Events on the way up

A bus module reports a new state to Nm. Nm then does up to three things:

- It passes the big changes to ComM: network mode, prepare bus sleep and bus sleep.
- It calls the **user callback** for the state change.
- For a change into *repeat message* or *normal operation*, it writes a code into a Com signal. This is the
  state report. Other nodes can see why this ECU keeps the network awake.

There are four user callbacks here: receive indication, state change, remote sleep indication and remote
sleep cancellation. They are generated into `neonmappl_std_nm_lcfg.c`, and the project gives them a real
job. They feed the **network demand** of the ECU.

| Event | Reaction in the callback |
|---|---|
| FlexRay goes from bus sleep to synchronise | Set the demand "main bus is awake" |
| FlexRay reaches bus sleep | Remove that demand |
| CAN leaves sleep or prepare sleep and repeats messages | Set the CAN demand |
| CAN: all other nodes are ready to sleep | Remove the CAN demand |
| CAN: another node needs the bus again | Set the CAN demand again |
| A network-management PDU arrives | Count it |

This is the interesting design choice. In the plain AUTOSAR picture ComM learns about a passive start
through its own channel states. Here the callback also turns the event into a request of a ComM *user*,
as if an application had asked. The logic that decides about communication then has one input format for
all reasons. Note 08 shows where these demands meet.

##### User data

The network-management message has free bytes. The setting "user data via Com" means that these bytes are
an ordinary Com PDU. Com packs the signals, PduR has one row to `CanNm` and one to `FrNm`, and the bus
module fetches the bytes when it sends. Nobody calls `Nm_SetUserData` for this. Its table entry is the
dummy.

#### 3. Worked Example

The car sleeps. Another ECU starts the FlexRay bus. Follow the reaction.

```mermaid
sequenceDiagram
  participant F as FrNm
  participant N as Nm
  participant U as User callback
  participant D as Demand logic, NeoComCo
  participant C as ComM
  F->>N: state change, bus sleep to synchronise
  N->>U: state change callback
  U->>D: main bus demand = full
  Note over D: evaluated in the next FlexRay job task
  D->>C: request full communication for the user
  F->>N: state change, synchronise to repeat message
  N->>C: ComM_Nm_NetworkMode
```
*The first event creates a demand. The second one tells ComM that the network runs.*

Read two details from the diagram.

**ComM hears about it twice, for different reasons.** `ComM_Nm_NetworkMode` reports a fact: the channel
is in network mode. The user request states a wish: keep it that way.

**The wish has its own delay.** The callback runs when `FrNm` detects the change. The demand logic runs
at a fixed place in `NeoTask_FrSyncnJob3`, once per activation. With a job every 5 ms, the request
reaches ComM up to about 5 ms after the callback.

Now the opposite case. The bus should sleep and stays awake. Work through the layers in this order:

1. Which state does the bus module report? `Nm_GetState` gives the same view for both buses.
2. If it is *normal operation*, this ECU itself still requests the network. Look at the demand word.
3. If it is *ready sleep*, this ECU has released it. Another node keeps the bus awake.
4. The state report signal of the other node, if it sends one, tells how it got there.

#### 4. Elsewhere

A gateway ECU between several buses often switches the coordinator on. Then `Nm_MainFunction` gets a real
cycle and holds one bus awake until all buses of the group are ready. Ethernet adds `UdpNm` as one more
column in the same table. In small ECUs with a single bus, Nm is almost pure forwarding, as it is here.

**Related**
- [Network management, general note](../../../../../02_Software/19_AUTOSAR/08_Communication-Stack/01_learning/07_network_management.md)
- [Mode Management](../../01_Mode-Management/README.md)
- [CAN Stack](../../03_CAN-Stack/README.md)
- [03 · PDU router](03_pdu_router.md)
- [08 · Communication coordinator](08_communication_coordinator.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
