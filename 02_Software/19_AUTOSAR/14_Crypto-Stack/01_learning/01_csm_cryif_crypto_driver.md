---
id: ar-crypto-stack-n-01-csm-cryif-crypto-driver
title: Csm, CryIf and the crypto driver
kind: concept
packages: [NeoSecServices, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_CryptoServiceManager, section: "7.2, 7.2.1, 7.2.1.2, 7.2.1.3, 7.2.2.2.1, 7.2.2.2.2, 7.2.2.3, 8.2.7, 8.3.11, 8.3.12" }
    - { release: R19-11, document: SWS_CryptoInterface, section: "1, 8.3.2, 8.4.1, 10.1.4" }
    - { release: R19-11, document: SWS_CryptoDriver, section: "7.2.1, 7.2.2.1, 7.2.2.2, 7.2.3.1, 7.2.4" }
  code:
    - { package: configuration_output, path: "_neoout/Csm_MAC.c" }
    - { package: configuration_output, path: "_neoout/Csm_Prv.c" }
    - { package: configuration_output, path: "_neoout/Csm.c" }
    - { package: configuration_output, path: "_neoout/CryIf_JobProcessing.c" }
    - { package: configuration_output, path: "_neoout/CryIf_Prv.c" }
    - { package: configuration_output, path: "_neoout/neo_CryptoHSM.c" }
    - { package: configuration_output, path: "_neoout/neo_CryptoHSM_ProcessJob.c" }
    - { package: configuration_output, path: "_neoout/neo_CryptoHSM_Prv.c" }
status: reviewed
---

# Cornell Notes

## Topic: Csm, CryIf and the crypto driver

### Cue Column
- What does a caller pass to Csm: an algorithm, a key or a job?
- Which jobs may wait in a queue, and which are refused at once?
- Why can a job with the highest priority still get `CRYPTO_E_BUSY`?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["Caller · SecOC, KeyM or an SWC through the RTE"] -->|"job id and data"| C["Csm · job, priority, queue"]
  C -->|"channel"| I["CryIf · which driver object?"]
  I --> D1["Crypto driver 1 · driver objects"]
  I --> D2["Crypto driver 2 · driver objects"]
  D1 --> H["Hardware security module"]
  D2 --> L["Software crypto library"]
  classDef app fill:#cfe8ff,color:#17324d
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class A app
  class C svc
  class I ecu
  class D1,D2 mcal
