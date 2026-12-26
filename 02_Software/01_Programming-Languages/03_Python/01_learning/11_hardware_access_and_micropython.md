---
id: python-n-11-hardware-access-and-micropython
title: Hardware access and MicroPython
kind: concept
sources:
  ref:
    - { title: "pySerial documentation", section: "pySerial API: Classes; Short introduction; URL Handlers", url: "https://pyserial.readthedocs.io/en/latest/pyserial_api.html" }
    - { title: "python-can documentation", section: "Bus; Message; Virtual", url: "https://python-can.readthedocs.io/en/stable/bus.html" }
    - { title: "Python 3.14 library reference", section: "time: Functions (monotonic, sleep)", url: "https://docs.python.org/3.14/library/time.html" }
    - { title: "MicroPython documentation", section: "Writing interrupt handlers", url: "https://docs.micropython.org/en/latest/reference/isr_rules.html" }
    - { title: "MicroPython documentation", section: "MicroPython on microcontrollers; Maximising MicroPython speed", url: "https://docs.micropython.org/en/latest/reference/constrained.html" }
    - { title: "MicroPython documentation", section: "MicroPython differences from CPython; mpremote", url: "https://docs.micropython.org/en/latest/genrst/index.html" }
status: reviewed
---

# Cornell Notes

## Topic: Hardware access and MicroPython

### Cue Column
- Why does `port.read(100)` sometimes return 37 bytes?
- What does `timeout=None` mean for a serial port?
- How do you put lines together from pieces?
- Which clock do you use for a time limit, and why not `time.time()`?
- Why can Python on a PC not meet a limit of 1 ms reliably?
- What is not allowed in a MicroPython interrupt handler?
- What does MicroPython cost compared with C?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    subgraph PC["Python on the PC"]
        S["script, test"] --> D["driver<br/>pySerial, python-can"]
    end
    D <-->|"USB, UART, CAN"| B["board with firmware in C"]
    M["mpremote"] <-->|"USB, UART"| U["board with MicroPython<br/>main.py runs on the chip"]
    classDef pc fill:#cfe8ff,stroke:#4a7fb0
    classDef mc fill:#ffd6d6,stroke:#b34d4d
    class S,D,M pc
    class B,U mc
```
*Two different things: Python that talks to a board, and Python that runs on it.*

##### From the PC: a serial port
```python
with serial.Serial("COM3", 115200, timeout=0.1) as port:   # pySerial
    port.write(b"ID?\n")
    answer = port.readline()
```

| `timeout` | `read(n)` returns |
|---|---|
| `None` (default) | Only when all `n` bytes are there; can wait forever |
| `0` | At once, with what is there |
| `0.1` | When `n` bytes are there, or after 0.1 s with fewer |

A serial port is a *stream of bytes*. It has no messages. One `read` can return half a line, or a line and a half. So the program needs a buffer:

1. Add what arrives to a `bytearray`.
2. As long as the buffer has a complete line, take it out.
3. Keep the rest for the next piece.

![Four reads return pieces of text; the buffer collects them and gives out T=21.5 and T=22.0 only when the newline has arrived](assets/11_hardware_access_and_micropython-line-buffer.svg)
*A piece is not a message. Only the `\n` shows that a line is complete.*

`readline()` does this for you, but after a timeout it returns the unfinished part. Check for `\n` at the end.

**Time limits.** Compute one deadline with `time.monotonic()`. This clock never jumps, while `time.time()` changes when the PC corrects its clock. Without a deadline, a board that sends nonsense all the time keeps the loop alive forever.

##### From the PC: CAN
```python
with can.Bus("demo", interface="virtual") as bus:          # python-can
    bus.send(can.Message(arbitration_id=0x123, data=[1, 2], is_extended_id=False))
    message = bus.recv(timeout=0.2)                         # None: nothing arrived
