---
id: python-n-09-errors-logging-and-command-line-tools
title: Errors, logging and command-line tools
kind: concept
packages: [logs]
sources:
  ref:
    - { title: "Python 3.14 tutorial", section: "8 Errors and Exceptions", url: "https://docs.python.org/3.14/tutorial/errors.html" }
    - { title: "Python 3.14 library reference", section: "Built-in Exceptions: Exception context; Exception hierarchy", url: "https://docs.python.org/3.14/library/exceptions.html" }
    - { title: "Python 3.14 documentation, Logging guide", section: "When to use logging; Configuring Logging for a Library", url: "https://docs.python.org/3.14/howto/logging.html" }
    - { title: "Python 3.14 library reference", section: "argparse: The add_argument() method; Exiting methods", url: "https://docs.python.org/3.14/library/argparse.html" }
    - { title: "Python 3.14 library reference", section: "subprocess: Using the subprocess Module; Popen Objects", url: "https://docs.python.org/3.14/library/subprocess.html" }
  code:
    - { package: logs, path: "_neolog/problems_bak.log" }
status: draft
---

# Cornell Notes

## Topic: Errors, logging and command-line tools

### Cue Column
- Where does an exception go if the current function does not catch it?
- Why is a bare `except:` dangerous?
- What does `raise X from err` keep?
- What does `with` guarantee?
- When do you use `print`, and when `logging`?
- Which exit codes does a tool with `argparse` have?
- How do you stop a called tool that never ends?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    A["open()<br/>FileNotFoundError"] --> B["read_sizes()<br/>raise SizeFileError from err"]
    B --> C["main()<br/>log the message, return 1"]
    C --> D["sys.exit(1)<br/>the build stops"]
    classDef low fill:#e0e0e0,stroke:#666
    classDef top fill:#d9f2d9,stroke:#5c9a5c
    class A,B low
    class C,D top
```
*An exception travels up until somebody catches it. The middle adds what it knows; the top decides.*

**Catch.**

```python
try:
    size = int(text, 0)
except ValueError as err:
    raise SizeFileError(f"line {number}: {text!r} is not a number") from err
else:
    sizes.append(size)      # only if there was no exception
finally:
    print("always")         # in every case
```

- Catch the *narrowest* type, and only around the line that can fail.
- `except Exception:` also hides your own typing mistakes such as `NameError`. A bare `except:` even catches Ctrl+C (`KeyboardInterrupt`) and `sys.exit`.
- `except ...: pass` makes an error invisible. If something may be missing, say so: `contextlib.suppress(FileNotFoundError)`.
- `raise ... from err` keeps the first cause. The traceback then shows both.
- Define an own exception class when the caller has to tell it from others: `class SizeFileError(Exception): pass`.

**`assert` is not a check of input.** `python -O` removes all `assert` lines. Use it for facts that only a bug can break, and `raise ValueError(...)` for bad data.

**`with` cleans up.** A context manager runs its end part in every case, also after an exception or a `return`: files are closed, locks are released, temporary folders are deleted.
Write your own with a generator:

```python
@contextmanager
def port_open(port):
    port.open()
    try:
        yield port
    finally:
        port.close()
```

**Two kinds of output.** Results go to `stdout`, so that another program can read them. Everything for people goes to `stderr`: progress, warnings, errors.
`print` is right for results. For messages `logging` is better:

```python
log = logging.getLogger(__name__)
log.info("%d sections read", count)     # the text is built only if it is shown
log.exception("cannot read %s", path)   # inside except: adds the traceback
```

| Level | Use |
|---|---|
| `DEBUG` | Details for finding a fault |
| `INFO` | Normal progress |
| `WARNING` | Unexpected, but the work goes on; the lowest level shown by default |
| `ERROR` | This task failed |

Only the *program* calls `logging.basicConfig(level=..., format=...)`, once, in `main`. A module that others import just creates its logger. By default `basicConfig` writes to `stderr`.

**Command line with `argparse`.**

```python
parser = argparse.ArgumentParser(prog="checksize")
parser.add_argument("file", type=Path)
parser.add_argument("--limit", type=lambda s: int(s, 0), required=True)
parser.add_argument("-v", "--verbose", action="store_true")
args = parser.parse_args(argv)
```

This gives `--help`, checks the arguments, and ends with code 2 when they are wrong. `type` is any function that takes the text; its `ValueError` becomes an error message.
With `main(argv=None)` a test can call the program directly, without a new process.

| Exit code | Usual meaning |
|---|---|
| 0 | Done, everything is fine |
| 1 | Error; also an exception that nobody caught |
| 2 | Wrong command line |

A checking tool has two "bad" results: "found a problem" and "could not check". If the caller must tell them apart, give them different codes and write them into the help text.

**Calling other programs.** `subprocess.run([...], capture_output=True, encoding="utf-8", timeout=60)` waits for the end and returns code and output. After the
timeout it kills the program and raises `TimeoutExpired`. In a CI job a program without a time limit can block a machine for hours.
With `Popen` you can read while the program runs. Do not call `wait()` while a full pipe is not being read: both sides then wait forever. Use `communicate()`.

> [!TIP]
> A good message names the place, the value and what was expected: `sizes.txt:12: expected 'name size'`. Many editors make the form `file:line:` clickable.

#### 2. In the Reference Package
The build there shows why the exit code and the text of a log are two things. A validation log can contain entries marked ERROR although the build succeeds. The level is the opinion of one tool.
Whether the build stops is decided by the *result of the action*
([Build logs and failure triage](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/05_build_logs_and_failure_triage.md)). For your own tool: give a clear exit code, and use ERROR only when the
code is not 0.

#### 3. Worked Example
[checksize.py](../02_example/09_errors_logging_and_command_line_tools/checksize.py) compares section sizes with a limit. [demo.py](../02_example/09_errors_logging_and_command_line_tools/demo.py) starts it as a build would. Part of the output:

```text
fits: exit 0
  err: INFO checksize: 2 sections read
too large: exit 1
  out: .text 4608 > 4096
bad line: exit 1
  err: ERROR checksize: bad.txt:2: expected 'name size'
no limit: exit 2
  err: checksize: error: the following arguments are required: --limit
slow tool: stopped after the time limit
```

1. `0x1200` is 4608. `int(text, 0)` reads both forms.
2. Only the result `.text 4608 > 4096` is on `stdout`. All messages are on `stderr`.
3. A line without a size makes `name, size = line.split()` fail with `ValueError`. The function turns it into `SizeFileError` with file and line, and `main` turns that into one line of text and exit code 1.
4. The missing `--limit` never reaches the program; `argparse` ends it.

#### 4. Elsewhere

| Language | Error path |
|---|---|
| C | Return code and `errno` ([C note 28](../../01_C/01_learning/28_assert_and_stdlib.md)); no automatic clean-up |
| C++ | Exceptions with destructors; `std::expected` |
| Go | `error` as the last result; `defer` for clean-up |
| Rust | `Result` and `?`; `Drop` for clean-up |

For larger command-line programs in Python there are the packages `click` and `typer`.

**Related**
- [01 Helper scripts](01_build_and_sil_helper_scripts.md) · [05 Files and text](05_files_paths_and_text.md) · [10 Testing](10_testing_with_pytest.md)
- [C: processes](../../01_C/01_learning/33_processes_and_ipc.md)

### Summary Section
(I write this part myself, from memory, after practising.)
