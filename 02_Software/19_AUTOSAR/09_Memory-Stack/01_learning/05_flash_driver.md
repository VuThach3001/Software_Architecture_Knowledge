---
id: ar-memory-stack-n-05-flash-driver
title: Flash driver
kind: concept
packages: [Mem, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_FlashDriver, section: "1, 4.1, 7.1, 7.4, 8.3.2, 8.3.3, 8.3.5, 8.3.6, 8.3.7, 8.5.1, 8.6.3, 9.3, 10.1.2, 10.1.3, 10.1.6" }
    - { release: R19-11, document: SWS_FlashEEPROMEmulation, section: "7.1.2, 8.4, 8.5.1, 9.2" }
  code:
    - { package: configuration_output, path: "_neoout/Fls_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Fls_Cfg.c" }
    - { package: configuration_output, path: "_neoout/Fls_Cfg_Layout.h" }
    - { package: configuration_output, path: "_neoout/Fls_EcucValuesPro.arxml" }
    - { package: configuration_output, path: "_neoout/Fls.h" }
    - { package: configuration_output, path: "_neoout/Fls.c" }
    - { package: Mem, path: "Mem/Fls/Fls_Erase.c" }
    - { package: Mem, path: "Mem/Fls/Fls_Write.c" }
    - { package: Mem, path: "Mem/Fls/Fls_Read.c" }
    - { package: Mem, path: "Mem/Fls/Fls_GetJobResult.c" }
    - { package: Mem, path: "Mem/Fee/Fee_Medium.c" }
    - { package: Mem, path: "Mem/Fee/Fee_Prv_Lib.h" }
    - { package: Mem, path: "Mem/Fls" }
    - { package: Mem, path: "Mem/neo_FeeFs3/neo_FeeFs3_Row.c" }
    - { package: configuration_output, path: "_neoout/neo_FeeFs3_Prv_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Fee_Prv_Cfg.h" }
status: reviewed
---

# Cornell Notes

## Topic: Flash driver

### Cue Column
- Which address does the flash driver receive after Fee resolves a block?
- Why can a range be valid for reading but unsuitable for programming?
- What limits the amount of work done in one processing cycle?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant F as Fee
    participant D as Fls
    participant H as Flash device
    F->>D: Fls_Write(offset, source, length)
    D-->>F: E_OK
    Note over F,D: Preserve the source while the job is pending
    loop Scheduled processing
        D->>H: Start or check a program operation
        H-->>D: Report hardware progress
    end
    F->>D: Fls_GetJobResult()
    D-->>F: MEMIF_JOB_OK
    Note over F: Continue the logical block operation
```
*On this successful polling path, one completed driver job can be just one step in a larger Fee operation.*

The Flash Driver (Fls) provides access to a configured flash address range. In the AUTOSAR Classic
R19-11 application-mode memory stack, Fee is its client for storing data. Program-code updates
belong to a separate boot-mode discussion. A debugger following an application save should reach
the driver through the storage layers.

In the standard, the supplied address is an offset from `FlsBaseAddress`. For a transfer
starting at offset $s$ with length $n$, the last addressed byte is $s+n-1$. The first byte beyond
the request is $s+n$. Use that **exclusive end** to check alignment. First ensure the offset is
in range and the length is positive. Checking $n \leq \text{size} - s$ then avoids a wraparound
in the end calculation.

| Operation | Unit to check | Reason |
|---|---|---|
| `Fls_Read` | Bytes | The caller may need only a few bytes of a record. |
| `Fls_Write` | Complete programming pages | Both the start and the exclusive end must land on page boundaries. |
| `Fls_Erase` | Complete sectors | The erase unit may contain many live records. Fee must account for them first. |

##### From acceptance to completion

Check the service return before interpreting any later result. An accepted operation can still
fail in hardware. With polling, scheduled calls to `Fls_MainFunction` advance the work. The
configured processing limits bound how many bytes the driver can handle in one cycle for a read,
write or compare. For erase operations, the main function can issue at most one sector erase
command per cycle. Device latency can stretch the job over additional cycles.

Keep a write source stable until completion and wait for a successful read result before using
the destination. `Fls_GetStatus` describes current activity. `Fls_GetJobResult` reports the job
outcome. Capture it before another accepted job takes its place. A successful driver result still
leaves Fee responsible for completing its record and reporting back up the stack.

#### 2. In the Reference Package

For the reference package, read `_neoout/Fls_Cfg.c` alongside `Fls_Cfg_Layout.h`. The Fee
layout gives the number of sectors, the sector size and the page size. The number of sectors times the
sector size is the size of the region. The ECU configuration export `Fls_EcucValuesPro.arxml` describes the
same total as one region, so you can check one file against the other.

Three things work differently from part 1:

| Topic | R19-11 | Reference package |
|---|---|---|
| Address | An offset from the base address | An absolute flash address. `neo_FeeFs3` has already added the base, so do not add it again when tracing. |
| End of a write | Must land on a page boundary | Only the start is checked. The driver fills the rest of the last page with the erased value. |
| Erase | Needed before a sector can be reused | The Fee file system never requests one. The sector size matters only for a direct `Fls_Erase` call. |

The generated configuration enables status and job-result queries, disables interrupt-driven
flash processing and leaves the two job notification pointers empty for Fee, the only configured
user. Follow `Fee_Medium.c` through
`Fee_Prv_Lib.h` to the generated driver interface. `_neoout/Fls.c` provides public entry points.
The helpers in `Mem/Fls` handle the selected instance. The read and write limits are 1,024
bytes in both normal and fast mode. The driver starts in fast mode and stays there, because the
functions that change the mode are compiled out in both Fls and Fee.

#### 3. Worked Example

Return to Fee block 321. Its eight data bytes do not tell us the physical address.
For a separate arithmetic exercise, assume the region begins on a 4,096-byte sector boundary.
Place a prepared 32-byte record at offset `0x0FF0` in the geometry above.

| Check | Calculation | Conclusion |
|---|---|---|
| Start | `0x0FF0` = 4,080 | Page aligned |
| Exclusive end | 4,080 + 32 = 4,112 | Also page aligned |
| Sector boundary | 4,096 lies inside the range | The record spans two sectors |

The two pages pass the alignment test. A raw erase covering this entire range would touch
8,192 bytes, so an erase-based Fee would first have to save every other live record in both sectors.
This example tests geometry only. The file system of the reference package never needs that step.

#### 4. Elsewhere

A driver configuration can use completion notifications. Trace the configured job-end and
job-error functions in that design. On devices where programming prevents code fetches from
the affected bank, also check whether the flash access routines must run from RAM. The driver
configuration and memory placement answer different parts of that question.

**Related**
- [04 · Flash EEPROM emulation](04_flash_eeprom_emulation.md)
- [01 · Memory stack overview](01_memory_stack_overview.md)
- [Microcontroller abstraction layer](../../11_MCAL/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