```

- CAN has real messages, so no buffer is needed. The interface name selects the hardware; `virtual` connects bus objects inside one process, which is ideal for tests.
- `is_extended_id` is **True** by default. Set it to `False` for 11-bit identifiers.
- The data bytes become physical values through a description such as a DBC file, for example with the package `cantools`.

##### Time on a PC
`time.sleep(0.001)` waits *at least* about that long. The system may run other programs first, and the documentation gives no upper limit. The garbage collector and USB add delays. So let the board measure and
control everything with hard limits, and let Python give orders and collect results. Use the time stamps of the CAN adapter rather than the time at which Python saw the message.

##### On the chip: MicroPython
MicroPython is an own implementation of the language for microcontrollers. It is based on Python 3.4 with selected newer features, and it has its own small library: `machine` for the hardware, and reduced forms of
`struct`, `time` and others. Packages for CPython usually do not run there; `mip` installs those that are made for it.

```python
from machine import Pin, I2C
i2c = I2C(0)                           # pins depend on the board
print(i2c.scan())                      # addresses that answer
data = i2c.readfrom_mem(0x48, 0, 2)    # 2 bytes from register 0
```

`mpremote run main.py` starts a file on the board without storing it. `mpremote cp main.py :main.py` stores it, and it then runs at every start.

**Interrupts.** A handler can be called in the middle of any operation, also while the main program is allocating memory. Therefore a handler must not create objects:

| Not in the handler | Instead |
|---|---|
| `list.append`, new dict keys, text formatting | Write into a `bytearray` made before |
| `float` arithmetic | Store the raw integer, compute in the main loop |
| `print`, long work | Set a flag or count; `micropython.schedule` runs a function soon after |

Call `micropython.alloc_emergency_exception_buf(100)` at the start. Without it an error inside a handler gives no useful message.

**Limits compared with C**

| | C firmware | MicroPython |
|---|---|---|
| Execution | Machine code | Bytecode in a virtual machine; `@micropython.native` and `viper` for hot spots |
| Memory | Known at link time | Heap; it can become fragmented |
| Pauses | None from the language | Garbage collection, several milliseconds; about 1 ms if `gc.collect()` is called often |
| Change a line | Build and flash | Save and run |

It is good for trying out a sensor, for test equipment and teaching. It is not made for hard time limits or for safety-relevant functions.

#### 2. In the Reference Package
These notes record C code in the ECU, and no MicroPython and no Python on the target. The recorded Python scripts belong to the build of the virtual ECU ([note 01](01_build_and_sil_helper_scripts.md)). There, stubs such as `vCan` and `vAdc` stand in for
the basic software ([SIL and HIL testing](../../../09_Testing/03_SIL-HIL-Testing/README.md)). A fake port in a test follows the same idea.

#### 3. Worked Example
[line_reader.py](../02_example/11_hardware_access_and_micropython/line_reader.py) reads lines from a fake port that delivers pieces. Port and clock are arguments, so the demo needs neither a board nor real time:

```text
pieces: [b'T=2', b'1.5\nT=', b'', b'22.0\n', b'junk\nT=2']
21.5
22.0
skipped: b'junk'
no complete line within 0.3 s, rest: b'T=2'
```

1. `T=21.5` arrives in two pieces. The first piece alone, `T=2`, would look like a valid but wrong value.
2. The empty piece is a read timeout. It is not the end, only a pause.
3. The last line never gets its `\n`. After 0.3 s without a complete line the reader gives up and shows the rest.

Two more files were **not run**, only compiled, because they need a package or a board that was not there:

| File | Needs |
|---|---|
| [can_listen.py](../02_example/11_hardware_access_and_micropython/can_listen.py) | The package python-can; no hardware |
| [button_main.py](../02_example/11_hardware_access_and_micropython/button_main.py) | A board with MicroPython and a button |

#### 4. Elsewhere

| Need | Alternatives |
|---|---|
| Python on the chip | CircuitPython, a variant of MicroPython |
| Test without a port | pySerial's `loop://` returns what was sent |
| Commercial bus tools | Vector CANoe, PEAK PCAN-View |
| Safe language on the chip | Rust with `embedded-hal` |
| Debugger from a script | OpenOCD, pyOCD |

**Related**
- [06 Bytes and struct](06_bytes_struct_and_hex_files.md) · [08 Protocols](08_classes_dataclasses_and_type_hints.md) · [10 Fakes in tests](10_testing_with_pytest.md)
- [C: volatile](../../01_C/01_learning/02_volatile_const_and_qualifiers.md)

### Summary Section
(I write this part myself, from memory, after practising.)
