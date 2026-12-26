---
id: python-n-01-build-and-sil-helper-scripts
title: Build and SIL helper scripts
kind: concept
packages: [NeoSIL_Tools]
sources:
  ref:
    - { title: "Python 3.14 library reference", section: "subprocess: Using the subprocess Module; Security Considerations", url: "https://docs.python.org/3.14/library/subprocess.html" }
    - { title: "Python 3.14 library reference", section: "sys: sys.exit", url: "https://docs.python.org/3.14/library/sys.html" }
    - { title: "Python 3.14 library reference", section: "pathlib: Reading and writing files", url: "https://docs.python.org/3.14/library/pathlib.html" }
    - { title: "Python 3.14 library reference", section: "re: Module contents", url: "https://docs.python.org/3.14/library/re.html" }
  code:
    - { package: NeoSIL_Tools, path: "NeoSIL_Tools/Common_SIL" }
status: reviewed
---

# Cornell Notes

## Topic: Build and SIL helper scripts

### Cue Column
- What does a helper script do that the build tool does not?
- How does a build tool know that a script failed?
- What happens to a failed tool when you call `subprocess.run` without `check=True`?
- Why should a script write a file only when its content changes?
- What makes the output of a script repeatable?
- What do the Python scripts of the reference package do?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    IN["Inputs<br/>settings, templates, logs"] --> P["Prepare<br/>fill, copy, check"]
    P --> B["Build tools<br/>generators, compiler, linker"]
    B --> A["After the build<br/>adapt files, write reports"]
    A --> OUT["Outputs"]
    P -->|"exit code not 0"| STOP["Build stops"]
    B -->|"exit code not 0"| STOP
    A -->|"exit code not 0"| STOP
    classDef py fill:#fff3b0,stroke:#a89120
    classDef tool fill:#e0e0e0,stroke:#666
    class P,A py
    class IN,B,OUT,STOP tool
```
*Python (yellow) stands around the real tools. The exit code connects the steps.*

A build tool knows files and commands. Between the commands there is work that no tool does: put a version number into a file, copy a
selection of files, check a report, change a description for the next tool. Python fits, because it reads text, XML
and binary files without extra packages.

**Four rules for a script in a build**

| Rule | How |
|---|---|
| Say if it worked | Exit code 0 for success, another number for failure |
| Stop at the first failure | Test every called tool; do not go on with half a result |
| Give the same output for the same input | Sort lists, no time stamps, fixed encoding and line ends |
| Touch only what changes | Compare before writing |

**Exit code.** `sys.exit(3)` ends the program with code 3. `sys.exit()` and a normal end give 0, and an exception that nobody
catches gives 1. By Unix habit 2 means "wrong command line". The build tool looks only at this number. A script that prints
"ERROR" and ends with 0 has *succeeded* for the build.

![Four build steps: two end with exit code 0, compile ends with 3, package never starts, and the script passes the 3 on to the build tool](assets/01_build_and_sil_helper_scripts-exit-code.svg)
*The third step fails. The script does not start the fourth one and ends with the same code.*

**Calling a tool**

```python
import subprocess

result = subprocess.run(["arm-none-eabi-size", "app.elf"],
                        capture_output=True, text=True, timeout=60)
if result.returncode != 0:
    raise SystemExit(f"size failed: {result.stderr}")
```

- The command is a *list*: each entry is one argument, so a path with spaces needs no quotes. No shell reads it.
- Without `check=True`, `run` does **not** complain about a failed tool. Either test `returncode`, or pass `check=True` and get a `CalledProcessError`.
- A missing program is a different case: `FileNotFoundError`, always.
- `shell=True` with text from outside is dangerous: the text can contain further commands.

**Fill a template.** A template has marks such as `@VERSION@`. Replace them all in one pass, and treat an unknown mark as an error:

```python
def fill(template, values):
    return re.sub(r"@([A-Z_]+)@", lambda m: values[m[1]], template)
```

`values[...]` raises `KeyError` for an unknown name. A chain of `text.replace(...)` would leave the mark in the file, and the error would show up much later, in
the compiler or in the running software.

**Write only when needed.** Many build tools compare file times. A generated header with a new time makes all its users compile again, even if not one byte is
different. So read the old file, compare, and write only on a difference.

**Repeatable output.** Folder listings come in any order, so use `sorted(...)`. Do not write the date or your user name into a generated file: every
run would look like a change in version control. Do not edit an input file in place. The second run would then start from other
data than the first one.

> [!TIP]
> Start small scripts in a way that a colleague can repeat by hand: one command, all inputs as arguments, no hidden folder on your own disk.

#### 2. In the Reference Package
`NeoSIL_Tools/Common_SIL` holds Python scripts around the *virtual ECU*, the ECU software built for a PC (software in the loop, SIL). As scripts of the build they are tools, not a part of the ECU's own
software.

| They | Rule of part 1 that matters most |
|---|---|
| create the virtual ECU | An unknown or missing value must stop the run |
| patch its A2L description | Read the original, write another file |
| run steps after the configuration | Pass a failure on with the exit code |

The right column is general advice, not a description of the scripts. An action of a build can also be described in a file of its own, see [Build action manifests](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/01_learning/03_build_action_manifests.md).
What an A2L file contains is in [A2L](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/01_learning/05_a2l.md).

#### 3. Worked Example
[build_steps.py](../02_example/01_build_and_sil_helper_scripts/build_steps.py) fills a header and runs four steps. The tools are fakes that only return an exit code. It prints:

```text
first run : settings.h written
second run: settings.h unchanged
settings  : ok
patch     : ok
compile   : failed with exit code 3
package   : skipped
the script would end with exit code 3
missing value: BUILD_ID
```

1. The second run finds the same content and leaves the file, with its old time, alone.
2. `compile` returns 3. `package` does not run, because it would pack an old or incomplete file.
3. The code of the failed step is passed on, so that the next program outside also sees the failure.
4. The unknown mark `@BUILD_ID@` stops the run at once and names the missing value.

#### 4. Elsewhere

| Need | Alternatives |
|---|---|
| Short chain of commands | Shell script with `set -e`; a batch file must test `%ERRORLEVEL%` itself |
| Skip steps that are up to date | Make, Ninja, CMake custom commands ([Dependency-driven builds](../../../05_Build-System/02_Make-CMake/01_learning/01_dependency_driven_builds.md)) |
| Templates with loops and conditions | Jinja2 (Python), FreeMarker (Java) |
| One program file without an interpreter | Go or Rust, compiled for each system |

**Related**
- [02 Environments](02_interpreter_environments_and_projects.md) · [05 Files and text](05_files_paths_and_text.md) · [07 XML, JSON, TOML](07_xml_arxml_json_and_toml.md) · [09 Errors and command-line tools](09_errors_logging_and_command_line_tools.md)
- [Simulation and CI](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/17_Simulation-and-CI/README.md) · [SIL and HIL testing](../../../09_Testing/03_SIL-HIL-Testing/README.md)

### Summary Section
(I write this part myself, from memory, after practising.)
