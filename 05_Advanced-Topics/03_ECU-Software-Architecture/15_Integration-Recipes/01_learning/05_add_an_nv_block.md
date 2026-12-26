---
id: ecu-integration-recipes-n-05-add-an-nv-block
title: Add an NV block
kind: recipe
packages: [Mem, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_NVRAMManager, section: "7.1.3, 7.1.4.4, 8.1.3.1.5, 8.1.3.1.7, 8.1.3.2.2, 10.2.3" }
  code:
    - { package: Mem, path: "Mem/neo_MemDiag/neo_MemDiag_prot_EcucValues.arxml", symbols: [NvMBlockDescriptor] }
    - { package: Mem, path: "Mem/neo_EepAdaptDGS" }
    - { package: Mem, path: "Mem/NvM/NvM_EcucParamDef_confrules.arxml" }
    - { package: configuration_output, path: "_neoout/NvM_Cfg.c" }
    - { package: configuration_output, path: "_neoout/NvM_Report.txt" }
    - { package: configuration_output, path: "_neoout/Fee_Report.txt" }
    - { package: configuration_output, path: "_neoout/neo_EepAdaptDGS_Report.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Add an NV block

### Cue Column
- Which two ways lead to a stored block, and when do I use which?
- What must the RAM variable and the block configuration agree on?
- Which report shows every stored block, whatever way it came?
- When does a block need a new persistent id?
- How many bytes of flash does one save cost?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  A["Way A<br/>NvM block descriptor"] --> N["NvM"]
  B["Way B<br/>EEP item of a legacy component"] --> E["Legacy EEPROM adapter"]
  N --> F["Fee block"]
  E --> F
  F --> D["Data flash"]
  classDef app fill:#cfe8ff,color:#17324d
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class A,B app
  class N,E svc
  class F ecu
  class D mcal
```
*Two ways to describe a block. They meet in the Fee, and only there you can see all blocks.*

A **block** is a piece of RAM with a copy in non-volatile memory. In AUTOSAR it belongs to the NvM. The owner of the
data changes the RAM, tells the NvM that the data is new, and the NvM writes it, at once or at shutdown.
The [NVRAM manager](../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/02_nvram_manager.md)
note explains the block types and the jobs.

#### 2. In the Reference Package

Both ways exist in this package. Decide first, because they have no file in common.

| | Way A: NvM block | Way B: EEP item |
|---|---|---|
| Used by | Basic software, AUTOSAR components | Legacy function components |
| Described in | An ECUC values file next to the module | `_eep_confdata.xml` in the component |
| Unit | One RAM variable with a length | A block with named elements |
| Access in C | NvM functions with the symbolic block id | Read and write macros for each element |
| Visible in the NvM report | Yes | **No** |
| Example behind this recipe | Error memory of `Mem/neo_MemDiag` | A block of a thermal device component |

[Memory Stack](../../11_Basic-Software/02_Memory-Stack/README.md) describes the layers below.

##### What you need first

- The size of the data, and how often it changes per drive.
- The answer to "what if the block cannot be read?" There is always a first start without data.
- The moment of saving: at shutdown, or at once after an event.

##### Way A, step by step

| # | File | Change | Check |
|---|---|---|---|
| 1 | C file of the owner | Define the RAM variable in a memory section of the module. It must be global, because the generated table points to it | The compiler accepts it |
| 2 | `<module>_prot_EcucValues.arxml` | Add one `NvMBlockDescriptor`: management type, length, RAM address, and if the block takes part in the common read at start and the common write at shutdown | The block is in `NvM_Report.txt` with these settings |
| 3 | C file of the owner | At start, ask for the result with `NvM_GetErrorStatus` and handle "no data" | Test with erased memory |
| 4 | C file of the owner | After a change, call `NvM_SetRamBlockStatus` if the block is saved at shutdown, or `NvM_WriteBlock` for an immediate save | The value survives a restart |
| 5 | – | Build | Rows in `NvM_Cfg.c` and `Fee_Report.txt` |

The values file lies next to the module and not in the central folder. The NvM generator collects
the blocks of all owners. You do not add a Fee block. The NvM generator forwards the need to the Fee.

##### Way B, step by step

| # | File | Change | Check |
|---|---|---|---|
| 1 | `<component>_eep_confdata.xml` | Add an EEP item: block properties, the moment of writing, and the list of elements with type and size | The block is in `neo_EepAdaptDGS_Report.txt` |
| 2 | Same file | For each element: the first value, and the value to use if reading fails | The start values are in the generated C file |
| 3 | C file | Include `eep.h` and use the read and write macros. Check the result of each call | The compiler finds the element names |
| 4 | – | Build | A row in `Fee_Report.txt` |

##### What is generated

| File in `_neoout` | Way | Content |
|---|---|---|
| `NvM_Cfg.h`, `NvM_Cfg.c` | A | Symbolic id, length, descriptor, table of persistent ids |
| `neo_EepAdaptDGS_Cfg.h`, `_Cfg.c` | B | A structure per block, an offset per element, replacement values |
| `Fee_Cfg_BlockDefines.h` | A and B | One Fee number per block |
| `Fee_Report.txt` | A and B | Every stored block with its size |

In way B the stored block is a few bytes longer than your data. The adapter puts a hash of the block description there, so
it can recognise data that an older software has stored.

##### Verify from the end

1. Open `Fee_Report.txt` and search the block. It is the only report that shows both ways.
2. Check the length there. Compare it with `sizeof` of your variable.
3. On the target: change the value, switch off, switch on, read the value.
4. On a target with erased data flash: the function must start with sensible values.

##### What to check

| Check | Why | Where |
|---|---|---|
| Configured length = `sizeof` of the RAM variable | The NvM copies exactly the configured number of bytes | Compile-time check in the C file of the owner |
| New content, new persistent id? | Old bytes must not be read as new members | Review of each change of the structure |
| A way B block is searched in the right report | The NvM does not know it | Fee report |

The **persistent id** is the name of the block in flash. The parameter definition says: change it if, and only if, the
content becomes incompatible. If you leave it empty, the NvM generator derives one from the name and the length of the
block. Then a new name or a new length also gives a new id, and the old data is not found.

#### 3. Worked Example

`FanDemo` stores its operating time. All names and numbers are invented.

```c
typedef struct {
    uint32 tiRun;      /* 0.1 h per bit */
    uint16 ctStart;    /* number of fan starts */
    uint16 res;        /* reserve */
} FanDemo_NvData_t;    /* 8 bytes */

FanDemo_NvData_t FanDemo_NvData;
typedef char FanDemo_ChkSize[(sizeof(FanDemo_NvData_t) == 8u) ? 1 : -1];
```

The last line stops the compiler if the structure is no longer 8 bytes long.

**Cost of one save.** The Fee of this package writes the data with a checksum, rounded up to whole flash pages. Then it writes
a header into each of its two sections. The sizes here are invented: pages of 8 bytes, a checksum of 2 bytes and a header of
one page. The [Memory Stack](../../11_Basic-Software/02_Memory-Stack/README.md) notes use the same device.

1. Data: 8 + 2 = 10 bytes, rounded up to 16.
2. Total: 16 + 2 × 8 = **32 bytes** for 8 bytes of data.
3. One save per shutdown and 5 drives per day: 5 × 365 × 32 = 58,400 bytes per year, about 57 KiB.

If the developer saved the block every 6 minutes in place of once per drive, a drive of one hour would cost
10 × 32 = 320 bytes. This is ten times more. The save at shutdown is the better choice here, and the loss after a sudden
power cut is small: at most the operating time of one drive.

**Update.** Version 2 needs the longest run time and uses `res` for it. The size stays 8 bytes. In old ECUs the field contains whatever version 1 wrote there. Version 1 wrote
0, and 0 is a good start value for a maximum. So no new persistent id is necessary, and the stored hours
survive. If version 2 had moved `ctStart`, a new id would be the right choice, and the old data would be lost.

#### 4. Elsewhere

| Question | Reference package | AUTOSAR with NV components | Zephyr settings |
|---|---|---|---|
| Key of a block | Persistent id | Block number from NvM and Fee | Text name |
| Description | ARXML or XML item | NV block component with ports | C code |
| Old data after a layout change | New persistent id, or hash of the description | Configuration id of the NvM | Handled in the load function |

**Related**
- [Memory abstraction interface](../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/03_memory_abstraction_interface.md) · [Flash EEPROM emulation](../../../../02_Software/19_AUTOSAR/09_Memory-Stack/01_learning/04_flash_eeprom_emulation.md)
- [Shutdown and after-run](../../08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md)
- Next: [Add a fault check](06_add_a_fault_check.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
