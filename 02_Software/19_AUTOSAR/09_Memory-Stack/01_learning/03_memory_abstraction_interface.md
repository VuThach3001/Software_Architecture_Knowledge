---
id: ar-memory-stack-n-03-memory-abstraction-interface
title: Memory abstraction interface
kind: concept
packages: [Mem, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_MemoryAbstractionInterface, section: "8.2, 8.3, 8.3.2, 8.3.3, 8.3.5, 8.3.6, 8.5, 8.6.1" }
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.1.2, 7.2.2.5, 8.1.3.1.5" }
    - { release: R19-11, document: SWS_FlashEEPROMEmulation, section: "8.3.3, 8.3.4, 8.3.7, 8.5.1" }
  code:
    - { package: Mem, path: "Mem/NvM/NvM_Prv_BlockDescriptor_Inl.h" }
    - { package: Mem, path: "Mem/NvM/NvM_MemIf.c" }
    - { package: Mem, path: "Mem/MemIf/MemIf.c" }
    - { package: Mem, path: "Mem/MemIf/MemIf.h" }
    - { package: Mem, path: "Mem/MemIf/MemIf_Inl.h" }
    - { package: Mem, path: "Mem/MemIf/MemIf_MainFunction.c" }
    - { package: Mem, path: "Mem/MemIf/MemIf_Rb_MainFunction.c" }
    - { package: configuration_output, path: "_neoout/MemIf_Cfg.h" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.h" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.c" }
    - { package: configuration_output, path: "_neoout/Fee_Cfg_BlockDefines.h" }
    - { package: configuration_output, path: "_neoout/Fee.c" }
status: reviewed
---

# Cornell Notes

## Topic: Memory abstraction interface

### Cue Column
- How can a synchronous interface start work that finishes later?
- Which argument selects a device, and which one selects a block?
- What can an idle device tell you about the last write?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant N as NvM
    participant M as MemIf
    participant F as Fee
    N->>M: MemIf_Write(device, block, buffer)
    M->>F: Fee_Write(block, buffer)
    F-->>M: E_OK
    M-->>N: E_OK
    Note over M,F: The interface call has returned
    N->>M: MemIf_GetJobResult(device)
    M->>F: Fee_GetJobResult()
    F-->>M: MEMIF_JOB_PENDING
    M-->>N: MEMIF_JOB_PENDING
    Note over N,F: Scheduled processing advances the accepted job
    N->>M: MemIf_GetJobResult(device)
    M->>F: Fee_GetJobResult()
    F-->>M: MEMIF_JOB_OK
    M-->>N: MEMIF_JOB_OK
```
*In this polling example, MemIf returns each lower service's answer immediately. Fee needs additional processing time to finish the write.*

The Memory Abstraction Interface (MemIf) gives NvM a common way to use EEPROM Abstraction (Ea)
and Flash EEPROM Emulation (Fee). A **device index** selects the configured lower abstraction.
The **block number** selects data inside that abstraction. Two devices could each have a block
number 17, so record the index with the number when examining a request.

The interface call is synchronous. It forwards arguments and returns a response from the selected
service. For an asynchronous write, that first response reports admission. Work on the medium can
continue after the call returns. R19-11 defines no scheduled function for MemIf itself. Check the
scheduling of the layers that perform the work.

##### Choose the question before choosing the API

| Service | Information you supply | Question it answers |
|---|---|---|
| `MemIf_Read` | Device, block, byte offset, destination and length | Did the selected abstraction accept this range? |
| `MemIf_Write` | Device, block and source | Did it accept the configured block for writing? |
| `MemIf_GetStatus` | Device or broadcast ID | What state is the underlying module in? |
| `MemIf_GetJobResult` | A particular device | How did the last accepted job on that device progress or finish? |

A write uses the configured block length. A read may request only a range inside the block.
Check the destination capacity as well as the range. A read can fit within the logical block
and still overrun a too-small destination supplied by the caller.

An idle device may have finished its previous job with an error. Read the job result while it
still refers to the request under investigation. A failed operation, an explicitly invalidated
block and inconsistent data call for different investigations. At the application boundary inspect
the NvM result too, because NvM can perform recovery.

#### 2. In the Reference Package

For one configured abstraction, R19-11 specifies macro mappings and an unused device index
(`SWS_MemIf_00018` and `SWS_MemIf_00019`). The reference package uses inline functions for
this forwarding. `_neoout/MemIf_Cfg.h` selects one Fee device and zero Ea devices.
`Mem/MemIf/MemIf.h` includes `MemIf_Inl.h`. In the selected single-device branch
the inline write ignores the device argument and passes the block number and data pointer to
`Fee_Write`. The result query calls `Fee_GetJobResult`.

This explains a common debugging surprise. `MemIf.c` contains version information code, while
`MemIf_MainFunction.c` contains forwarding functions guarded by a combined Fee and Ea option.
That option is off here, so the file compiles to no functions. A breakpoint there can never be hit.

The package also adds its own MemIf main function in a separate source file, although the standard
defines none. `NvM_MemIf.c` calls the variant made for use without task scheduling. It drives Fee
and the flash driver below it, which is how the loop in the NvM adapter makes progress (note 02).

For the shutdown block, `NvM_MemIf.c` obtains the device and the complete lower number from the
generated descriptor. At run time it only adds the dataset index. It shifts nothing. Trace NvM ID **11** to device **0**, block **321**
with index zero. A debugger displaying the lower number in hexadecimal will show `0x0141`.

#### 3. Worked Example

Suppose a lower-layer test requests three bytes of an eight-byte block starting at offset 5.
The offsets touched are 5, 6 and 7. A four-byte request at the same offset would also touch
offset 8, outside the block. The largest valid length from offset 5 is therefore three bytes.

For a separate routing exercise, suppose a different configuration uses two dataset-selection
bits, base number 20 and index 2. Under the NvM addressing scheme the lower number is
$20 \times 2^2 + 2 = 82$. The device index remains a separate argument. The number 82 tells
you nothing about the flash byte offset.

#### 4. Elsewhere

With several devices, the index determines the destination. For a shutdown readiness check,
`MemIf_GetStatus(MEMIF_BROADCAST_ID)` combines all their states. Uninitialized takes precedence,
then busy, then busy with internal work. The combined answer is idle only when every device
reports idle. For a particular write result, query its device individually. The reference package has
one device, and its inline status query ignores the argument and returns the state of Fee.

**Related**
- [02 · NVRAM manager](02_nvram_manager.md)
- [04 · Flash EEPROM emulation](04_flash_eeprom_emulation.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
