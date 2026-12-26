---
id: ecu-bsw-libraries-n-07-signal-quality
title: Signal quality
kind: concept
packages: [NeoSigQly, NeoSrvPT, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.3.1.8, 5.6.7, 5.6.22" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "4.2" }
  code:
    - { package: NeoSigQly, path: "NeoSigQly/NeoSigQly_Srv/neosigqly_srv_inl.h" }
    - { package: NeoSigQly, path: "NeoSigQly/NeoSigQly_Srv/neosigqly_srv_pub.h" }
    - { package: NeoSigQly, path: "NeoSigQly/NeoSigQly_GlbDefn/neosigqly_glbdefn_neoparvar.xml" }
    - { package: NeoSigQly, path: "NeoSigQly/NeoSigQly_GlbDefn_Ar" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/data/neosigqly_srv_dat.h" }
status: reviewed
---

# Cornell Notes

## Topic: Signal quality

### Cue Column
- Why is a value alone not enough?
- What do the seven quality states mean?
- Why is a state stored as a number but passed as a mask?
- Who decides whether a replaced value is good enough?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  S["Source<br/>value"] --> P["Provider"]
  P --> V["Value message"]
  P --> Q["Quality message"]
  V --> A["Receiver A<br/>accepts OK only"]
  Q --> A
  V --> B["Receiver B<br/>accepts OK or MODEL"]
  Q --> B
  classDef app fill:#cfe8ff,color:#152f43
  classDef data fill:#d9f2d9,color:#193c2c
  class S,P,A,B app
  class V,Q data
```
*The provider reports how the value was made. Each receiver decides for itself whether that is good enough.*

A temperature of 90 °C looks the same whether a sensor measured it, a model calculated it, or a fixed replacement stands in for a broken
sensor. For a display all three may be fine. For a control function that needs precision, only the measured value may be.

So a signal needs a second piece of information: its **signal quality**. It says how the value was made, not whether the number is plausible.

There are two ways to use it. The provider could decide "valid" or "invalid" for everybody. Or it reports the origin, and every receiver decides.
This library uses the second way.

#### 2. In the Reference Package

`NeoSigQly` is very small: three inline functions, a type and a list of states. It has no C file, so it leaves no function of its own in the image.

##### The states

| Number | State | Meaning |
|---|---|---|
| 0 | `NOTCALC` | Not calculated |
| 1 | `INIT` | Start value |
| 2 | `OK` | Normal value |
| 3 | `MODEL` | Calculated by a model |
| 4 | `REPLACEMENT` | Replacement value |
| 5 | `FROZEN` | Last value is held |
| 6 | `INVALID` | Not usable |

The numbers 7 to 15 are reserved. (The meanings follow from the names. The package gives no longer definition here.)

The quality is a `uint8` in a message of its own. By convention its name is the name of the signal with the suffix `_Sq`.

##### Number and mask

The library uses two forms of the same state:

- **Number** 0 to 6 in the message. It is small and easy to read in the calibration tool, which shows the state as text.
- **Mask** with one bit per state: `INIT` is 2, `OK` is 4, `MODEL` is 8, `INVALID` is 64. The constants in the code are masks.

The mask is useful because several states fit into one 16-bit number. "Accept `OK` or `MODEL`" is 4 + 8 = 12.

##### Three functions

| Function | Input | What it does |
|---|---|---|
| Set | Target, one mask | Turns the mask into the bit number and stores it. A mask with no bit or several bits stores `INVALID` |
| Get permission | Quality number, mask of accepted states | Returns true if the bit of this quality is set in the mask |
| Copy | Target, quality number | Passes the quality on unchanged |

Set finds the bit number without a loop: it counts the leading zeros of the 32-bit word and calculates 31 minus this count. Most processors have an
instruction for that.

The accepted states of a receiver can be a calibration parameter. Then engineers can change the mask without a new program.

A text search finds 188 uses in 47 compiled C files: 93 set, 76 get permission, 19 copy. Both hand-written and generated code use it.

##### Propagation

A function that calculates a new signal from others must also provide a quality. The library does not do this automatically. The developer selects a rule:

- **Copy** the quality when the output depends on one input.
- **Set** a new quality when the origin changes. An output made by a model is `MODEL`, even if all inputs are `OK`.
- **Take the worst** when several inputs count. The numbers are no strict ranking, so a rule must say what "worst" means.

##### Standard and package

AUTOSAR has no signal quality library, but the RTE can carry a status:

| Topic | RTE | `NeoSigQly` |
|---|---|---|
| Form | Status code of the read call | Own message beside the signal |
| Provider says | Valid or invalidated | One of seven states |
| Set by | `Rte_Invalidate` | The set function |
| Read by | `Rte_Read` result or `Rte_IStatus` | The get permission function |
| Replacement | The RTE can use the initial value or another source | The provider writes the replacement and reports it |

The package also describes the states for AUTOSAR components, as a conversion method with a text table. It has the same numbers, but not all names are the
same: number 0 is called `UNDEFINED` and number 2 `VALID`. Numbers 1 and 3 are marked as not used.

#### 3. Worked Example

An invented temperature signal has one provider and two receivers.

| Receiver | Accepts | Mask |
|---|---|---|
| Display | `OK`, `MODEL`, `REPLACEMENT`, `FROZEN` | 4 + 8 + 16 + 32 = 60 |
| Control function | `OK` only | 4 |

**Step 1: the sensor works.** The provider calls set with the mask 4. In binary this is `100`. A 32-bit word with this value has 29 leading zeros.
31 − 29 = 2, so the message holds **2**.

**Step 2: both receivers ask.** They shift their mask right by 2 and look at the last bit.
- Display: 60 >> 2 = 15. The last bit is 1: accepted.
- Control: 4 >> 2 = 1. The last bit is 1: accepted.

**Step 3: the sensor fails.** The provider uses a model and calls set with 8. The word has 28 leading zeros, so the message holds **3**.
- Display: 60 >> 3 = 7. The last bit is 1: accepted.
- Control: 4 >> 3 = 0. The last bit is 0: not accepted. The function uses its own fallback.

**Step 4: a programming error.** Somebody calls set with 4 + 8 = 12. Two bits are set, so the message holds **6**, `INVALID`. Both receivers
refuse the value: 60 >> 6 = 0 and 4 >> 6 = 0.

An unclear quality is treated like a bad one. This is the cautious choice.

#### 4. Elsewhere

- **OPC UA**, used in factories, sends a status code with every value. Its main classes are good, uncertain and bad.
- **CAN messages** often reserve the highest raw values for "error" and "not available". This saves a second signal but allows only a few states.
- **A structure with value and quality** keeps both together. Two separate messages can be read at different moments, so they need care.

Pitfalls:
- Do not compare the message with a constant of the library. The message holds a number, the constant is a mask.
- `OK` describes the origin. A plausibility check is still needed.

**Related**
- [Message-based data exchange](../../../10_RTE-and-Legacy-Processes/01_learning/07_message_based_data_exchange.md)
- [Platform service library](03_platform_service_library.md)
- [Safety](../../13_Safety/README.md)

### Summary Section

<!-- Written by me, from memory, after practising. -->
