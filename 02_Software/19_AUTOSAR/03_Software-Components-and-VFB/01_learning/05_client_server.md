---
id: ar-software-components-and-vfb-n-05-client-server
title: Client–server communication
kind: concept
packages: [NeoESC, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: EXP_VFB, section: "4.2, 4.4, 4.4.1, 4.4.2, 4.4.3, 4.4.4" }
    - { release: R19-11, document: TPS_SoftwareComponentTemplate, section: "4.2.3, 4.2.3.1, 4.2.3.2, 4.5.2, 7.5.2.1, 7.5.2.2" }
  code:
    - { package: NeoESC, path: "NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/includes/rtegen/Rte_neoesc_stack.h" }
status: draft
---

# Cornell Notes

## Topic: Client–server communication

### Cue Column
- Who provides an operation and who initiates it?
- How do argument directions affect a request?
- Where does the model choose synchronous or asynchronous execution?
- How could a retry after a timeout apply one change twice?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
  participant C as Display controls
  participant V as Virtual functional bus
  participant S as Brightness service
  C->>V: Set level to 60 percent
  V->>S: Invoke SetLevel
  alt Valid setting
    S-->>V: Applied level
    V-->>C: Success and output
  else Unsupported setting
    S-->>V: Range error
    V-->>C: Application error
  end
  Note over C,S: A missing reply can leave the actual level uncertain
```
*The client initiates the request through its required port. The provider implements the operation and can return a result or a defined application error.*

A display control needs to set the panel brightness and learn whether the panel accepted the request.
Publishing a desired percentage tells other components what the control wants. A **client-server
operation** also tells the control how to make a request and what response to expect for that invocation.

The component offering the operation is the server. It provides the interface through a P-port. The
component that needs the operation is the client. It uses an R-port to initiate the call. The first arrow
in a request therefore goes from the requiring side toward the providing side. A reply takes the opposite
path.

##### Read the operation contract

A `ClientServerInterface` owns one or more `ClientServerOperation` declarations. An operation has an
ordered list of arguments. Each `ArgumentDataPrototype` carries a type and a direction. The client and
server must interpret both the order and the direction consistently.

| Direction | Client supplies | Server supplies on success |
|---|---|---|
| `IN` | The input value | No result for this argument |
| `OUT` | No initial value for this argument | The result value |
| `INOUT` | A starting value | The resulting value |

For an illustrative `SetLevel` operation, give `RequestedPercent` the direction `IN` and `AppliedPercent`
the direction `OUT`. A panel supporting only certain steps can report the level it actually applied. If
the operation instead revises a single requested value in place, an `INOUT` argument can express that
contract. The argument direction describes which values must travel each way, independently of how a
compiler passes them in C.

The interface can also declare application errors. An operation references the errors that apply to it. A
range error could belong to `SetLevel` even if a second operation, `GetLevel`, has no such error. Listing
the setter first in the interface imposes no rule that it must execute before the getter.

##### Find the call and its implementation

The client's internal behavior describes a call point under a runnable. Follow its operation reference to
the required port and the target operation. A `SynchronousServerCallPoint` means the caller waits for the
response or an error before continuing. Include that wait when estimating how long the client can take to
finish.

An `AsynchronousServerCallPoint` allows the client to continue after initiating the request. When the
client needs a result, trace the associated result point. An `AsynchronousServerCallReturnsEvent` can
notify a runnable of completion. Check which runnable handles the result before assuming the initiating
function already has the output.

On the server side, follow the provided port and operation to an `OperationInvokedEvent`. Its runnable
reference identifies the executable behavior that handles the invocation. This completes the path from
the request in the client model to the implementation in the server model.

##### Check contention and failure

Several clients can share one server. Each request must resolve to a single handler for that operation,
and its result must return to the correct client. Review the operation's `ServerComSpec` when requests
can overlap. A call queue length of one means that a request arriving while the server is already
processing an earlier request is rejected. It gives the caller no extra waiting slot.

| Client observation | What it establishes |
|---|---|
| Successful response | The client has the defined output values |
| Application error | The server reports a condition defined for the operation |
| Infrastructure error | The communication mechanism could not complete the exchange normally |

A timeout deserves particular care. The request might have failed to reach the server, or the response
might have been lost after the server changed state. The client can observe the same failure in both
cases. Decide how to recover using the operation's effect on the server.

#### 2. In the Reference Package

In the reference package, `NeoESC/NeoESC_Stack/neoesc_stack_SWCD.arxml` contains six synchronous call
points, each with a variation point. Each operation reference selects a required port and an operation.
The same description contains eight operation invocation events on the providing side. These counts
describe the source model. In the inspected `Rte_neoesc_stack.h`, three `Rte_Call` macros match three of
the modeled client port and operation pairs. Count client calls separately from server events when
reviewing a component that plays both roles.

#### 3. Worked Example

Suppose a panel starts at 40 percent. A client requests `IncreaseBy` with an input of ten percentage
points. The server applies the change, but its response is lost. If the client repeats the same request
and it succeeds, the panel reaches 60 percent. The user intended 50 percent.

Consider a different operation, `SetLevel`, with a target of 50 percent. Assume no other writer and no
additional side effects. Applying that request twice leaves the panel at 50 percent. An operation that
has the same effect on state after one or several identical applications is called **idempotent**. This
property makes a retry easier to reason about. Another recovery option is to read back the current
setting before deciding whether another change is needed.

#### 4. Elsewhere

A local function can offer a similar interface through typed arguments and a return status. In a
distributed system, add a test that deliberately loses the response after the state changes. It exercises
a case that a test returning an error before the call begins would miss.

**Related**
- [03 · Ports and interfaces](03_ports_and_interfaces.md)
- [09 · Runnables and events](09_runnables_and_events.md)
- [RTE · RTE API](../../04_RTE/01_learning/02_rte_api.md)
- [Reference package · Generated RTE files](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/01_learning/04_generated_rte_files.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
