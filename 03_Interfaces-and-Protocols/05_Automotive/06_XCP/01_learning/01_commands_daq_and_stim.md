---
id: xcp-n-01-commands-daq-and-stim
title: Commands, DAQ and STIM
kind: concept
packages: [NeoComPtc, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_XCP, section: "7, 7.1, 10.2.2" }
  code:
    - { package: NeoComPtc, path: "NeoComPtc/Xcp" }
    - { package: configuration_output, path: "_neoout/Xcp_A2L.a2l" }
  ref:
    - { title: "ASAM MCD-1 XCP (Universal Measurement and Calibration Protocol), public overview page", url: "https://www.asam.net/standards/detail/mcd-1-xcp/wiki" }
    - { title: "pyXCP, open-source XCP master: command codes and data types", url: "https://github.com/christoph2/pyxcp" }
status: reviewed
---

# Cornell Notes

## Topic: Commands, DAQ and STIM

### Cue Column
- How do I see from the first byte what kind of packet I have?
- Which commands read and write one value?
- Why is a DAQ list better than asking again and again?
- How do I turn the bytes of a DTO back into physical values?
- How many bytes per second does a DAQ list need?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  M["Master<br/>tool on the PC"] -->|"CTO: command"| S["Slave<br/>ECU"]
  S -->|"CTO: response, error, event, service"| M
  S -->|"DTO: DAQ, measured data"| M
  M -->|"DTO: STIM, data for the ECU"| S
  classDef ext fill:#e0e0e0,color:#222222
  classDef svc fill:#e6d9ff,color:#302448
  class M ext
  class S svc
