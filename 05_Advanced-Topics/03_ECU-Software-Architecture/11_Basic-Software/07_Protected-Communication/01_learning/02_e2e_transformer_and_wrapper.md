---
id: ecu-bsw-protected-communication-n-02-e2e-transformer-and-wrapper
title: E2E transformer and wrapper
kind: concept
packages: [NeoE2EServices, NeoComVeh, NeoConf, configuration_output, build_framework_state, binaries]
sources:
  spec:
    - { release: R19-11, document: SWS_E2ELibrary, section: "12, 12.1" }
    - { release: R19-11, document: SWS_E2ETransformer, section: "5, 7.3.1, 7.3.2" }
  code:
    - { package: NeoE2EServices, path: "NeoE2EServices/E2EXf" }
    - { package: NeoE2EServices, path: "NeoE2EServices/neo_E2EProtnWrpr" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_NetMtrx" }
    - { package: NeoConf, path: "NeoConf/NeoE2EServices" }
    - { package: configuration_output, path: "_neoout/neo_E2EWP_P02.c" }
    - { package: configuration_output, path: "_neoout/neo_E2EWP_P02.h" }
    - { package: configuration_output, path: "_neoout/neo_E2EWP_P02_Inl.h" }
    - { package: configuration_output, path: "_neoout/NeoComScl_NetMtrx_TxCallout.c" }
    - { package: build_framework_state, path: ".buildframework/default/actionLogging" }
    - { package: binaries, path: "_bin/neobuild/filegroup/interfaces/relocatable.map" }
status: draft
---

# Cornell Notes

## Topic: E2E transformer and wrapper

### Cue Column
- Why does the transformer have two validate steps?
- What does one configured message become in the wrapper's C code?
- Why does the wrapper's object file contain data but no functions?
- From where does the wrapper get its settings?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  subgraph X["Transformer: the RTE calls it"]
    A["Mapping of signals<br/>to transformers"] --> B["Forwarder<br/>fills E2EXf values"] --> C["E2EXf functions"]
  end
  subgraph W["Wrapper: glue code calls it"]
    D["Values per<br/>message"] --> E["Constants, states,<br/>inline functions"] --> F["Callout or<br/>monitor code"]
  end
  C --> L["E2E library"]
  F --> L
  classDef rte fill:#ffe4b3,color:#4a3208
  classDef svc fill:#e6d9ff,color:#302448
  classDef cfg fill:#e0e0e0,color:#222222
  class C rte
  class E,L svc
  class A,B,D,F cfg
```
*Two ways to reach the same library. They differ in who calls and in where the settings come from.*

The standard allows only one mechanism for a message. This package has wrapper entries for seventeen messages of
profile 2, and part 3 counts them.

The E2E library has no memory of its own. For every call, somebody must supply the configuration, the state and
the data. Two modules can do this:

- The **E2E transformer** (`E2EXf`) offers functions that the RTE calls. The standard defines it.
- A **wrapper** is a thin layer of glue code around the library. The standard describes the idea, but
  the wrapper is not part of the library.

[End-to-end protection](../../../../../02_Software/19_AUTOSAR/15_End-to-End-Protection/README.md) explains both
routes and the way of a message through this package. This note shows how the two modules are built.

#### 2. In the Reference Package

##### One chain of ten build steps

The four modules of `NeoE2EServices` announce ten steps in their build action manifests. Each step names its
neighbours, so together they form one line:

```mermaid
flowchart TB
  subgraph V["Check"]
    direction LR
    A["Crc<br/>validate"] --> B["E2EXf<br/>check before forward"] --> C["E2E<br/>validate"] --> D["Wrapper<br/>validate"]
  end
  subgraph G["Write"]
    direction LR
    E["Crc<br/>generate"] --> F["E2EXf<br/>forward"] --> H["E2E<br/>generate"] --> I["Wrapper<br/>generate"]
  end
  subgraph Z["Finish the transformer"]
    direction LR
    J["E2EXf<br/>validate"] --> K["E2EXf<br/>generate"]
  end
  V --> G --> Z
  classDef chk fill:#e0e0e0,color:#222222
  classDef svc fill:#e6d9ff,color:#302448
  classDef fwd fill:#fff3b0,color:#3a3000
  class A,B,C,D,J chk
  class E,H,I,K svc
  class F fwd
```
*Grey steps check, violet steps write code, and the yellow step writes configuration values.*

The start times in the action logs confirm this order. The transformer has two validate steps because its
values change on the way. The first one checks the input of the forwarder. The second one checks the result.

##### The transformer module

The project does not write the transformer's settings by hand. The forwarder `E2EXf_Forward.ext` creates them:

1. It finds the container of this transformer in the general transformer module `Xfrm`.
2. It goes through every mapping between a signal and a transformer. It uses a mapping only if the signal
   has end-to-end properties.
3. For each one it creates a container with the profile, header size, buffer mode and, for received
   signals, the state machine settings.
4. It writes the buffer size and a reference to the function back into `Xfrm`, so that other generators can find them.

Later, eight templates write the module. One of them writes a **generation report**, a text file with one
entry per transformer: function name, direction, buffer mode and profile.

##### The wrapper module

The folder `NeoE2EServices/neo_E2EProtnWrpr` holds one set of templates for all profiles. The generator
runs it once per profile and creates files only for profiles that have configuration containers.

| Generated file | Content |
|---|---|
| `neo_E2EWP.c`, `.h` | Version information and common includes |
| `neo_E2EWP_P02.c`, `.h` | Constants and state variables for profile 2 |
| `neo_E2EWP_P02_Inl.h` | Inline functions for profile 2 |
| `neo_E2EWP_P07…` | The same for profile 7, from two sample containers in `NeoConf` |

One container stands for one message. This is what it becomes:

| Generated item | Received message | Transmitted message |
|---|---|---|
| Configuration constant for the library | yes | yes |
| Constant with the position of the data | yes | yes |
| State variable | check state | protect state |
| Inline functions | init, "new data" note, read | init, write |

An inline function only fills in the arguments. In self-written form, the write function looks like this:

```c
static inline Std_ReturnType Wrapper_Write_MsgA(uint8 *data)
{
    return E2E_P02Protect(&MsgA_Config, &MsgA_State, &data[MsgA_OffsetBits / 8u]);
}
```

The callout in `_neoout/NeoComScl_NetMtrx_TxCallout.c` includes the wrapper's header and calls such functions. The
compiler copies their body into the callout. So the wrapper adds no call level at run time, and its object
file contains **no function at all**, only data.

##### Where the settings come from

The seventeen profile 2 containers are not in the project folder `NeoConf/NeoE2EServices`. They are in a values
file in `NeoComVeh/NeoComScl_NetMtrx`, next to the other data derived from the network description. This one
file sets values for several modules, among them the wrapper, the E2E library and the CRC library.
The build merges them with the project values.

| Question | Standard wrapper (R19-11, 12.1) | This package |
|---|---|---|
| Who owns the wrapper? | Each safety-related software component | One module for the whole ECU |
| What does it wrap? | `Rte_Read` and `Rte_Write` with the library | The library only |
| Which data does it get? | Data elements that it must serialise | Finished message bytes |

When you look for the origin of an E2E setting, search in the network data too, not only in the project folder.

#### 3. Worked Example

How much does the wrapper cost? The container count gives an estimate, and the map file confirms it.
There are 9 received and 8 transmitted messages.

| Item | Count × size | Bytes |
|---|---|---|
| Configuration constants | 17 × 24 | 408 |
| Position constants | 17 × 2 | 34 |
| **Flash data** | | **442** |
| Check states | 9 × 16 | 144 |
| Protect states | 8 × 1 | 8 |
| **RAM** | | **152** |

**Why 24 bytes?** The configuration structure of profile 2 holds 16 one-byte data IDs, two 16-bit
values and three single bytes. That is 16 + 4 + 3 = 23 bytes. One padding byte keeps the 16-bit
values aligned.

**How many functions?** 9 × 3 + 8 × 2 = **43** inline functions. The map lists none of them as a separate
symbol, because inline code becomes part of the calling function.

**What does one more received message cost?** 24 + 2 = 26 bytes of flash data and 16 bytes of RAM, plus
the code in its callers. The library itself does not grow.

#### 4. Elsewhere

- **Transformer only:** the RTE calls the transformer directly. No glue code is needed, but the RTE and
  its configuration become part of the safety argument.
- **Hand-written wrapper:** small projects write the calls by hand. Seventeen near-identical blocks are
  easy to get wrong, which is the reason to generate them.
- **Inline or normal function:** a normal wrapper function saves flash if many places call it. With one caller
  each, inlining saves the call and needs no second copy.

**Related**
- [01 · CRC and E2E services](01_crc_and_e2e_services.md)
- [Build action manifests](../../../03_Configuration-Process/01_learning/03_build_action_manifests.md)
- [Forwarding values between modules](../../../03_Configuration-Process/01_learning/05_forwarding_values_between_modules.md)
- [COM services](../../04_Com-Services/README.md)
- [End-to-end protection](../../../../../02_Software/19_AUTOSAR/15_End-to-End-Protection/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
