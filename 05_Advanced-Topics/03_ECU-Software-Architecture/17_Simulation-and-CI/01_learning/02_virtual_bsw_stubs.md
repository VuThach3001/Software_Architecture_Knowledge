---
id: ecu-simulation-and-ci-n-02-virtual-bsw-stubs
title: Virtual BSW stubs
kind: concept
packages: [NeoVBsw, NeoVecuSup, Mcal, NeoConf, configuration_output]
sources:
  code:
    - { package: Mcal, path: "Mcal/Dio/Dio_Vecu.c" }
    - { package: NeoVecuSup, path: "NeoVecuSup/neo_VecuRouter/neo_VecuRouter.c", symbols: [neo_VecuRouter_Step] }
    - { package: NeoVecuSup, path: "NeoVecuSup/neo_VecuRouter/neo_VecuRouter_Types.h" }
    - { package: configuration_output, path: "_neoout/neo_VecuRouter_Cfg.c" }
    - { package: configuration_output, path: "_neoout/neo_Reg_Cfg_Vecu.c" }
    - { package: NeoVBsw, path: "NeoVBsw/vEcu/vEcu_ReplaceFunctions.pl" }
    - { package: NeoVBsw, path: "NeoVBsw/vSimHooks/vSimHooks.c" }
    - { package: NeoConf, path: "NeoConf/NeoVBsw/NeoVBswConf/vSimHooks_Cfg_confdata.xml" }
status: reviewed
---

# Cornell Notes

## Topic: Virtual BSW stubs

### Cue Column
- What is the difference between a stub, a fake and a simulation model?
- How can the original driver read a register when there is no hardware?
- What does the router need to find the receiver of a request?
- Which five ways of changing the software exist here, and which one changes the least?
- Why is it better to cut low, at the register, than high, at the driver interface?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    U["Basic software<br/>above the drivers"] --> C1{"Cut here?"}
    C1 -->|"high cut"| S["Replacement driver<br/>original driver not tested"]
    C1 -->|"no"| D["Original driver"]
    D --> C2{"Cut at the register"}
    C2 -->|"low cut"| R["Register held in RAM<br/>filled by a model"]
    classDef svc fill:#e6d9ff,color:#302448
    classDef mcal fill:#ffd6d6,color:#512321
    classDef cdd fill:#fff3b0,color:#4a4010
    class U svc
    class D mcal
    class S,R cdd
```
*The lower the cut, the more original code runs. A low cut also needs a more exact model of the hardware.*

On a PC there are no ports, no converters and no bus controllers. Something must stand in
for them. Three words are often mixed:

- A **stub** only answers. It returns a fixed value so that the program links and runs.
- A **fake** works in a simple way. For example, a flash driver that writes to an array.
- A **model** behaves like the real part, with its states and errors.

The layers of AUTOSAR make the cut easy: only the
[microcontroller layer](../../11_Basic-Software/README.md) touches registers.
Everything above it is normal C code.

#### 2. In the Reference Package

```mermaid
flowchart LR
    M["Model of<br/>the outside"] <--> RT["Router"]
    RT <--> H["Hook in<br/>the driver"]
    H -->|"writes"| REG[("Register<br/>in RAM")]
    REG -->|"is read by"| D["Original<br/>driver code"]
    D --> UP["Upper layers"]
    classDef mcal fill:#ffd6d6,color:#512321
    classDef cdd fill:#fff3b0,color:#4a4010
    classDef svc fill:#e6d9ff,color:#302448
    class D,H,REG mcal
    class M,RT cdd
    class UP svc
