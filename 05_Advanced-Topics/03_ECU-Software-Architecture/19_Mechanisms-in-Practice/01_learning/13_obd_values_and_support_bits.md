---
id: ecu-mechanisms-in-practice-n-13-obd-values-and-support-bits
title: OBD values and support bits
kind: concept
packages: [NeoDiaBas, NeoComDia, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.4.4.6.3, 7.5.2.6.2, 7.5.3.3, 7.5.3.9" }
  code:
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_srv1" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_srv9" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoSignals_Std" }
    - { package: configuration_output, path: "_neoout/neoi15031_report.txt" }
  ref:
    - { title: "SAE J1979 E/E Diagnostic Test Modes" }
    - { title: "SAE J1979-2 E/E Diagnostic Test Modes: OBDonUDS" }
    - { title: "ISO 15031-5 Road vehicles - Communication between vehicle and external equipment for emissions-related diagnostics - Part 5: Emissions-related diagnostic services" }
status: reviewed
---

# Cornell Notes

## Topic: OBD values and support bits

### Cue Column
- How does a scan tool find out which values an ECU has?
- How do I calculate the four support bytes by hand?
- How does a variable with an own scaling become a standard OBD byte?
- What do calibration identification and calibration verification number tell?
- Why is there sometimes no answer at all?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  T["Scan tool"] -->|"01 00"| M["Support bits<br/>PIDs 01 to 20"]
  M -->|"bit is 1"| R["Request<br/>01 0C"]
  R --> V["Bytes with<br/>standard scaling"]
  M -->|"last bit is 1"| N["Request 01 20<br/>next 32 PIDs"]
  classDef oth fill:#e0e0e0,color:#222222
  classDef svc fill:#e6d9ff,color:#302448
  class T oth
  class M,R,V,N svc
```
*The tool first asks what exists. Then it asks for single values.*

On-board diagnostics (OBD) is the part of the diagnosis that emission law asks for. A standard scan tool must be able to read these values from every ECU. So the
standards fix the numbers, the lengths and the scaling. A project cannot choose them.

Service 01 reads current values. Each value has a *parameter identifier* (PID) of one byte. The answer starts with 0x41, which is 0x01 + 0x40, and repeats the PID.
On CAN one request can hold up to six PIDs.

Some PIDs are only for questions about support: 0x00, 0x20, 0x40 and so on to 0xE0 (7.5.3.3). Each gives four bytes, one bit for each of the next 32 PIDs. The first
bit (the highest bit of the first byte) is the next PID. The last bit says "the next support PID exists too".

General topic: [Diagnostic Stack](../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md).

##### Well-known PIDs

A and B are the first and the second data byte.

| PID | Value | Formula | Range |
|---|---|---|---|
| 0x04 | Calculated load | A × 100 / 255 % | 0 to 100 % |
| 0x05 | Coolant temperature | A − 40 °C | −40 to 215 °C |
| 0x0C | Engine speed | (256 × A + B) / 4 rpm | 0 to 16,383.75 rpm |
| 0x0D | Vehicle speed | A km/h | 0 to 255 km/h |
| 0x0F | Intake air temperature | A − 40 °C | −40 to 215 °C |
| 0x42 | Control module voltage | (256 × A + B) / 1,000 V | 0 to 65.535 V |

#### 2. In the Reference Package

`NeoDiaBas` contains the OBD services, one folder per service. `NeoComDia` receives the request and passes it on.

##### From the variable to the PID

The way is the same in most projects:

1. A configuration entry connects four things: a variable, a PID, the place of the data byte, and a conversion.
2. A generator writes a table of these entries and a report, here `_neoout/neoi15031_report.txt`.
3. The support bits must fit this table. A tool does not ask for a PID whose bit is 0.
4. At a request, the software finds the row, reads the variable, converts it and limits it to the length.

The conversion joins two scalings. The software chooses the inner one, the standard fixes the outer one. [Note 02](02_raw_value_to_physical_value.md)
explains the calculation.

##### Which software is inside?

Service 09 gives vehicle information. Its numbers are called *InfoTypes*. Two of them belong together:

| InfoType | Name | Content |
|---|---|---|
| 0x04 | Calibration identification (CALID) | A name of up to 16 characters for software and calibration |
| 0x06 | Calibration verification number (CVN) | A check number of four bytes, calculated over software and calibration |

The CALID says what *should* be inside. The CVN helps to check what *is* inside. If one byte of the calibration changes, the CVN is different, although the CALID may be the same. The
manufacturer chooses the algorithm. So a scan tool cannot calculate the CVN itself. It compares the number with a list.

In AUTOSAR, Dcm only transports these two values. Their calculation is not a job of the basic software (7.5.3.9).

##### The same values through UDS

"OBD on UDS" (SAE J1979-2) uses the UDS services in place of the old OBD services. The PID moves into a data identifier:

| Classic OBD | UDS identifier | Content |
|---|---|---|
| Service 01, PID xx | 0xF4xx | Current value |
| Service 09, InfoType xx | 0xF8xx | Vehicle information |

AUTOSAR can answer a request for 0xF4xx from the data of service 01 (7.5.2.6.2). The scaling stays the same. The legal approval of the vehicle decides which
protocol it uses.

##### Find the cause

| Symptom | First look | Reason |
|---|---|---|
| No ECU answers | Ignition, connector, protocol of the tool | The tool and the car do not talk yet |
| One PID gives no answer | Its support bit | An ECU stays silent for a PID that it does not have |
| Still no reason visible | Send the request to one ECU only | Some negative answers are not sent after a request to all ECUs (7.4.4.6.3) |
| Request with 0x00 and 0x0C gives nothing | The mix | Support PIDs and data PIDs do not go together in one request (7.5.3.3) |
| New PID is not in the support bits | Generated report | The entry was not built |
| Value is wrong by a constant factor | Scaling of the variable | Inner scaling is not in the conversion |
| Tool shows a PID that your ECU does not have | Sender of the answer | Several ECUs can answer the same request |

#### 3. Worked Example

`FanDemo` is not an engine ECU. So this example uses a second invented ECU. The set of PIDs, the scalings of the variables and the values are invented. The
formulas are those of the standard.

##### Calculate the support bytes

The ECU has the PIDs 01, 04, 05, 06, 0C, 0D, 0F, 11, 1C, 2F, 33 and 42 (all hexadecimal).

Request `01 00` asks for 01 to 20. Write eight PIDs per byte, from the highest bit to the lowest:

| Byte | PIDs | Bits | Hex |
|---|---|---|---|
| A | 01 to 08 | 1001 1100 | 9C |
| B | 09 to 10 | 0001 1010 | 1A |
| C | 11 to 18 | 1000 0000 | 80 |
| D | 19 to 20 | 0001 0001 | 11 |

In byte D, the first 1 is PID 1C. The last 1 is PID 20: the next block is not empty.

The answer is `41 00 9C 1A 80 11`.

| Request | PIDs in this block | Answer |
|---|---|---|
| `01 20` | 2F, 33, and 40 for "more" | `41 20 00 02 20 01` |
| `01 40` | 42 | `41 40 40 00 00 00` |

The last bit of the third answer is 0, so the tool stops here.

**A formula for one bit.** Take the distance *d* from the support PID, 1 to 32. Then the bit value in the 32-bit word is 2^(32 − d). For PID 33 the support PID is 20, so d = 0x13 = 19 and the
value is 2^13 = 0x2000. This is the third byte with 0x20. It matches the table.

##### Calculate the values

| | Engine speed, PID 0C | Coolant temperature, PID 05 |
|---|---|---|
| Physical value | 2,150 rpm | 83 °C |
| Variable | 1 rpm per bit: 2,150 | 0.1 °C per bit: 830 |
| Conversion | × 4 | / 10, then + 40 |
| Result | 8,600 = 0x2198 | 123 = 0x7B |
| Request | `01 0C` | `01 05` |
| Answer | `41 0C 21 98` | `41 05 7B` |

The tool calculates back: 0x21 = 33 and 0x98 = 152, so (256 × 33 + 152) / 4 = 2,150 rpm. And 123 − 40 = 83 °C.

Both in one request, `01 0C 05`: the answer is `41 0C 21 98 05 7B`.

With OBD on UDS the request is `22 F4 0C` and the answer is `62 F4 0C 21 98`. The two data bytes are the same.

**The limit.** At −45 °C the calculation gives −450 / 10 + 40 = −5. One byte cannot hold this, so the software sends 0. The tool shows −40 °C. Without the limit, −5 would become 251, and the tool would
show 211 °C.

#### 4. Elsewhere

The AUTOSAR Dcm can do all this itself. PIDs are containers in its configuration, each with a size and read functions. Dcm builds the support bits from the
configured PIDs (7.5.3.3). The reference package keeps the OBD services in a package of their own. Both ways must give the same bytes, because the standard fixes them.

**Related**
- [11 · Tester values and routines](11_tester_values_and_routines.md)
- [02 · From raw value to physical value](02_raw_value_to_physical_value.md)
- [Diagnostic Communication](../../11_Basic-Software/08_Diagnostic-Communication/README.md)
- [UDS and OBD](../../../../03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
