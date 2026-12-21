---
id: ar-rte-n-02-rte-api
title: RTE API
kind: concept
packages: [Rte, NeoESC, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SRS_RTE, section: "4.1.7, 4.1.10, 4.1.11" }
    - { release: R19-11, document: SWS_RTE, section: "5.2.2, 5.2.3, 5.2.6, 5.3.3, 5.5.1, 5.6.4, 5.6.5, 5.6.10, 5.6.11, 5.6.12, 5.6.13, 5.6.14, 5.6.18, 5.6.19" }
  code:
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack.c" }
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack_inf.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_neoesc_stack.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/Rte.c" }
status: reviewed
---

# Cornell Notes

## Topic: RTE API

### Cue Column
- How do you read the parts of an RTE API name?
- Which operations sample a value and which consume an event?
- Where does the data appear when you call `Rte_Read` or `Rte_DRead`?
- How would you trace an API that has no function of the same name?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["What does the runnable need?"] --> B["Sample a value"]
  A --> C["Consume queued events"]
  A --> D["Request an operation"]
  B --> E["Explicit · Rte_Read or Rte_DRead"]
  B --> F["Implicit · Rte_IRead"]
  C --> G["Rte_Receive"]
  D --> H["Rte_Call"]
  H -->|asynchronous result point| I["Rte_Result"]
  classDef app fill:#cfe8ff
  classDef rte fill:#ffe4b3
  class A,B,C,D app
  class E,F,G,H,I rte
```
*A temperature sample, a button press and a request to reset a counter need different contracts. Start with the information the caller expects back.*

A developer wants to check the current speed twice. A second developer needs to process two separate
button presses. The same read operation would be a poor fit for both. Reading the latest speed twice can
legitimately produce the same value. Receiving the first queued press consumes one event, leaving the
next press for a subsequent receive.

The runtime environment (RTE) provides an application programming interface (API) tailored to the
software component. Its generated application header, typically `Rte_<ComponentType>.h`, describes the
operations available to the component. It can also restrict the visible API to a particular runnable.
Start there when checking whether a call is available.

##### Read a direct API name

Consider the illustrative name `Rte_Read_Motion_Speed`. The verb selects an explicit read, `Motion`
identifies a port on the calling component and `Speed` names the data element. The sender can have a
different name for its own port. The reader needs to know its local contract to compile. It can leave the
identity of the connected sender to integration.

In `Rte_IRead_CheckLimit_Motion_Speed`, the extra name identifies the runnable `CheckLimit`. That context
matters because implicit access supplies the input associated with one execution of that runnable. A
neighboring runnable cannot borrow that accessor simply because it uses the same port.

| Intended exchange | Producer or client | Consumer or result |
|---|---|---|
| Latest value, explicit access | `Rte_Write` | `Rte_Read` or `Rte_DRead` |
| Latest value, implicit access | `Rte_IWrite` | `Rte_IRead` |
| Queued event | `Rte_Send` | `Rte_Receive` |
| Synchronous operation | `Rte_Call` | Outputs available on successful return |
| Asynchronous operation with a result point | `Rte_Call` | `Rte_Result` for the pending result |

The rows show common pairings. Each endpoint has its own access description. To check a receiver, inspect
the access declared for its runnable even if the sender source is available.

##### Identify what the return value means

For a simple scalar input, `Rte_Read` takes an output argument for the sample and returns a status. The
address supplied by the caller tells the API where to put the sample. With `Rte_DRead` the application
obtains the data through the return value. The component description determines which form is provided.
Swapping the two names in C would change the meaning of the assignment.

For APIs that return `Std_ReturnType`, a zero status indicates success. A zero speed, by contrast, can be
a valid sample from a stationary vehicle. Read the signature before deciding what a zero in a trace
represents.

Consider a nonblocking `Rte_Receive` on an empty queue. The status `RTE_E_NO_DATA` means there is no
event to process. The output argument still occupies memory and could hold the previous event. Processing
that memory without checking the status could make one press look like two.

For an asynchronous request, check what the first return actually confirms. Starting the operation
successfully leaves the result outstanding. If the operation supplies a measured value through an output
parameter, the client gets that output at the result point. An application that displays the previous
value immediately after starting a new request can easily mislabel an old measurement as current.

A client can encounter an infrastructure problem, such as a failure to reach a service, or an application
error reported by the server. An operation that rejects an out-of-range setting has communicated a
meaningful result. Retrying it as though the request never arrived may repeat the same rejection. Inspect
the errors defined for the operation and the statuses supported by the generated API.

##### Resolve the name the compiler sees

SRS_RTE requirement `SRS_Rte_00051` separates the name a component author uses from the names needed by
the integrated implementation. The generator can map a call through a macro or provide a C function. A
search for a function definition with exactly the spelling used by the component may therefore come up
empty.

The optional indirect API solves a different problem. It lets code select a port through a handle. A
component with several compatible input ports can iterate over their handles. A direct API call names a
particular port in the source. It can still expand through a macro. Check how the port is selected before
drawing conclusions from the implementation.

#### 2. In the Reference Package

In the reference package, follow `NeoESC/NeoESC_Stack/neoesc_stack.c` through `neoesc_stack_inf.h` to the
generated `Rte_neoesc_stack.h`. The header defines two `Rte_DRead` macros and three `Rte_Call` macros
that map shorter names to component-specific names. All five expanded names appear in `Rte.c`. Following
the expanded name connects a source-level call to its generated target. The header establishes the
mapping for this build. A count of macros alone says nothing about how many calls execute in one cycle.

#### 3. Worked Example

A dashboard receives two queued button presses. Its runnable polls the queue three times without
blocking. Assume no new events arrive and communication is healthy. The first two receives each deliver
one press. The third returns `RTE_E_NO_DATA`. The dashboard should apply two changes.

Now replace those inputs with a single latest-value setting and poll it three times. If that setting
remains unchanged, three valid reads can all deliver the same setting. Counting reads to infer how many
times the user changed it would give an unreliable result.

#### 4. Elsewhere

A hand-written C interface might expose a getter, a queue and a function pointer for a service. The same
review questions apply. Does the operation consume anything? Where does the result appear? What does the
caller do when a result is unavailable? A generated RTE supplies those answers through the component
model and the corresponding header.

**Related**
- [03 · Implicit and explicit communication](03_implicit_and_explicit_communication.md)
- [08 · Measurement and calibration support](08_measurement_and_calibration_support.md)
- [Reference package · Generated RTE files](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/04_generated_rte_files.md)
- [Reference package · Native component vs legacy process](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/10_native_component_vs_legacy_process.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
