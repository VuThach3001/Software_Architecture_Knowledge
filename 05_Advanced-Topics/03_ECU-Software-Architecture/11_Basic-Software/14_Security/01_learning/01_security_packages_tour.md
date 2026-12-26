---
id: ecu-bsw-security-n-01-security-packages-tour
title: Security packages tour
kind: concept
packages: [NeoSecServices, NeoSecuMgr, NeoSIA]
sources:
  spec:
    - { release: R19-11, document: SRS_CryptoStack, section: "4, 5.1.1.4.2" }
    - { release: R19-11, document: EXP_UtilizationOfCryptoServices, section: "4.1, 4.3" }
    - { release: R20-11, document: SWS_IntrusionDetectionSystemManager, section: "7.1" }
  code:
    - { package: NeoSecServices, path: "NeoSecServices" }
    - { package: NeoSecuMgr, path: "NeoSecuMgr" }
    - { package: NeoSIA, path: "NeoSIA" }
status: reviewed
---

# Cornell Notes

## Topic: Security packages tour

### Cue Column
- Which four questions does the security software of an ECU answer?
- What is the difference between a security goal and a security mechanism?
- Why is one strong mechanism not enough?
- Which subjects does each of the three packages cover?

### Notes Section

#### 1. Essence

![Four stages of one release: signed in the backend, checked before installation, checked at every start, and watched while running](assets/01_security_packages_tour-release-life.svg)
*Follow one invented release from left to right. Each stage in the ECU makes its own check and does not rely on the one before.*

**Safety** protects people from faults of the system. **Security** protects the system from people who act
on purpose. The difference changes the design. A fault is random and does not learn. An attacker chooses
the weakest place and tries again.

##### Four questions

| Question | Mechanism | Note |
|---|---|---|
| Is this software genuine? | Signed updates, secure boot | [05](05_secure_boot.md), [07](07_software_update.md) |
| Is this message or this person genuine? | Message authentication, certificates, challenge and response | [03](03_crypto_services.md), [06](06_secure_debug_and_feature_activation.md), [09](09_immobiliser_and_access.md) |
| Where are the secrets? | Hardware security module, key management | [02](02_hsm_firmware_and_driver.md), [04](04_key_manager.md) |
| What if something gets through? | Intrusion detection, then an update | [08](08_intrusion_detection.md) |

##### From goal to mechanism

A **goal** says what must stay true, for example "only genuine torque requests change the torque". A
**mechanism** is one way to reach it, for example a message authentication code. Start with the goal.
A team that starts with the mechanism often protects the wrong thing well.

ISO/SAE 21434 describes this path. It asks for a **threat analysis and risk assessment** (TARA):

1. List what is worth protecting. These are the *assets*.
2. Describe how each asset could be harmed and what the damage would be.
3. Estimate how feasible the attack is.
4. Combine damage and feasibility into a risk.
5. Decide: avoid, reduce, share or accept (retain) the risk.

Two UN regulations make the subject part of type approval. R155 asks the vehicle manufacturer for a cyber
security management system. R156 asks for a software update management system. Both look at the whole life
of the vehicle and not only at the day of its release.

##### Defence in depth

Every mechanism has a limit. Secure boot checks the software at the start and says nothing about messages
that arrive later. Message authentication says nothing about a sender whose own software was replaced. So
the mechanisms overlap, and a failure of one is caught or at least seen by another. This is called
**defence in depth**.

The layers depend on each other in one direction. All of them need keys, and all keys need a protected
place. A mistake in key handling therefore weakens every layer at once.

#### 2. In the Reference Package

```mermaid
flowchart TB
  T["Security subjects of this topic"]
  T --> A["NeoSIA"]
  T --> S["NeoSecServices"]
  T --> M["NeoSecuMgr"]
  A --> A1["Immobiliser and access"]
  S --> S1["Crypto stack, SecOC,<br/>key manager, intrusion detection"]
  M --> M1["HSM driver, secure boot, debug,<br/>feature activation, update"]
  classDef app fill:#cfe8ff,color:#17324d
  classDef svc fill:#e6d9ff,color:#302448
  classDef any fill:#e0e0e0,color:#222222
  class A,A1 app
  class S,S1,M,M1 svc
  class T any
```
*Which package covers which subject. The lines sort the subjects. They do not show calls.*

| Package | Role | Cluster and layer in the [layer map](../../../01_Architecture-Overview/01_learning/03_layer_map_of_all_packages.md) |
|---|---|---|
| [`NeoSecServices`](../../../18_Package-Atlas/17_AUTOSAR-Libraries/README.md) | Csm, CryIf, Crypto, SecOC, KeyM and IdsM | 17 AUTOSAR Libraries, library |
| [`NeoSecuMgr`](../../../18_Package-Atlas/12_Infrastructure/README.md) | HSM driver, secure boot, secure debug, feature activation, software update | 12 Infrastructure, services |
| [`NeoSIA`](../../../18_Package-Atlas/01_Application-Supervisor/README.md) | Immobiliser, and access protection for memory ranges | 1 Application Supervisor, application |

The six modules of `NeoSecServices` have public AUTOSAR names. AUTOSAR spreads them over several layers: Csm
is a service, CryIf an abstraction and Crypto a driver. The layer in the table is an ordering of this
knowledge base. For secure boot, secure debug, feature activation and the immobiliser, AUTOSAR Classic R19-11 has no
module of its own.

These notes teach the mechanisms in general. They say nothing about how a particular build is protected.
All numbers in part 3 of every note are invented.

#### 3. Worked Example

A small TARA with invented scales. Damage goes from 1 to 4 and feasibility from 1 to 3. The risk is their
product. The team treats every risk of 6 or more. ISO/SAE 21434 uses other scales: its risk values go from 1 to 5, and
the way to calculate them is left open.

| Threat | Damage | Feasibility | Risk | Decision |
|---|---|---|---|---|
| A forged message requests torque | 4 | 3 | 12 | Reduce: authenticate the message |
| Foreign software is installed | 4 | 2 | 8 | Reduce: signed update and secure boot |
| Someone reads the fault memory | 1 | 3 | 3 | Accept |

Message authentication lowers the feasibility of the first threat from 3 to 1, so its risk becomes
4 × 1 = **4**. The damage stays at 4, because a forged torque request would be just as harmful as before.
Most security mechanisms act on feasibility. To lower the damage you need another kind of design, for
example a limit in the receiver that holds for every request, genuine or not.

Now look at the assumptions. The value 1 is only right while the key is secret. So a new asset appears in
the list: the key itself. A TARA is repeated until no new asset appears, and again when a new attack
becomes public.

#### 4. Elsewhere

General IT uses the same questions with other tools: a platform module for keys, signed operating system
images and central log analysis. AUTOSAR Adaptive offers crypto, identity management and update as platform
services. A small sensor often has only a fixed key and message authentication, and relies on its
neighbour for the rest.

**Related**
- [Crypto stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md): how the AUTOSAR modules work
- [Protected communication](../../07_Protected-Communication/README.md)
- [Cryptography](../../../../../02_Software/15_Embedded-Security/02_Cryptography/README.md)
- [Safety](../../13_Safety/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
