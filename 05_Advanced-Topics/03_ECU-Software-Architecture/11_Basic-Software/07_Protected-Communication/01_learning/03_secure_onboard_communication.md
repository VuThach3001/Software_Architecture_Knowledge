---
id: ecu-bsw-protected-communication-n-03-secure-onboard-communication
title: Secure onboard communication
kind: concept
packages: [NeoSecServices, NeoConf, configuration_output, build_framework_state]
sources:
  spec:
    - { release: R19-11, document: SWS_SecureOnboardCommunication, section: "5.1, 5.2, 5.3, 7.2, 7.4, 7.5, 7.7, 8.5" }
  code:
    - { package: NeoSecServices, path: "NeoSecServices/SecOC" }
    - { package: NeoConf, path: "NeoConf/NeoSecServices/SecOC/SecOC_Cfg_SchM.h" }
    - { package: configuration_output, path: "_neoout/SecOC.c" }
    - { package: configuration_output, path: "_neoout/SecOC_PduRIF.c" }
    - { package: configuration_output, path: "_neoout/SecOC_Prv_PduRIF.c" }
    - { package: configuration_output, path: "_neoout/SecOC_Prv_PduRIF.h" }
    - { package: configuration_output, path: "_neoout/SecOC_Prv.c" }
    - { package: configuration_output, path: "_neoout/SecOC_Prv_CryptIF.c" }
    - { package: configuration_output, path: "_neoout/SecOC_Prv_FreshIF.c" }
    - { package: build_framework_state, path: ".buildframework/default/actionLogging" }
status: reviewed
---

# Cornell Notes

## Topic: Secure onboard communication

### Cue Column
- Which files would change if the crypto interface changed?
- Which modules get configuration values from the SecOC forwarder?
- What must the project supply before SecOC can be built?
- Which parts of the work run in the caller's context, and which in the main function?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  P["PDU Router"] -->|"calls in"| A["SecOC_PduRIF<br/>functions for the router"]
  A --> B["SecOC_Prv<br/>buffers, states, message layout"]
  A --> O
  M["SecOC<br/>init and main functions"] --> B
  M --> C["SecOC_Prv_CryptIF"]
  B --> F["SecOC_Prv_FreshIF"]
  B --> O["SecOC_Prv_PduRIF<br/>copy-in, calls to the router"]
  C --> K["Csm"]
  F --> V["Freshness manager"]
  O --> P
  classDef svc fill:#e6d9ff,color:#302448
  classDef out fill:#e0e0e0,color:#222222
  class A,B,M,C,F,O svc
  class P,K,V out
