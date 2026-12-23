---
id: python-n-10-testing-with-pytest
title: Testing with pytest
kind: tool
sources:
  ref:
    - { title: "pytest documentation", section: "Good Integration Practices: Conventions for Python test discovery; Choosing an import mode", url: "https://docs.pytest.org/en/stable/explanation/goodpractices.html" }
    - { title: "pytest documentation", section: "How to write and report assertions in tests", url: "https://docs.pytest.org/en/stable/how-to/assert.html" }
    - { title: "pytest documentation", section: "How to use fixtures", url: "https://docs.pytest.org/en/stable/how-to/fixtures.html" }
    - { title: "pytest documentation", section: "How to parametrize fixtures and test functions", url: "https://docs.pytest.org/en/stable/how-to/parametrize.html" }
    - { title: "pytest documentation", section: "How to monkeypatch/mock modules and environments", url: "https://docs.pytest.org/en/stable/how-to/monkeypatch.html" }
    - { title: "pytest documentation", section: "Exit codes", url: "https://docs.pytest.org/en/stable/reference/exit-codes.html" }
    - { title: "Python 3.14 library reference", section: "unittest.mock: Where to patch", url: "https://docs.python.org/3.14/library/unittest.mock.html" }
status: draft
---

# Cornell Notes

## Topic: Testing with pytest

### Cue Column
- Which names must a file and a function have so that pytest finds them?
- What does pytest show when a plain `assert` fails?
- How do you test that an exception is raised?
- What is a fixture, and when does the code after `yield` run?
- How do you write ten cases without ten functions?
- How do you test code that waits, or that talks to a device?
- Why is a round-trip test alone not enough?

### Notes Section

#### 1. Essence

**A test is a function with `assert`.** pytest collects files named `test_*.py` or `*_test.py`, and in them the functions named `test...`:

```python
def test_known_bytes():
    assert encode(b"\x10\x20") == bytes.fromhex("02 10 20 ce")
```

If it fails, pytest shows both sides and the first difference. No special functions such as `assertEqual` are needed. For `float` values write `assert x == pytest.approx(0.3)`.

**Expected errors:**

```python
with pytest.raises(FrameError, match="too short"):
    decode(b"")
```

`match` is a regular expression and may fit anywhere in the message. Put only the *one* call into the block. Otherwise an earlier line could raise the error, and the test would pass for the wrong reason.

**Tables.** One function, many cases, and each case is reported on its own:

```python
@pytest.mark.parametrize("raw, message", [
    ("", "too short"),
    ("02 10 ce", "wrong length"),
    ("02 10 20 cf", "wrong check byte"),
])
def test_bad_frames(raw, message): ...
```

Choose cases at the borders: empty, one, the maximum, one more than the maximum.

**Fixtures** prepare what a test needs. A test asks for one by naming it as a *parameter*:

```python
@pytest.fixture
def port():
    p = open_port()
    yield p          # the test runs here
    p.close()        # afterwards, also when the test failed
```

```mermaid
sequenceDiagram
    participant P as pytest
    participant F as fixture port
    participant T as test_read(port)
    P->>F: call, up to yield
    F-->>P: p
    P->>T: call with p
    T-->>P: passed or failed
    P->>F: go on after yield
    F-->>P: port is closed
```
*The clean-up is part of the fixture. A test cannot forget it.*

- By default a fixture runs again for each test, so no test sees the leftovers of another. `scope="session"` shares it, for example for a slow connection to a board.
- Fixtures in `conftest.py` are available to all tests of this folder without an import.

| Built-in fixture | Gives |
|---|---|
| `tmp_path` | An own empty folder as a `Path` |
| `monkeypatch` | Changes attributes, environment variables, the current folder; all is undone after the test |
| `capsys` | What the code printed |
| `caplog` | The log messages |

**Without the device.** Code that opens its port itself can only be tested with the port. Pass the port as an argument instead, and a test can pass a *fake*: a small class with the same methods, prepared answers and a list of what was sent.

- Replace waiting too. Either pass the clock as an argument, or use `monkeypatch.setattr(frame.time, "sleep", waits.append)`.
- Patch the name where it is *used*. If a module says `from time import sleep`, replace `module.sleep`, not `time.sleep`.
- A fake knows only what you taught it. It proves that your logic is right, not that the device behaves like that. Keep a few tests with the real device, marked with `@pytest.mark.hardware`,
  and leave them out on the PC with `pytest -m "not hardware"`. Register the marker in the configuration.

**Round trip and known answer.** `decode(encode(x)) == x` finds many mistakes. But if both functions use the same wrong byte order, it still passes. Add one frame that you worked out by hand or took from the specification.

**Running**

| Command | Effect |
|---|---|
| `python -m pytest` | All tests; also puts the current folder on the search path |
| `pytest test_frame.py::test_save` | One test |
| `pytest -k "bad and not full"` | By parts of the name |
| `pytest -x --lf` | Only the last failures, stop at the first |
| `pytest -s` | Shows `print` at once |
| `pytest --junitxml=result.xml` | A report for the CI server |

Exit code 0 means all passed, 1 some failed, and **5 no tests were found**. A CI job that treats 5 as success tests nothing after somebody has renamed the folder.

#### 2. In the Reference Package
No note records tests for the Python scripts there. Two uses of pytest fit around such software: tests of the scripts themselves, and tests that drive a virtual ECU or a test bench from outside
([SIL and HIL testing](../../../09_Testing/03_SIL-HIL-Testing/README.md)). For the second kind a fixture starts the simulation and stops it again.

#### 3. Worked Example
[frame.py](../02_example/10_testing_with_pytest/frame.py) builds and checks frames, [test_frame.py](../02_example/10_testing_with_pytest/test_frame.py) tests it. `python -m pytest -q` reports `14 passed`.

| Test | Shows |
|---|---|
| `test_round_trip` | Three cases with readable names: `empty`, `zero`, `full` |
| `test_known_bytes` | A frame worked out by hand |
| `test_bad_frames` | A table of five broken frames |
| `test_request_tries_again` | A fake port and a replaced `sleep` |
| `test_save` | A real file in `tmp_path` |

1. The check byte of `02 10 20` is `0x100 − 0x32` = `0xCE`.
2. The fake port first gives nothing, then nonsense, then a good frame. The test asserts three sent frames and two waits of 0.5 s, and needs no real time.
3. Try it: in `decode`, change `frame[0] > 8` to `frame[0] > 9`. Exactly one test fails, the one with length 9.

#### 4. Elsewhere

| Language | Usual tool |
|---|---|
| Python, standard library | `unittest`; pytest runs these tests too |
| C | Unity, CMocka; see [TDD and unit testing](../../../09_Testing/01_TDD-and-Unit-Testing/README.md) |
| C++ | GoogleTest, Catch2 |
| Go, Rust | Built in: `go test`, `cargo test` |

The package `hypothesis` creates inputs by itself and looks for one that breaks a rule, for example the round trip.

**Related**
- [08 Protocols](08_classes_dataclasses_and_type_hints.md) · [09 Command-line tools](09_errors_logging_and_command_line_tools.md) · [11 Hardware access](11_hardware_access_and_micropython.md)
- [CI/CD pipelines](../../../09_Testing/02_CI-CD-Pipelines/README.md)

### Summary Section
(I write this part myself, from memory, after practising.)