```
*The caller names a job. Configuration decides which queue, driver and key serve it.*

Three modules separate three questions:

| Module | Question it answers | What it does not know |
|---|---|---|
| Crypto Service Manager (Csm) | What should be computed, and how urgent is it? | Whether hardware or software does the work |
| Crypto Interface (CryIf) | Which driver object is behind this channel? | What the result is used for |
| Crypto driver | How is it computed, and where is the key material? | Who asked |

##### Words to keep apart

- A **primitive** is a configured operation, for example "generate a MAC with this algorithm".
- A **job** is an instance of a primitive together with a key and a priority. The caller uses its
  id.
- A **driver object** is one independent worker in a crypto driver. It processes one job at a time.
- A **channel** is the path from one Csm queue through CryIf to one driver object.
- A **key** is a set of **key elements**, such as the key material or an initialization vector. Csm
  and CryIf pass key ids on. The driver holds the elements, their access rights and the valid state.

##### One job, up to three steps

A job runs in the steps START, UPDATE and FINISH. START sets the job up, UPDATE feeds data and can
be repeated, and FINISH produces the result. `CRYPTO_OPERATIONMODE_SINGLECALL` combines all three in
one call. After START the job is ACTIVE. The next steps of an active job skip the queue, because the
driver object is already reserved for it.

##### Synchronous or asynchronous

The processing type is part of the configuration, so the same function name can behave in two ways.

| | Synchronous job | Asynchronous job |
|---|---|---|
| When is the result ready? | When the function returns | When the callback arrives |
| What does `E_OK` mean? | The computation ran | The request was accepted |
| Who waits? | The calling task | Nobody, but the buffers must stay valid |
| If the path is busy | `CRYPTO_E_BUSY`, try again later | The job waits in the Csm queue |

For a verification, read two results: the return value says whether the job ran, and the verify
result says whether the MAC or signature matched.

A larger priority number means more urgent. If a queue is full, a new job gets `CRYPTO_E_BUSY`.
`Csm_MainFunction` moves waiting jobs to the driver. A crypto driver may have a queue of its own,
but the standard makes it optional.

#### 2. In the Reference Package

`NeoSecServices` contains generators for all these modules, so most of the readable code is in
`_neoout`. Two drivers exist: one in front of a hardware security module and one on top of a
software library. CryIf reaches both through tables of function pointers. If a driver does not offer
a service, its table entry points to a dummy function that returns `E_NOT_OK`.
This note describes how the module works. It makes no statement about what a particular build
enables.

Priority counts only in Csm. It keeps one first-in-first-out list per priority level. The software
driver has no queue. The hardware driver keeps a short waiting list of its own: several driver
objects can share one hardware session, and an accepted asynchronous job waits there until the
session is free. A synchronous job gets `CRYPTO_E_BUSY` in that case.

| Point | The standard says (R19-11) | This package does |
|---|---|---|
| Synchronous job while others wait | Refused if its priority is **lower** than the highest waiting one | Refused if it is lower **or equal** |
| Callback of an asynchronous job | Forwarded to the user only when the FINISH bit is set | Always forwarded. A streaming user gets one callback per step |
| Queue inside the driver | Optional | Only the hardware driver has one, per hardware session |
| Job states | IDLE and ACTIVE | Extra states for waiting and running jobs |

The first row matters to a user of synchronous jobs: "same priority" is not enough to pass a waiting
asynchronous job.

##### How the hardware driver finishes a job

Each driver object of the hardware driver is configured for exactly one service. A synchronous job
starts the hardware and waits for it inside the call. An asynchronous job only registers the
request. Two extra cyclic functions do the rest: the first starts registered jobs, and the second
polls for results and calls `CryIf_CallbackNotification`. The driver's normal main function has
other work.

So the callback of an asynchronous job comes from a cyclic poll, not from an interrupt. It arrives
up to one polling period after the hardware has finished.

#### 3. Worked Example

![Four stages show job A running, jobs B and C waiting, B starting at 10 ms and C starting at 20 ms](assets/01_csm_cryif_crypto_driver-job-queue.svg)
*Priority decides the order in the queue. The Csm main function decides when the queue moves.*

All values here are invented. One queue leads to one driver object. `Csm_MainFunction` runs every 10
ms. Every job takes 3 ms from the hand-over to its callback, so the polling delay is ignored here.
Jobs A, B and C are asynchronous.

| Time | Event | Result in this package |
|---|---|---|
| 0 ms | A arrives, priority 2 | The queue is empty and the object is idle. A starts. |
| 1 ms | B arrives, priority 5 | Nothing waits, so Csm asks the driver. It is busy. B is queued. |
| 2 ms | C arrives, priority 3 | B already waits. C is queued without asking the driver. |
| 3 ms | A finishes | Callback for A. The callback does not start B. |
| 10 ms | `Csm_MainFunction` | B goes first. C is offered next, the driver is busy, C stays. |
| 13 ms | B finishes | Callback for B, 12 ms after its request. |
| 20 ms | `Csm_MainFunction` | C starts and finishes at 23 ms, 21 ms after its request. |

C needed 3 ms of computing and 18 ms of waiting. A faster driver would hardly help. A shorter main
function period would. A second driver object would help too, if it does not share the busy hardware
session.

Now add synchronous job D with priority 5 at 5 ms. The driver object is idle, but B waits with the
same priority. Csm returns `CRYPTO_E_BUSY`. With priority 7, D passes the check and runs from 5 ms
to 8 ms. With priority 7 at 2 ms it would pass the check too, but the driver object still works on A
and returns `CRYPTO_E_BUSY`. Priority lets a job overtake waiting jobs. It never interrupts a
running one.

#### 4. Elsewhere

A small ECU can link a crypto library straight into the application. That saves three modules and
all queues. In return, every caller handles keys itself, and a change to hardware crypto touches
every caller. AUTOSAR Adaptive solves the same problem with the `ara::crypto` interface instead of
Csm and CryIf.

**Related**
- [02 · Secure onboard communication](02_secure_onboard_communication.md)
- [03 · Key manager](03_key_manager.md)
- [Main functions and init](../../05_BSW-General/01_learning/05_main_functions_and_init.md)
- [Reference package · Security](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/14_Security/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
