---
id: ecu-bsw-security-n-07-software-update
title: Software update
kind: concept
packages: [NeoSecuMgr]
sources:
  spec:
    - { release: R19-11, document: EXP_FirmwareOverTheAir, section: "1, 1.1, 1.4, 3.2, 3.3, 5.1.1.2, 5.1.1.3, 5.1.1.4, 5.2.1.2, 5.2.1.3, 5.2.1.4, 5.2.1.6, 5.4.1" }
    - { release: R19-11, document: RS_FirmwareOverTheAir, section: "4.2.1, 4.2.2" }
  code:
    - { package: NeoSecuMgr, path: "NeoSecuMgr" }
status: reviewed
---

# Cornell Notes

## Topic: Software update

### Cue Column
- Which phases does an update pass, and which ones may run while driving?
- Why is a valid signature not enough to accept a release?
- How can an ECU go back to old software and still refuse old software?
- What happens when the ignition is switched off in the middle?

### Notes Section

#### 1. Essence

```mermaid
stateDiagram-v2
  [*] --> Receive: update offered
  Receive --> Receive: continue after a break
  Receive --> Verify: all data stored
  Verify --> Ready: all four checks pass
  Verify --> Keep: check fails
  Ready --> Trial: vehicle in a safe state
  Trial --> Confirmed: new software works
  Trial --> Keep: start fails
  Confirmed --> [*]: old software invalid
  Keep --> [*]: old software runs on
```
*The aim of the design: every path ends with software that runs.*

An update is the strongest tool of a manufacturer: it can repair a weakness in the whole fleet. It is
also the most attractive target, because it can replace everything. So it must be **secure** and **robust**.

##### The phases

AUTOSAR describes firmware over the air (FOTA) in an explanatory document, which has draft status in R19-11. A
**master** in the vehicle receives the software from a backend and distributes it. The ECU that gets it is the
**target**.

| Phase | What happens | While driving? |
|---|---|---|
| Download | Backend to master | Yes |
| Installation | Master to target, in pieces, into memory that is not in use | Yes, if the hardware allows it |
| Verification | The new software is checked | Yes |
| Activation | The target switches to the new software | No. Only in a safe state of the vehicle |
| Rollback | The previous software returns after an error | No |

Two memory layouts are common. With **two slots**, the ECU runs from one and writes into the other. The activation
is only a switch. With **one slot**, the new software waits in other memory and is copied during the
activation. The copy needs a second check, and the old version needs a backup.

The AUTOSAR document places the first check of authenticity in the master and lets the target repeat it. This note
looks at a target that checks for itself, because then it does not have to trust the master.

##### Four checks before the activation

1. **Genuine:** the signature matches and comes from a key that may sign software for this ECU.
2. **Complete:** every piece arrived and was stored correctly.
3. **Suitable:** the release fits this hardware, this variant and the other ECUs of the vehicle.
4. **New enough:** the release is not older than the ECU permits.

The fourth check is easy to forget. The signature of an old release stays valid as long as its key is trusted. If a weakness was repaired in
release 8, then release 7 is still perfectly signed and still has the weakness. Installing it on purpose is a
**downgrade attack**.

##### Two kinds of going back

| | Wanted | Not wanted |
|---|---|---|
| Situation | The new release does not start | Somebody offers an old release |
| Name | Rollback | Downgrade |
| Answer | Return to the previous software | Refuse |

A **security version** resolves the conflict. It is a separate number in the signed data. It increases only when a
release repairs a weakness. The ECU stores the lowest security version that it still accepts. This stored
minimum can only grow.

The moment of the increase matters. If the ECU raises the minimum *before* the new software has proved itself, it
blocks its own way back. So it raises the number after the confirmation. The AUTOSAR document has the same idea:
the old partition becomes invalid after the new software is confirmed, so that nobody can force a return to it.

##### Decisions for the architect

- **Interruption.** Progress must survive a loss of power. AUTOSAR suggests NvM for this data.
- **Dependencies.** If several ECUs must change together, only the master may decide about activation and return.
- **Stored data.** Old and new software may expect different layouts of the learned values.
- **Who asks the driver?** ISO 24089 and UN R156 deal with the organisation around the update, for example
  records, information for the user and the effect on type approval.

#### 2. In the Reference Package

Software update is one of the subjects of
[`NeoSecuMgr`](../../../18_Package-Atlas/12_Infrastructure/README.md), cluster 12 Infrastructure in the layer map. The
general topic is [Bootloader and DFU](../../../../../02_Software/03_Microcontrollers/10_Bootloader-DFU/README.md).

This note does not say which checks, versions or layouts a particular build uses, and nothing about its protection.

#### 3. Worked Example

**The version check.** All releases are invented and correctly signed. The ECU runs release 7 with security version 3.
The stored minimum is 3.

| Step | Event | Decision | Running | Minimum |
|---|---|---|---|---|
| 1 | Release 8 arrives, security version 4 | 4 ≥ 3, install and try | 8 on trial | 3 |
| 2 | Release 8 starts and is confirmed | Raise the minimum | 8 | 4 |
| 3 | Somebody offers release 7, security version 3 | 3 < 4, **refuse** | 8 | 4 |
| 4 | Release 9 arrives, security version 4 | 4 ≥ 4, install and try | 9 on trial | 4 |
| 5 | Release 9 fails to start | Return to release 8. 4 ≥ 4 permits it | 8 | 4 |

Change one detail: the ECU raises the minimum already in step 1, before the trial. If release 8 then fails, release 7
has security version 3 and is below the minimum of 4. The ECU has no permitted release left. The same two
rules in another order have made the update fragile.

Why not use the release number as the minimum? It would rise with every confirmed release. Then each ordinary
release would close the way back to its predecessor, even when no weakness was repaired.

**The interruption.** A release of 6 MiB travels in pieces of 4 KiB. That is 6 × 1,024 / 4 = **1,536** pieces. Each one
takes 50 ms, so the transfer takes 76.8 s. The ignition goes off after 900 pieces. In the next driving cycle, the ECU
reports its stored progress, and the master sends the remaining 636 pieces in 31.8 s. The signature is
checked over the complete software at the end, not only over the part of the last cycle.

#### 4. Elsewhere

MCUboot offers two slots, a trial start with confirmation and a security counter. Android uses two system
partitions with a similar switch. The open framework Uptane is made for vehicles. It divides the signing among
several roles, so that one stolen key is not enough. AUTOSAR Adaptive has an update and configuration
management cluster.

**Related**
- [05 · Secure boot](05_secure_boot.md): repeats the check at every start
- [04 · Key manager](04_key_manager.md): the same counter idea for keys
- [Post-build](../../../07_Post-Build/README.md)
- [Startup and Shutdown](../../../08_Startup-and-Shutdown/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
