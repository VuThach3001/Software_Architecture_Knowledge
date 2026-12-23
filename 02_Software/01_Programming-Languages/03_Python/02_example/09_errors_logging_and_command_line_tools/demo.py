"""Purpose : start a command-line tool as a build script does, and look at its three outputs.
Checked : Python 3.14 and 3.13; needs 3.11 or later. Standard library only.
Run     : python demo.py
Expected output:

    fits: exit 0
      err: INFO checksize: 2 sections read
    too large: exit 1
      out: .text 4608 > 4096
    bad line: exit 1
      err: ERROR checksize: bad.txt:2: expected 'name size'
    no file: exit 1
      err: ERROR checksize: cannot read none.txt: No such file or directory
    no limit: exit 2
      err: checksize: error: the following arguments are required: --limit
    slow tool: stopped after the time limit
    cleaned up: True
"""

import subprocess
import sys
import tempfile
from pathlib import Path

TOOL = Path(__file__).with_name("checksize.py")


def show(title: str, *args: str | Path) -> None:
    command = [sys.executable, TOOL, *args]  # a list: no shell, no quoting problems
    result = subprocess.run(command, capture_output=True, encoding="utf-8", timeout=30)
    print(f"{title}: exit {result.returncode}")
    for name, text in (("out", result.stdout), ("err", result.stderr)):
        if text:
            print(f"  {name}: {text.splitlines()[-1]}")


def main() -> None:
    with tempfile.TemporaryDirectory() as folder:
        good, bad = Path(folder, "good.txt"), Path(folder, "bad.txt")
        good.write_text("# name size\n.text 0x1200\n.data 512\n", encoding="utf-8")
        bad.write_text(".text 0x1200\n.data\n", encoding="utf-8")
        show("fits", good, "--limit", "0x2000", "--verbose")
        show("too large", good, "--limit", "4096")
        show("bad line", bad, "--limit", "4096")
        show("no file", Path(folder, "none.txt"), "--limit", "4096")
        show("no limit", good)

    try:
        subprocess.run([sys.executable, "-c", "import time; time.sleep(30)"], timeout=0.5)
    except subprocess.TimeoutExpired:
        print("slow tool: stopped after the time limit")
    print("cleaned up:", not Path(folder).exists())


if __name__ == "__main__":
    main()
