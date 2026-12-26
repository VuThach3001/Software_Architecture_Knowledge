# Python

> 🟧 Recommended · Zone: Software · 🔗 Linked to the reference package

## Overview
Python as the glue around an ECU build: helper scripts, report parsing and software-in-the-loop setup. Also tests and tools that talk to a board from the PC, and MicroPython on small boards.

## Learning Resources
- 📘 Books:
  - [📘👶💎 Python Crash Course - Eric Matthes](https://a.co/d/hSMTJwE)
- 🎞️ Videos:
- 📝 Articles:
  - [📝 Python for embedded systems testing](https://www.elsys-design.com/en/python-embedded-systems-testing/)
  - [📝👶 The Python Handbook – Learn Python for Beginners](https://www.freecodecamp.org/news/the-python-handbook/)
- 🔗 Links:
  - [🔗💎 Real Python: Python Tutorials](https://realpython.com/)

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Scripts around a build framework: exit codes, repeatable output, write only what changed
- One environment per project, exact versions in a lock file
- Names refer to objects; integers have no fixed width
- Text needs an encoding, binary data needs a byte order
- Parsing XML, ARXML and logs
- Patching description files for a virtual ECU
- Tests with fakes instead of hardware

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). They need Python 3.11 or later and were checked with 3.14; newer features are marked with their version.

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [Build and SIL helper scripts](01_learning/01_build_and_sil_helper_scripts.md) · [practice](04_practice/01_build_and_sil_helper_scripts.toml) | `01_learning/01_build_and_sil_helper_scripts.md` | reviewed |
| 02 | [Interpreter, environments and projects](01_learning/02_interpreter_environments_and_projects.md) · [practice](04_practice/02_interpreter_environments_and_projects.toml) | `01_learning/02_interpreter_environments_and_projects.md` | reviewed |
| 03 | [Types, collections and loops](01_learning/03_types_collections_and_loops.md) · [practice](04_practice/03_types_collections_and_loops.toml) | `01_learning/03_types_collections_and_loops.md` | reviewed |
| 04 | [Functions, modules and scope](01_learning/04_functions_modules_and_scope.md) · [practice](04_practice/04_functions_modules_and_scope.toml) | `01_learning/04_functions_modules_and_scope.md` | reviewed |
| 05 | [Files, paths and text](01_learning/05_files_paths_and_text.md) · [practice](04_practice/05_files_paths_and_text.toml) | `01_learning/05_files_paths_and_text.md` | reviewed |
| 06 | [Bytes, struct and hex files](01_learning/06_bytes_struct_and_hex_files.md) · [practice](04_practice/06_bytes_struct_and_hex_files.toml) | `01_learning/06_bytes_struct_and_hex_files.md` | reviewed |
| 07 | [XML, ARXML, JSON and TOML](01_learning/07_xml_arxml_json_and_toml.md) · [practice](04_practice/07_xml_arxml_json_and_toml.toml) | `01_learning/07_xml_arxml_json_and_toml.md` | reviewed |
| 08 | [Classes, data classes and type hints](01_learning/08_classes_dataclasses_and_type_hints.md) · [practice](04_practice/08_classes_dataclasses_and_type_hints.toml) | `01_learning/08_classes_dataclasses_and_type_hints.md` | reviewed |
| 09 | [Errors, logging and command-line tools](01_learning/09_errors_logging_and_command_line_tools.md) · [practice](04_practice/09_errors_logging_and_command_line_tools.toml) | `01_learning/09_errors_logging_and_command_line_tools.md` | reviewed |
| 10 | [Testing with pytest](01_learning/10_testing_with_pytest.md) · [practice](04_practice/10_testing_with_pytest.toml) | `01_learning/10_testing_with_pytest.md` | reviewed |
| 11 | [Hardware access and MicroPython](01_learning/11_hardware_access_and_micropython.md) · [practice](04_practice/11_hardware_access_and_micropython.toml) | `01_learning/11_hardware_access_and_micropython.md` | reviewed |

## Map
```mermaid
flowchart LR
    A["Environment<br/>02"] --> B["Language basics<br/>03 types, 04 functions"]
    B --> C["Files and data<br/>05 text, 06 bytes, 07 XML and JSON"]
    B --> D["Structure<br/>08 classes, 09 errors and tools"]
    C --> E["Build and SIL scripts<br/>01"]
    D --> E
    D --> F["Testing<br/>10"]
    C --> G["Hardware, MicroPython<br/>11"]
    F --> G
    classDef base fill:#e0e0e0,stroke:#666
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef use fill:#fff3b0,stroke:#a89120
    class A,B base
    class C,D,F srv
    class E,G use
```
*Note 01 shows the goal, so read it first for an overview and again after 09. For a first build script, 03, 05 and 09 are enough.*

## In the Reference Package
- `NeoSIL_Tools/Common_SIL` holds Python scripts that create a virtual ECU, patch its A2L and run post-configuration steps.
- Package pages: [NeoSIL_Tools](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/20_Simulation-Support/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
Self-written, small programs. Run command and expected output are in the comment at the top of the main file. They use the standard library only, except the tests (pytest) and the two files that were not run.

| Note | Files | Checked |
|---|---|---|
| 01 | [build_steps.py](02_example/01_build_and_sil_helper_scripts/build_steps.py) | run with Python 3.14 and 3.13 |
| 02 | [pyproject.toml](02_example/02_interpreter_environments_and_projects/pyproject.toml) · [hexinfo/\_\_init\_\_.py](02_example/02_interpreter_environments_and_projects/hexinfo/__init__.py) · [hexinfo/\_\_main\_\_.py](02_example/02_interpreter_environments_and_projects/hexinfo/__main__.py) · [hexinfo/core.py](02_example/02_interpreter_environments_and_projects/hexinfo/core.py) | run with Python 3.14 and 3.13; also with uv 0.11 |
| 03 | [frames.py](02_example/03_types_collections_and_loops/frames.py) | run with Python 3.14 and 3.13 |
| 04 | [main.py](02_example/04_functions_modules_and_scope/main.py) · [scaling.py](02_example/04_functions_modules_and_scope/scaling.py) | run with Python 3.14 and 3.13 |
| 05 | [log_report.py](02_example/05_files_paths_and_text/log_report.py) | run with Python 3.14 and 3.13 |
| 06 | [hexfile.py](02_example/06_bytes_struct_and_hex_files/hexfile.py) | run with Python 3.14 and 3.13 |
| 07 | [read_arxml.py](02_example/07_xml_arxml_json_and_toml/read_arxml.py) | run with Python 3.14 and 3.13 |
| 08 | [signals.py](02_example/08_classes_dataclasses_and_type_hints/signals.py) | run with Python 3.14 and 3.13; hints not checked with a type checker |
| 09 | [demo.py](02_example/09_errors_logging_and_command_line_tools/demo.py) · [checksize.py](02_example/09_errors_logging_and_command_line_tools/checksize.py) | run with Python 3.14 and 3.13 |
| 10 | [frame.py](02_example/10_testing_with_pytest/frame.py) · [test_frame.py](02_example/10_testing_with_pytest/test_frame.py) | 14 tests pass with pytest 9.2 on Python 3.14 |
| 11 | [line_reader.py](02_example/11_hardware_access_and_micropython/line_reader.py) | run with Python 3.14 and 3.13, with a fake port |
| 11 | [can_listen.py](02_example/11_hardware_access_and_micropython/can_listen.py) · [button_main.py](02_example/11_hardware_access_and_micropython/button_main.py) | **not run**, only compiled: python-can and a MicroPython board are missing |