```
*The router, the crypto stack and the freshness manager each have their own small interface file.*

SecOC adds a message authentication code and a freshness value to selected messages and checks them on
reception. It sits next to the PDU Router, so COM and the bus modules need no change. The security idea, the
message layout and the steps of both directions are explained in
[Crypto stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md).

This note shows how the module is built. It describes structure and call flow only. **It makes no statement about
what a particular build enables**, protects or accepts.

#### 2. In the Reference Package

##### Package tour

`NeoSecServices/SecOC` contains the manifest `SecOC.neobam`, the parameter definition, scripts, rules and
templates. Like the E2E modules, it contains no ready C source file.

| Files | Role |
|---|---|
| `SecOC_Forward_Validator.chk`, `SecOC_Validator.chk` | Rules before and after forwarding |
| `SecOC_Forwarder.ext` | Creates configuration values, also in other modules |
| `SecOC_Generator.oaw` | Expands 23 templates for headers, C files and two descriptions |
| `SecOC_Cfg_SchM.h_tpl` | Start version of a header that the project must complete |
| `Rte_SecOC.h_tpl`, `Rte_SecOC_Type.h_tpl` | Samples of the headers that the RTE generator writes for SecOC |

##### What the generated C files do

| File in `_neoout` | Role | Talks to |
|---|---|---|
| `SecOC.c` | Init, de-init, one main function per direction | The internal files |
| `SecOC_PduRIF.c` | Functions that the PDU Router calls | PDU Router, incoming |
| `SecOC_Prv_PduRIF.c`, `.h` | Copy-in work and calls back to the router | PDU Router, outgoing |
| `SecOC_Prv.c` | Buffers, queues, states, building and splitting of messages | The interface files, RTE |
| `SecOC_Prv_CryptIF.c` | Generate, verify and cancel | Csm |
| `SecOC_Prv_FreshIF.c` | Get freshness for sending or receiving, confirm sending | Freshness manager |
| `SecOC_Prv_Utilities.c` | Copy bytes and bits | nobody |
| `SecOC_Prv_Cfg.c`, `SecOC_Prv_PbCfg.c` | Configuration tables | nobody |

The interface files are thin. `SecOC_Prv_CryptIF.c` has three functions, and each one calls exactly one
Csm service. So a change of the crypto interface stays mostly in one place. The bit copy
function is needed because freshness and authenticator fields do not have to start at a byte border.

##### The forwarder configures the crypto stack

An engineer describes a secured message in SecOC. The crypto stack needs its own entries for it.
The forwarder creates the missing ones:

```mermaid
flowchart LR
  S["SecOC<br/>secured messages"] --> F["SecOC forwarder"]
  F --> H["SecOC<br/>PDU handles, job references"]
  F --> C["Csm<br/>jobs, keys, primitives,<br/>callbacks for async jobs"]
  F --> I["CryIf<br/>keys"]
  F --> D["Crypto driver<br/>keys, key types,<br/>key elements"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef cfg fill:#fff3b0,color:#3a3000
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class S,H,C svc
  class F cfg
  class I ecu
  class D mcal
```
*One description in SecOC becomes entries in four modules. This keeps the references consistent.*

If a job reference exists already, the forwarder keeps it. So a project can set a special case by
hand and leave the rest to the tool.

The manifest has four steps. The action logs show their order: check the input, forward, validate, generate.
The validator reads the result across module borders. Among its inputs are the router's paths and the jobs and
queues of Csm. A secured message that no routing path reaches is a configuration error, not a run-time surprise.

##### What the project must add

1. **Exclusive areas.** An exclusive area protects shared data while one task uses it.
   `SecOC_Cfg_SchM.h` declares seven pairs of enter and exit functions for the shared buffers and states. The delivered template stops the compiler with an error until the project has
   completed it. The project's version is in `NeoConf/NeoSecServices/SecOC`.
2. **Freshness functions.** `SecOC.h` only declares them. Another component must define them, or the link fails.
3. **Scheduling.** The integrator places the two main functions in OS tasks.
4. **Routing.** The PDU Router needs two paths per secured message: one to SecOC and one from SecOC.

| Point | R19-11 | This package |
|---|---|---|
| Interface to the router | SecOC offers the functions of a lower and an upper layer | The same, collected in `SecOC_PduRIF.c` |
| Content of the freshness callouts | Mostly hand-written code | A component outside `NeoSecServices` |
| Instances of SecOC | One, no multiple instantiation | One set of generated files |

#### 3. Worked Example

Follow one invented message, *MsgA*, through the files. Each arrow is a function call that you can find
with a text search.

**Sending**

| Step | Runs in | File | What happens |
|---|---|---|---|
| 1 | Router's call | `SecOC_PduRIF.c` | `SecOC_IfTransmit` passes the request on |
| 2 | Router's call | `SecOC_Prv_PduRIF.c` | Copies the data into a buffer and returns |
| 3 | Transmit main function | `SecOC.c` | Finds the waiting message and starts its state machine |
| 4 | Transmit main function | `SecOC_Prv.c` → `SecOC_Prv_FreshIF.c` | Gets the freshness value and builds the input data |
| 5 | Transmit main function | `SecOC_Prv_CryptIF.c` | Calls `Csm_MacGenerate` |
| 6 | Transmit main function | `SecOC_Prv.c` → `SecOC_Prv_PduRIF.h` | Assembles the secured message and calls `PduR_SecOCTransmit` |
| 7 | Confirmation from the bus | `SecOC_PduRIF.c` → `SecOC_Prv_PduRIF.c` | Reports the result to the router with `PduR_SecOCIfTxConfirmation` |

Step 5 leads to step 6 in the same call when the Csm job is synchronous. With an asynchronous job, a later main
function call continues.

**Receiving**

| Step | Runs in | File | What happens |
|---|---|---|---|
| 1 | Router's call | `SecOC_PduRIF.c` → `SecOC_Prv_PduRIF.c` | `SecOC_RxIndication` reserves an entry and copies the message |
| 2 | Receive main function | `SecOC.c` → `SecOC_Prv.c` | Splits the message and gets the freshness value |
| 3 | Receive main function | `SecOC_Prv_CryptIF.c` | Calls `Csm_MacVerify` |
| 4 | Receive main function | `SecOC_Prv.c` → `SecOC_Prv_PduRIF.h` | Evaluates the result. After success it calls `PduR_SecOCIfRxIndication` |

**How long does it take?** Assume an invented period of 10 ms for the transmit main function. The request arrives
3 ms after the last call. It waits 10 − 3 = **7 ms** until step 3. In the worst case it waits almost the full 10 ms.
A receiver with the same period can add up to 10 ms more. Include both waits when you choose a message timeout.

#### 4. Elsewhere

- **SecOC as delivered source code:** some suppliers ship fixed C files and generate only the tables. Then a code
  review stays valid for every project, but unused features remain in the source.
- **MACsec on Ethernet:** the network hardware protects every frame between two neighbours. No main function
  adds a delay, but the protection ends at each switch.
- **Protection in the application:** a component can call Csm itself. This works without SecOC, but every
  component must then solve freshness and message layout on its own.

**Related**
- [02 · E2E transformer and wrapper](02_e2e_transformer_and_wrapper.md)
- [Security](../../14_Security/README.md)
- [COM services](../../04_Com-Services/README.md) for the PDU Router
- [Forwarding values between modules](../../../03_Configuration-Process/01_learning/05_forwarding_values_between_modules.md)
- [Crypto stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
