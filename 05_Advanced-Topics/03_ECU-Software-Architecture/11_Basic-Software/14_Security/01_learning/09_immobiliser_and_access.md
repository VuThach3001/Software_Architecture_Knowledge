---
id: ecu-bsw-security-n-09-immobiliser-and-access
title: Immobiliser and access
kind: concept
packages: [NeoSIA]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.3.4.11, 7.3.4.13, 7.5.2.10.4, 7.5.2.10.5" }
  code:
    - { package: NeoSIA, path: "NeoSIA" }
status: reviewed
---

# Cornell Notes

## Topic: Immobiliser and access

### Cue Column
- Why is the engine control unit a good place to enforce the immobiliser?
- What must happen when the permission disappears while the engine runs?
- What is the difference between authentication and authorisation?
- How do roles limit the damage of a lost tool?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  [*] --> Locked
  Locked --> Asking: driver wants to start
  Asking --> Released: valid permission
  Asking --> Locked: refused or no answer
  Released --> Running: engine starts
  Running --> Running: permission link lost
  Running --> Locked: engine off, drive ended
  Released --> Locked: no start in time
```
*An invented, simplified model. Losing the link affects the next start, never the running engine.*

An **immobiliser** prevents a vehicle from moving under its own power without a valid key. A door lock keeps people
out. The immobiliser still works when somebody is already inside.

UN Regulation R162 covers immobilisers. It came out of R116, whose content was split into three regulations. R162 names a
code that acts on a control unit needed for driving as one way to immobilise. Insurance requirements also play a role.

##### The principle

Three parties take part:

| Party | Task |
|---|---|
| Key or phone | Proves that it belongs to this vehicle |
| Vehicle access unit | Checks the proof and gives the permission |
| Engine or drive control unit | Refuses to start without the permission |

The last party matters most. If only the access unit decided, someone could replace it or go around it. The control unit
of the engine is needed for driving in any case. So it is the right place to **enforce** the decision. In an
electric vehicle, a control unit of the electric drive can have this role.

The proof uses challenge and response with a fresh number ([note 06](06_secure_debug_and_feature_activation.md)). A fixed
code would work for one day only, until somebody records it. The permission between the ECUs needs the same care as the
proof of the key.

##### Safety has priority

An immobiliser is a security function that can stop a vehicle. It must therefore never become a danger:

- It acts **before the start**. It does not stop a running engine. R162 has the same rule, with exceptions for special
  vehicles.
- An error during the drive is stored and has an effect only after the vehicle has stopped.
- A restart at a red light, for example by a start-stop system, belongs to the same drive.
- The driver gets a clear message, because "engine does not start" looks like a defect.

##### Service has to be possible

Keys get lost, and control units fail. The design needs an authorised process to teach new keys and new units, usually with
a connection to the manufacturer. This process is the most sensitive part, because it does exactly what a thief would
like to do. It needs a proven identity of the person, a record of every use and a small group of permitted users.

##### Access levels

The same idea exists for all functions of the ECU. Two words must be kept apart:

- **Authentication** asks: who are you?
- **Authorisation** asks: what may you do?

A design with one level "unlocked" gives everybody everything. Better is a **role** for each kind of user, with only the
rights that the task needs. This is the principle of **least privilege**. The AUTOSAR module Dcm supports two
models. *Security levels* allow one active level at a time, and a change from a non-default diagnostic session closes it again.
*Authentication* keeps a state for each connection, with roles from the tester's certificate and optional lists of
additional permitted services.

#### 2. In the Reference Package

[`NeoSIA`](../../../18_Package-Atlas/01_Application-Supervisor/README.md) holds the immobiliser and the access protection of memory ranges. It belongs to
cluster 1 Application Supervisor and so to the application layer. This fits its role: the decision to allow an engine
start is a vehicle function and not a basic service.

This note deliberately describes only the idea. It contains nothing about the method, the partners or the protection of
a particular build or vehicle.

#### 3. Worked Example

**Roles as bits.** The example is invented. The method is the one that AUTOSAR describes for Dcm: a certificate and a service
each have a bit field. The ECU combines them with a bitwise AND. A result that is not zero permits the service.

| Bit | 3 | 2 | 1 | 0 |
|---|---|---|---|---|
| Role | Production | Key service | Workshop | Reader |

| Service | Permitted roles | Workshop tool `0010` | Key service tool `0110` |
|---|---|---|---|
| Read the fault memory | `1111` | `0010`, allowed | `0110`, allowed |
| Reset the service interval | `1010` | `0010`, allowed | `0010`, allowed |
| Teach a new key | `0100` | `0000`, **refused** | `0100`, allowed |
| Write the serial number | `1000` | `0000`, **refused** | `0000`, **refused** |

The key service tool has two roles, `0100` and `0010`, so it can also do ordinary workshop work. If a normal workshop
tool is stolen, the thief can use 2 of the 4 services, and none of them helps to steal a vehicle. If every
tool had the value `1111`, one stolen tool would open all 4.

**A drive with a fault.** Follow the state model of part 1.

| Time | Event | State |
|---|---|---|
| 08:00 | The driver presses start, the permission is valid | Released, then Running |
| 08:20 | The access unit fails at 80 km/h | Running. The fault is stored |
| 08:45 | The driver parks and switches off | Locked |
| 08:50 | The driver presses start, there is no answer | Asking, then Locked |

At 08:20 a purely security-minded design would lock at once, and the engine would stop on the road. The model accepts
that a vehicle without a valid permission continues for 25 minutes. The reverse decision applies at 08:50: now
"no answer" means "no start". The vehicle stands safely, so security may win.

#### 4. Elsewhere

Buildings use the same split: a reader checks the card and a lock enforces the decision. Many vehicles extend the idea
to other parts, so that a stolen control unit does not work in another vehicle. This is called component protection. It
reduces the value of stolen parts, but it makes repair with used parts harder.

**Related**
- [06 · Secure debug and feature activation](06_secure_debug_and_feature_activation.md)
- [04 · Key manager](04_key_manager.md)
- [Diagnostic communication](../../08_Diagnostic-Communication/README.md)
- [Diagnostic stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