```
*Command packets control the connection. Data packets carry the values. Both exist in both directions.*

During development, an engineer wants to see variables and change parameters while the ECU runs. Sending every variable in
a normal bus message would need too many messages and a new build for each wish. XCP solves this: the tool names a memory
address, and the ECU reads or writes it.

The tool is the **master**, the ECU is the **slave**. The slave knows only addresses. The **A2L file** on the PC is the map from a name
to its address, data type, scaling and unit. It must belong to exactly this build.

##### The first byte tells the packet type

A **CTO** (command transfer object) carries commands and their answers. A **DTO** (data transfer object) carries synchronous
data. The first byte is the **packet identifier** (PID).

| First byte from the slave | Meaning | Second byte |
|---|---|---|
| `FF` | Positive response | Data of the answer |
| `FE` | Error | Error code, for example `22` out of range, `25` access locked |
| `FD` | Event, for example "samples were lost" | Event code |
| `FC` | Service request, for example a text for the user | Service code |
| `00` to `FB` | DTO with measured data | Time stamp or data, or the list number (see below) |

The direction matters. `FF` *from the master* is the command CONNECT, and `FE` from the master is DISCONNECT. From the master,
`C0` to `FF` are commands, and `00` to `BF` are DTOs for STIM.

In this note the PID of a DTO is an **absolute** number: it alone names the list and the ODT (explained below). Other set-ups
number the ODTs again in each list. Then the list number follows directly after the PID.

##### CONNECT and simple memory access

CONNECT is always the first command. Its answer has eight bytes:

| Byte | Content |
|---|---|
| 0 | `FF`, positive response |
| 1 | Resources: bit 0 calibration and pages, bit 2 DAQ, bit 3 STIM, bit 4 flash programming |
| 2 | Basic mode. Bit 0 is the **byte order**: 0 = low byte first, 1 = high byte first. Bits 1 and 2: `00` = each address holds one byte |
| 3 | Largest CTO in bytes |
| 4–5 | Largest DTO in bytes |
| 6, 7 | Version of the protocol and of the transport part |

All numbers of two or four bytes use this byte order, also bytes 4 and 5 of this answer.

| Command | Code | What it does |
|---|---|---|
| SHORT_UPLOAD | `F4` | Reads a few bytes. The address is in the command. |
| SET_MTA | `F6` | Sets the **memory transfer address** (MTA), a pointer inside the slave |
| UPLOAD | `F5` | Reads from the MTA. The pointer then moves on. |
| DOWNLOAD | `F0` | Writes to the MTA. The pointer then moves on. |

"Up" means from the ECU to the tool. A slave can protect a resource, such as calibration. **Seed and key** is the step that unlocks
a resource for an authorised tool.

Parameters often exist on two **calibration pages**: a reference page that stays unchanged, and a working page in RAM. The tool can
switch between them, so one click compares old and new.

##### From polling to DAQ

**Polling** means one SHORT_UPLOAD per value and sample. It is easy, but the time of each sample depends on the tool, and two
values can come from two different calculation cycles.

With **DAQ** (data acquisition) the tool describes the measurement once. Then the ECU sends by itself.

| Word | Meaning |
|---|---|
| ODT entry | One address and one length |
| ODT, object descriptor table | The entries that fill one DTO |
| DAQ list | All ODTs that are sampled at the same moment |
| Event channel | The moment, for example the end of a cyclic task |
| Prescaler | Use only every n-th event |
| Time stamp | ECU time of the sample, in the first DTO of each sample |

In a **static** set-up the number and size of the lists are fixed in the ECU. In a **dynamic** set-up the tool asks for memory with
FREE_DAQ, ALLOC_DAQ, ALLOC_ODT and ALLOC_ODT_ENTRY, in this order. Then it fills the entries.

**STIM** uses the same lists in the other direction. The tool sends DTOs, and the ECU writes the values into its variables at the
event. This allows a **bypass**: an algorithm on the PC gets its inputs by DAQ and returns its result by STIM. The
ECU function uses this result in place of its own.

#### 2. In the Reference Package

The XCP slave is the folder `Xcp` in the package `NeoComPtc`. The files `Xcp_Cmd*.c` contain one command each, so you can follow a
trace command by command. The generated file `_neoout/Xcp_A2L.a2l` describes events and limits for the tool.

- [XCP module, general view](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/01_learning/01_xcp_module.md): sampling, queue and lost samples.
- [XCP module, package view](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/05_Transport-and-Measurement-Protocols/01_learning/03_xcp_module.md): files, RAM and the different buses.

AUTOSAR asks for dynamic DAQ, time stamps, stimulation, bypassing and page switching (SWS XCP, chapter 7).

#### 3. Worked Example

Everything here is **invented**, also the addresses. The bus is classic CAN with 11-bit identifiers: `0x1A4` from the tool, `0x3C0` from the ECU.

| Signal | Address | Type | Scaling |
|---|---|---|---|
| `Demo_nMotor` | `0x00ABCD10` | unsigned, 2 bytes | 0.25 rpm per bit |
| `Demo_TAmb` | `0x00ABCD24` | unsigned, 1 byte | 0.5 °C per bit, offset −40 |

Event channel 2 comes every 20 ms. The prescaler is 2, so a sample is taken every 40 ms. The time stamp has 2 bytes with 0.1 ms per tick.

##### Set-up

| Step | Master sends | Slave answers | Meaning |
|---|---|---|---|
| 1 | `FF 00` | `FF 05 00 08 08 00 01 01` | CONNECT. See below. |
| 2 | `D6` | `FF` | FREE_DAQ: delete old lists |
| 3 | `D5 00 01 00` | `FF` | ALLOC_DAQ: 1 list |
| 4 | `D4 00 00 00 01` | `FF` | ALLOC_ODT: list 0 gets 1 ODT |
| 5 | `D3 00 00 00 00 02` | `FF` | ALLOC_ODT_ENTRY: list 0, ODT 0, 2 entries |
| 6 | `E2 00 00 00 00 00` | `FF` | SET_DAQ_PTR: list 0, ODT 0, entry 0 |
| 7 | `E1 FF 02 00 10 CD AB 00` | `FF` | WRITE_DAQ: 2 bytes from `0x00ABCD10` |
| 8 | `E1 FF 01 00 24 CD AB 00` | `FF` | WRITE_DAQ: 1 byte from `0x00ABCD24`, entry 1 |
| 9 | `E0 10 00 00 02 00 02 00` | `FF` | SET_DAQ_LIST_MODE: time stamp on, list 0, event 2, prescaler 2, priority 0 |
| 10 | `DE 02 00 00` | `FF 00` | START_STOP_DAQ_LIST: select list 0. Its first PID is `00`. |
| 11 | `DD 01` | `FF` | START_STOP_SYNCH: start all selected lists |

The answer in step 1: `05` = bits 0 and 2, so calibration and DAQ are available. `00` = low byte first, one byte per address. The largest CTO is 8 bytes. The
largest DTO is `08 00`, low byte first, so also 8. In steps 7 and 8 the address `00 AB CD 10` therefore appears as `10 CD AB 00`.
The `FF` in the second byte means "no single bit selected". The fourth byte, `00`, is the address extension, for example for a second memory area.
After each WRITE_DAQ the pointer moves to the next entry of the *same* ODT. A new ODT needs a new SET_DAQ_PTR. The second byte in steps 3 to 6 is reserved.

##### Decode two DTOs

![Two memory cells are copied at an event into one packet of six bytes: identifier, time stamp, speed and temperature.](assets/01_commands_daq_and_stim-memory-to-packet.svg)
*One event gives one packet here. The packet contains no names and no addresses: the tool knows the order from the set-up.*

| Bytes | Rule | DTO 1: `00 40 1F 20 17 75` | DTO 2: `00 D0 20 7A 17 76` |
|---|---|---|---|
| 0 | PID, here list 0, ODT 0 | `00` | `00` |
| 1–2 | Time, low byte first | `0x1F40` = 8,000 → 0.800 s | `0x20D0` = 8,400 → 0.840 s |
| 3–4 | Speed × 0.25 | `0x1720` = 5,920 → 1,480 rpm | `0x177A` = 6,010 → 1,502.5 rpm |
| 5 | Temperature × 0.5 − 40 | `0x75` = 117 → 18.5 °C | `0x76` = 118 → 19.0 °C |

The distance is 400 ticks = 40 ms. This fits 2 × 20 ms, so no sample is missing between the two.

##### How many bytes per second?

- Samples per second: 1,000 ms / 40 ms = 25.
- One packet: 1 (PID) + 2 (time) + 3 (data) = 6 bytes.
- **25 × 6 = 150 bytes per second.** Only 75 of them are measured data.
- On the bus: a CAN frame with 6 bytes takes 95 bit times, with the 3 bits of pause after it and without stuff bits. 25 × 95 = 2,375 bit/s, or about 0.5 % of 500 kbit/s.

Polling needs more: two commands of 8 bytes and answers of 3 and 2 bytes are 21 bytes per sample, or 525 bytes per second.

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| No answer to CONNECT | The two CAN identifiers, bit rate | The slave hears nothing, or the tool listens to a wrong identifier |
| All values are nonsense after a new build | Version of the A2L file | The addresses have moved |
| Speed 1,480 rpm shows as 2,053.75 rpm | Byte order | `20 17` was read as `0x2017` |
| Distance of time stamps is sometimes doubled | Event packets `FD`, bus load | A sample was dropped. Some slaves set the highest bit of the PID instead of sending an event. |
| Time jumps back about every 6.6 s | Size of the time stamp | 65,536 ticks × 0.1 ms: the counter starts again at 0 |

#### 4. Elsewhere

CCP, the CAN Calibration Protocol, is the predecessor. It has similar commands and lists, but works only on CAN. XCP separates the
protocol from the transport, so the same commands also run on Ethernet, FlexRay and USB. For workshop
data use [UDS](../../07_UDS-and-OBD/01_learning/01_uds_services_and_sessions.md): it has fixed identifiers and needs no A2L file, but
offers only what the ECU developer has prepared.

**Related**
- [UDS services and sessions](../../07_UDS-and-OBD/01_learning/01_uds_services_and_sessions.md)
- [A2L generation from descriptions](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/01_learning/03_a2l_generation_from_descriptions.md)
- [Calibration parameters in components](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/01_learning/02_calibration_parameters_in_components.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
