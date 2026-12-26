---
id: ar-communication-stack-n-09-ipdu-multiplexer-and-large-data-com
title: I-PDU multiplexer and Large Data COM
kind: concept
packages: [configuration_output, NeoComServices]
sources:
  spec:
    - { release: R19-11, document: SWS_IPDUMultiplexer, section: "7.2.1, 7.2.2, 7.2.4, 7.2.5, 7.3.1, 7.3.2" }
    - { release: R19-11, document: SWS_LargeDataCOM, section: "1, 7.3, 7.4, 7.5, 8.4.3, 8.4.4, 8.4.5" }
  code:
    - { package: configuration_output, path: "_neoout/IpduM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/IpduM_PBcfg.c" }
    - { package: NeoComServices, path: "NeoComServices/IpduM/IpduM_RxIndication.c" }
    - { package: configuration_output, path: "_neoout/LdCom_Model_Export.arxml" }
    - { package: NeoComServices, path: "NeoComServices/LdCom/LdCom_Transmit.c" }
    - { package: NeoComServices, path: "NeoComServices/LdCom/LdCom_Receive.c" }
status: reviewed
---

# Cornell Notes

## Topic: I-PDU multiplexer and Large Data COM

### Cue Column
- Which bits select a dynamic layout?
- How does a receiver find the next PDU in a container?
- Who supplies data to a transport protocol transfer?
- Which configuration proves whether container handling is enabled?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["What must the route carry?"]
  A --> B["One of several layouts"]
  A --> C["Several I-PDUs together"]
  A --> D["One large or variable-length value"]
  B --> M["IpduM · selector chooses the dynamic part"]
  C --> N["IpduM · container holds several entries"]
  D --> L["LdCom · RTE access via PduR"]
  classDef svc fill:#e6d9ff,color:#302448
  class M,N,L svc
```
*Start with the meaning of the payload. A selector chooses an interpretation, a container groups entries and Large Data COM gives the RTE a route for a value.*

A sensor sends either a temperature report or a pressure report in the same eight bytes. A second device
groups several short reports into one transmission. A third produces a single long sample array on
demand. A bus trace might show the same number of frames for all three transfers. What information lets
the receiver reconstruct the right objects?

##### Select one layout

The I-PDU Multiplexer (IpduM) can combine a static part with one of several dynamic parts of an
interaction layer protocol data unit (I-PDU). The static part can carry information common to all
layouts. A selector field inside the dynamic part identifies the interpretation of the remaining dynamic
data. In R19-11 the selector occupies between one and sixteen contiguous bits. Its position and size come
from configuration.

For the sensor, reserve byte zero for a common status and byte one for the selector. Let selector 1 mean
temperature and 2 mean pressure. Bytes two through seven then have six bytes of space for either report.
A decoder that always applies the temperature scale might produce plausible numbers on pressure frames.
Check the selector before interpreting a value.

On the sending side, COM handles a separate I-PDU for each dynamic layout and another for the static part
when present. The dynamic input must already contain the appropriate selector. Under `SWS_IpduM_00098`,
IpduM leaves setting that field to its input. If the wrong layout arrives, check the selected input and
its selector bits together.

The transmission trigger determines which update initiates a send. For example, a dynamic update can
trigger transmission using the latest stored static part. Several intervening status updates can collapse
into a single transmitted value. A just-in-time update can instead request the other part as the
transmission is prepared. If that required update fails, the triggered transmission cannot proceed. On
reception the PDU Router (PduR) routes the multiplexed I-PDU to IpduM, which separates the configured
parts for onward routing.

##### Put several entries in a container

A container can hold several I-PDUs at once. In a static layout each entry occupies a configured
position. In a dynamic layout a header precedes each entry. Its identifier selects the contained I-PDU
and its length tells the receiver how many payload bytes to step over before looking for another header.

| Dynamic header | Identifier | Length field | Total per entry |
|---|---|---|---|
| Short | 24 bits | 8 bits | 4 bytes |
| Long | 32 bits | 32 bits | 8 bytes |

One container uses a consistent header size. When the first entry decodes correctly and every following
entry fails, check whether the parser advanced by the header size plus the payload length. A mistaken
first length shifts every subsequent boundary.

##### Transfer one large value

Large Data COM (LdCom) connects the Runtime Environment (RTE) to PduR for spontaneous transfers,
including large and variable-length data. Its design avoids local payload buffering, filtering and
conversion. The RTE supplies a signal identifier on transmission. LdCom looks up the corresponding PDU
identifier for PduR. In the reverse direction, the incoming handle selects a configured callback toward
the RTE.

An interface route can deliver a received value through one receive indication. A transport protocol (TP)
route supports a transfer in portions. For reception, first check whether the destination accepts the
transfer, then how much space it reports after each copy, and finally the completion status. A call to
`LdCom_CopyRxData` with zero length can query the available space without copying any data.

```mermaid
sequenceDiagram
  participant P as PduR
  participant L as LdCom
  participant R as RTE
  P->>L: LdCom_StartOfReception
  L->>R: Request reception
  R-->>L: Accept and report space
  L-->>P: Report available space
  loop Each portion on this successful path
    P->>L: LdCom_CopyRxData
    L->>R: Forward the copy request
    R-->>L: Status and remaining space
    L-->>P: Return copy result
  end
  P->>L: LdCom_TpRxIndication
  L->>R: Report completion
```
*The calls show a successful TP reception. Acceptance, copying a portion and completing the entire transfer are separate observations.*

#### 2. In the Reference Package

In the reference package, `_neoout/IpduM_Cfg.h` states the number of multiplexed PDUs per direction. It
also holds the switches for static and dynamic container handling. Compare the selected tables in
`IpduM_PBcfg.c` with the wider set of cases handled by `NeoComServices/IpduM/IpduM_RxIndication.c`.

In `_neoout/LdCom_Model_Export.arxml`, each `LdComIPdu` entry states its direction and its API type,
interface or TP. In an **invented** project, `Demo_Text` with 100 bytes is one entry that receives with
TP. For sending, follow `NeoComServices/LdCom/LdCom_Transmit.c` to `PduR_LdComTransmit`. For reception,
inspect the callbacks in `LdCom_Receive.c`. These files establish the configured paths. A runtime trace
would show when each path runs.

#### 3. Worked Example

Suppose a dynamic container has a budget of 24 bytes including headers. Two reports carry five and seven
payload bytes. With short headers, the first report uses nine bytes and the second uses eleven. The
second header starts at byte offset nine. Four bytes remain after the two reports.

A third report containing a single payload byte still needs five bytes including its header. It will not
fit. Switching to long headers would make the original pair require 28 bytes. The arithmetic explains why
comparing payload totals alone can underestimate the space needed even for very short reports.

#### 4. Elsewhere

A custom binary protocol might use a message tag, a list of length-prefixed records or a stream of
chunks. For each design, first identify the rule that determines a payload boundary. Then check which
observation establishes successful delivery of the whole object. A correctly decoded first record or a
successful first copy gives only part of that evidence.

**Related**
- [02 · Com](02_com.md)
- [03 · PDU Router](03_pdu_router.md)
- [08 · CAN transport layer](08_can_transport_layer.md)
- [RTE API](../../04_RTE/01_learning/02_rte_api.md)
- [Reference package · Com Services](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/04_Com-Services/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
