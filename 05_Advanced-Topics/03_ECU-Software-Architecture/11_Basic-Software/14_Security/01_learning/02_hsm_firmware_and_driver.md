---
id: ecu-bsw-security-n-02-hsm-firmware-and-driver
title: HSM firmware and driver
kind: concept
packages: [NeoSecuMgr, NeoSecServices]
sources:
  spec:
    - { release: R19-11, document: SWS_CryptoDriver, section: "7.1.1, 7.1.2, 7.2.4" }
    - { release: R19-11, document: SRS_CryptoStack, section: "5.1.1.1.2, 5.1.1.4.2, 5.1.1.4.3" }
    - { release: R19-11, document: EXP_UtilizationOfCryptoServices, section: "4.4, 5.2" }
  code:
    - { package: NeoSecuMgr, path: "NeoSecuMgr" }
status: reviewed
---

# Cornell Notes

## Topic: HSM firmware and driver

### Cue Column
- What does an HSM protect that a crypto library in the application cannot?
- Which two programs must fit together, and who delivers them?
- When is a job slower in hardware than in software?
- What should the ECU do when the HSM does not answer?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  subgraph HOST["Host side"]
    A["Application<br/>and crypto stack"] --> D["HSM driver"]
  end
  D -->|"request"| B["Shared memory<br/>and interrupt"]
  B -->|"result"| D
  subgraph HSM["Hardware security module"]
    F["HSM firmware<br/>on its own core"] --> K["Protected keys"]
    F --> C["Crypto accelerators"]
    F --> R["Random number<br/>generator"]
  end
  B <--> F
  classDef app fill:#cfe8ff,color:#17324d
  classDef mcal fill:#ffd6d6,color:#512321
  classDef hw fill:#e0e0e0,color:#222222
  class A app
  class D mcal
  class B,F,K,C,R hw
```
*The host sends data and a key number. The key itself stays on the right side.*

A **hardware security module** (HSM) is a small computer inside the microcontroller. It has its own core, its
own memory and usually its own crypto hardware. The cores that run the application are called the **host**.

The main benefit is separation, not speed. A crypto library on the host needs the key in host memory. Any
serious software error on the host can then expose it. With an HSM, the host can only ask "compute this
with key number 3". An attacker who controls the host may misuse the service while they have control. They
do not get the key, so they cannot use it elsewhere or later.

AUTOSAR asks for the same rule at its interfaces: users address keys by identifiers, and no interface
gives out a secret key in plain form.

##### Classes of modules

The public EVITA research project proposed three classes, and many people still use the names.

| Class | Typical hardware | Typical use |
|---|---|---|
| Light | Symmetric crypto only, no own programmable core | Sensors and actuators |
| Medium | Own programmable core, symmetric crypto | Communication between control units inside the vehicle |
| Full | As medium, plus hardware for asymmetric crypto | Units with a communication link to the outside |

The **Secure Hardware Extension** (SHE) is an older and smaller idea: a fixed function block with a few key
slots and AES-128. The ECU developer cannot load own firmware into it.

##### Two programs, one contract

The **firmware** runs inside the HSM. The **driver** runs on the host. They are built separately, may come from
different suppliers, and can be updated at different times. The request format between them is a contract. It
needs a version number, and the driver should check it before its first real job.

The driver itself has a simple task:

1. Put the request and references to the data into shared memory.
2. Signal the HSM.
3. Learn about the end, by an interrupt or by polling.
4. Give the result or the error to the caller.

The shared memory is the border between the two sides. The firmware must treat everything in it as
untrusted: it checks lengths, addresses and key numbers, and it copies a value before it checks and uses it.

##### Decisions for the architect

| Decision | Point to consider |
|---|---|
| Which jobs go to the HSM? | Jobs with secret keys first. Speed is the second reason |
| What may each key do? | A key for checking messages should not also decrypt data |
| How many jobs in parallel? | One long job can delay many short ones |
| What if the HSM is silent? | Define a time limit and a safe reaction for each function |
| Who updates the firmware? | It needs its own signed update and its own way back |

The fourth row connects security with safety. "No answer" must never mean "accepted". It should not stop a
moving vehicle either. Each function needs its own defined substitute behaviour.

#### 2. In the Reference Package

The HSM driver belongs to [`NeoSecuMgr`](../../../18_Package-Atlas/12_Infrastructure/README.md), cluster 12
Infrastructure, which the layer map files under services. The public AUTOSAR modules of the crypto stack belong to
[`NeoSecServices`](../../../18_Package-Atlas/17_AUTOSAR-Libraries/README.md).

In general, the firmware of an HSM is a program of its own. It is linked separately and has its own version, so a build
process has to plan its delivery. How separate program parts come together in general is a subject of the
[Post-build](../../../07_Post-Build/README.md) topic.

This note explains the principle only. It gives no information on the protection of a particular build.

#### 3. Worked Example

All times are invented. A message authentication code (MAC) is computed in blocks of 16 bytes.

| Way | Fixed cost per job | Cost per block |
|---|---|---|
| Software on the host | about 0 µs | 2 µs |
| HSM | 40 µs for request and answer | 0.25 µs |

**Where is the break-even point?** The HSM wins when 2n > 40 + 0.25n, so n > 22.9 blocks.

| Data | Blocks | Software | HSM |
|---|---|---|---|
| 16 bytes | 1 | 2 µs | 40.25 µs |
| 368 bytes | 23 | 46 µs | 45.75 µs |
| 4,096 bytes | 256 | 512 µs | 104 µs |

For a short message the HSM is about 20 times slower, and it is often still the right choice, because the key
stays inside. The comparison also shows why drivers accept several blocks in one request.

**What does a long job do?** The HSM handles one job at a time. At 0 ms it starts to check a signature, which
takes 40 ms. At 1 ms a MAC job arrives that must be finished within 10 ms. It has to wait 39 ms and
misses its limit. Suppose the firmware can divide the signature job into slices of 2 ms and serve urgent jobs
between them. Then the MAC job waits at most 2 ms and keeps its limit. Priorities on the host cannot solve
this alone, because the job already runs inside the HSM.

#### 4. Elsewhere

A separate **secure element** on the board does a similar job behind a serial bus. It resists physical attacks
well but is slower. A trusted execution environment, such as Arm TrustZone, separates two worlds on one core.
It is flexible and shares more hardware with the untrusted side.

**Related**
- [03 · Crypto services](03_crypto_services.md)
- [05 · Secure boot](05_secure_boot.md): the HSM often holds the reference for the check
- [Crypto stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md): jobs, queues and drivers
- [Computer architecture](../../../../../01_Hardware/01_Electronics/05_Computer-Architecture/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
