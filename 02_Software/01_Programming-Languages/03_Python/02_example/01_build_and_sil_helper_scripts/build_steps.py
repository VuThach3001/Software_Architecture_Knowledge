"""Purpose : run build steps in order, stop at the first failure, write files only when they change.
Checked : Python 3.14 and 3.13; needs 3.11 or later. Standard library only.
Run     : python build_steps.py
Expected output:

    first run : settings.h written
    second run: settings.h unchanged
    settings  : ok
    patch     : ok
    compile   : failed with exit code 3
    package   : skipped
    the script would end with exit code 3
    missing value: BUILD_ID
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

TEMPLATE = '#define SW_VERSION "@VERSION@"\n#define TARGET_NAME "@TARGET@"\n'


def fill(template: str, values: dict[str, str]) -> str:
    """Replace every @NAME@. An unknown name raises KeyError instead of staying in the file."""
    return re.sub(r"@([A-Z_]+)@", lambda m: values[m[1]], template)


def write_if_changed(path: Path, text: str) -> bool:
    """Keep the old file, and with it the old file time, when the content is the same."""
    data = text.encode("utf-8")
    if path.exists() and path.read_bytes() == data:
        return False
    path.write_bytes(data)
    return True


def run_steps(steps: list[tuple[str, list[str]]]) -> int:
    """Return 0, or the exit code of the first step that failed."""
    failed = 0
    for name, command in steps:
        if failed:
            print(f"{name:<10}: skipped")
            continue
        result = subprocess.run(command, capture_output=True, text=True, timeout=60)
        if result.returncode == 0:
            print(f"{name:<10}: ok")
        else:
            failed = result.returncode
            print(f"{name:<10}: failed with exit code {failed}")
    return failed


def fake_tool(exit_code: int) -> list[str]:
    """Stands for a real tool: a second interpreter that only returns an exit code."""
    return [sys.executable, "-c", f"import sys; sys.exit({exit_code})"]


def main() -> int:
    values = {"VERSION": "1.4.0", "TARGET": "vecu"}
    with tempfile.TemporaryDirectory() as folder:
        header = Path(folder) / "settings.h"
        for run in ("first run ", "second run"):
            changed = write_if_changed(header, fill(TEMPLATE, values))
            print(f"{run}: {header.name} {'written' if changed else 'unchanged'}")

    code = run_steps([
        ("settings", fake_tool(0)),
        ("patch", fake_tool(0)),
        ("compile", fake_tool(3)),
        ("package", fake_tool(0)),
    ])
    print("the script would end with exit code", code)

    try:
        fill("@BUILD_ID@", values)
    except KeyError as err:
        print("missing value:", err.args[0])
    return 0  # a real build script returns `code` here


if __name__ == "__main__":
    sys.exit(main())