```
*An input value travels from the model to the driver. The driver still reads its register; only the register is a normal variable now.*

##### The hook keeps the original line
The digital input driver shows the idea. In the simulation build one switch is set,
`NEO_MCALSRV_VECU_ENABLED`. Then two things change:

1. A generated file, `_neoout/neo_Reg_Cfg_Vecu.c`, defines the register blocks as ordinary
   variables. On the target the same names mean fixed hardware addresses.
2. Before the driver reads a register, it calls a small function from `Dio_Vecu.c`. This
   function asks for the pin level and puts it into the register variable.

After that the original read line runs, unchanged. For an output it is the other way
round: first the original write, then the hook passes the new level on. On the target the
switch is off and the compiler sees no hook at all.

Most driver folders in `Mcal` contain such branches, among them converter, port, timer, SPI
and DMA. Thirteen of them have their own `<Module>_Vecu.c` file. Bus drivers go another way:
virtual modules replace them (see below).

##### The router connects drivers and models
A driver should not know which model listens. So the hook fills a request and gives it
to `neo_VecuRouter_Step`. The router looks through a generated table and calls the
receiver.

| Field of the request | Example of use |
|---|---|
| Mode | Digital input, digital output, PWM, analogue, I2C, SPI, serial |
| Signal | Number of the configured channel |
| Instance and channel | For requests that name hardware, not a signal |
| Chip-select mask | Which external chip an SPI transfer is for |
| Unique number | Which microcontroller, if a system has several |

There are signal modes and channel modes. A signal mode uses the name from the
configuration. A channel mode uses the hardware position. More than half of the table in this
build belongs to single digital pins: each signal has one input and one output entry.
Analogue and PWM signals make up most of the rest.

The router does not stop at the first match. It walks to the end of the table and calls
every receiver that fits. So a model and a recorder can listen to the same signal. If
nobody fits, it writes an error message with the full address of the request.

The table file is created in every configuration run, also for the real ECU. Its content
sits inside an `#if`, so it is empty there.

##### Five ways to change the software
| Way | When | What is touched |
|---|---|---|
| Hook inside the driver | Compile time | Nothing. The branch is part of the delivered source. |
| Virtual module in `NeoVBsw` | Compile time | The original file is left out, another one takes its place |
| Replaced function | Before the PC build | A script renames the original and adds a new one |
| Patch file | Before the PC build | A changed copy of one source file (note 03) |
| Simulation hook | Run time | Calls and variables in the loaded DLL |

**Replaced function.** The project lists the functions in an XML file. The script searches the
source file of each function and renames the original to `vECU_REPLACE_<name>`. Then it adds
a new function with the old name. All callers stay as they are, and the original can
still be called. A report lists every change. A file that is already changed is skipped, so
the script can run again.

**Simulation hook.** `vSimHooks` works on the finished DLL. It reads the symbol list,
and a plug-in or a text file says which calls or values to change. No new build is needed. This is
useful to inject an error for one test.

##### Buses and memory
The virtual CAN module takes the place of the CAN driver. It has several back ends: the simulator's own bus, Vector drivers,
**Vector SIL Kit** and CAN frames sent over Ethernet. The upper CAN layers do not see the
difference. The flash simulation keeps its sectors in files on the PC. So saved values can
survive the end of a simulation run.

#### 3. Worked Example
**Follow one request through the router.** The table is invented:

| # | Mode | Signal | Receiver |
|--:|---|--:|---|
| 0 | digital output | 12 | lamp model |
| 1 | digital input | 12 | switch model |
| 2 | PWM | 3 | motor model |
| 3 | digital output | 12 | recorder |
| 4 | end mark | – | – |

A task switches output 12 on.

1. The driver writes its register variable.
2. The hook sends: mode *digital output*, signal 12, value 1.
3. Row 0 fits. The lamp model gets the value.
4. Row 1 has the same signal but another mode. It does not fit.
5. Row 2 does not fit.
6. Row 3 fits. The recorder gets the value too.
7. Row 4 is the end mark. The search stops. Two receivers were called.

With *n* rows every request costs *n* comparisons. With 200 rows and 500 requests per
millisecond (both invented) this is 100,000 comparisons for each simulated millisecond.
A PC has time for this. On a controller a direct index into the table would be the better choice.

#### 4. Elsewhere
| Need | Reference package | Alternatives |
|---|---|---|
| Replace a C function | Script renames the original | Linker option `--wrap`, weak symbols |
| Fake for unit tests | Not the aim here | CMock, FFF (Fake Function Framework) |
| Simulated registers | Register blocks as variables | Renode or QEMU with device models |
| Virtual CAN bus | Several back ends | `vcan` with SocketCAN on Linux |

The linker way needs no source change, but it cannot catch a call inside the same file.
The compiler has already resolved it.

**Related**
- [Virtual ECU](01_virtual_ecu.md) · [SIL build scripts](03_sil_build_scripts.md)
- [Configuration process](../../03_Configuration-Process/README.md) (creates the router table)
- General: [TDD and unit testing](../../../../02_Software/09_Testing/01_TDD-and-Unit-Testing/README.md) · [SIL and HIL testing](../../../../02_Software/09_Testing/03_SIL-HIL-Testing/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
