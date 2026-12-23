---
id: python-n-02-interpreter-environments-and-projects
title: Interpreter, environments and projects
kind: tool
packages: [root_files, logs]
sources:
  ref:
    - { title: "Python Developer's Guide", section: "Status of Python versions", url: "https://devguide.python.org/versions/" }
    - { title: "Python 3.14 library reference", section: "venv: Creating virtual environments; How venvs work", url: "https://docs.python.org/3.14/library/venv.html" }
    - { title: "Python 3.14 documentation, Python Setup and Usage", section: "1.1.1 Interface options; 4.1 Python install manager", url: "https://docs.python.org/3.14/using/cmdline.html" }
    - { title: "Python 3.14 library reference", section: "__main__: __main__.py in Python Packages", url: "https://docs.python.org/3.14/library/__main__.html" }
    - { title: "Python Packaging User Guide", section: "pyproject.toml specification; Dependency Groups; Inline script metadata", url: "https://packaging.python.org/en/latest/specifications/pyproject-toml/" }
    - { title: "uv documentation", section: "Project structure and files; Locking and syncing", url: "https://docs.astral.sh/uv/concepts/projects/layout/" }
  code:
    - { package: logs, path: "_neolog/neobuild/tool_vers.log" }
    - { package: root_files, path: "proj_properties.txt" }
status: draft
---

# Cornell Notes

## Topic: Interpreter, environments and projects

### Cue Column
- Which Python runs when you type `python`?
- What does a virtual environment separate, and what does it not contain?
- Why may you delete `.venv` at any time, but not `uv.lock`?
- What is the difference between `dependencies` in `pyproject.toml` and a lock file?
- What is the difference between `python tool.py` and `python -m tool`?
- How can a single script name its own packages?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    T["pyproject.toml<br/>what I need: pytest>=8"] -->|"uv lock"| L["uv.lock<br/>what exactly: every version, every hash"]
    L -->|"uv sync"| V[".venv<br/>the installed files"]
    I["Interpreter<br/>Python 3.14"] --> V
    V -->|"uv run"| R["The program runs"]
    classDef keep fill:#d9f2d9,stroke:#5c9a5c
    classDef tmp fill:#e0e0e0,stroke:#666
    class T,L keep
    class I,V,R tmp
```
*Green files are written by hand or by the tool and belong into version control. Everything grey can be created again.*

**Versions.** A new version 3.x appears every October. It gets bug fixes for about two years and security fixes until it is five years
old. In December 2026 the versions 3.11 to 3.15 are supported. A tool should state the oldest version that it needs. These notes need 3.11 and
were run with 3.14.

**Which interpreter?** `python` means the first one on the search path, or the one of the active environment. On Windows the Python install manager also offers
`py`, and `py list` shows what is installed. When something is strange, ask first:

```text
python -c "import sys; print(sys.version); print(sys.executable)"
```

**Virtual environment.** This is a folder with its own `python` command and its own package folder. Two tools can so use two versions of one package.
It does *not* contain a second full interpreter or your code: it points to the interpreter from which it was made. Never copy or move it, and never
commit it; delete it and make a new one.

| Step | With the standard tools | With uv |
|---|---|---|
| Create | `python -m venv .venv` | automatic |
| Activate (PowerShell) | `.venv\Scripts\Activate.ps1` | not needed |
| Activate (Linux) | `source .venv/bin/activate` | not needed |
| Install a package | `python -m pip install pytest` | `uv add --dev pytest` |
| Run | `python -m pytest` | `uv run pytest` |
| Same versions again | `pip install -r requirements.txt` | `uv sync --locked` |

Activating only changes the search path of this terminal. Calling `.venv\Scripts\python.exe` directly does the same without it, which is
better in scripts and CI jobs. `python -m pip` is safer than `pip` alone, because it installs into exactly this interpreter.

**`pyproject.toml`** describes a project:

```toml
[project]
name = "hexinfo"
version = "0.1.0"
requires-python = ">=3.11"
dependencies = []

[dependency-groups]
dev = ["pytest>=8"]
```

- `dependencies` are packages the program needs to run. Give a *range*; a library with exact versions soon conflicts with other packages.
- `[dependency-groups]` holds tools for development. They never become part of the published package.
- `[build-system]` is needed only if the project is to be installed. Only then can `[project.scripts]` create a command such as `hexinfo`.

**Lock file.** A range alone gives different versions next month. `uv.lock` stores the chosen version and hash of every package, also of the indirect ones. `uv run --locked` stops when lock file and
`pyproject.toml` do not fit together, which is the right setting for CI.

**Script or module.** `python tools/hexinfo.py` puts the folder *of the script* on the search path. `python -m hexinfo` uses the *current* folder and runs
`hexinfo/__main__.py` as part of its package. Imports such as `from . import core` work only in the second case. In a single file, this line separates "started" from "imported":

```python
if __name__ == "__main__":
    sys.exit(main())
```

**One script with packages.** A comment block at the top names what the script needs. `uv run tool.py` reads it and makes a matching environment:

```python
# /// script
# requires-python = ">=3.11"
# dependencies = ["pyserial>=3.5"]
# ///
```

> [!WARNING]
> A file of your own named `struct.py`, `logging.py` or `serial.py` hides the real module of that name. The error then points to your file.

#### 2. In the Reference Package
The same question, "which tool version made this?", is solved there for the whole build. The project pins versions in a settings file, and the build records the versions that it really used in
`_neolog/neobuild/tool_vers.log` ([Project tool pinning](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/07_project_tool_pinning.md)).
A lock file plays the same part for Python packages. These notes do not record which Python version runs the scripts of `NeoSIL_Tools`.

#### 3. Worked Example
The folder [02_interpreter_environments_and_projects](../02_example/02_interpreter_environments_and_projects/pyproject.toml) holds a small project:
`pyproject.toml` and the package `hexinfo` with [\_\_main\_\_.py](../02_example/02_interpreter_environments_and_projects/hexinfo/__main__.py) and [core.py](../02_example/02_interpreter_environments_and_projects/hexinfo/core.py).

| Command | Last line of the output | Files created |
|---|---|---|
| `python -m hexinfo` | `virtual environment: no` | none |
| `uv run --no-dev -m hexinfo` | `virtual environment: yes` | `.venv`, `uv.lock` |

1. `sys.prefix != sys.base_prefix` is true only inside a virtual environment.
2. With `--no-dev`, pytest is not installed. It is still written into the lock file, so the first run needs the network.
3. `python hexinfo/__main__.py` fails with `ImportError: attempted relative import with no known parent package`.

#### 4. Elsewhere

| Language | Description | Lock file | Separation |
|---|---|---|---|
| Rust | `Cargo.toml` | `Cargo.lock` | Per project |
| Go | `go.mod` | versions in `go.mod`, hashes in `go.sum` | Per module |
| JavaScript | `package.json` | `package-lock.json` | `node_modules` |
| C, C++ | CMake, Conan, vcpkg | depends on the tool | Often none: system folders |

**Related**
- [01 Helper scripts](01_build_and_sil_helper_scripts.md) · [04 Modules and imports](04_functions_modules_and_scope.md) · [10 Testing](10_testing_with_pytest.md)

### Summary Section
(I write this part myself, from memory, after practising.)
