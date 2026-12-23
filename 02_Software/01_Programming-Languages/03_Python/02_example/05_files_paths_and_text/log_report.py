r"""Purpose : count warnings in a build log with a regular expression; encodings and line endings.
Checked : Python 3.14 and 3.13; needs 3.11 or later. Standard library only.
Run     : python log_report.py
Expected output:

    logs found: ['build/can.log', 'build/os.log']
    3  W101  unused variable
    1  W205  missing newline at end of file
    first error: os.c:42: undefined name 'TickCount'
    bytes on disk: b'one\ntwo\n'
    text  : '25 °C'
    utf-8 : 6 bytes, latin-1: 5 bytes
    wrong encoding, no error: '25 Â°C'
    wrong encoding, error   : UnicodeDecodeError
    with replacement: '25 \ufffdC'
"""

import re
import tempfile
from collections import Counter
from collections.abc import Iterator
from pathlib import Path

LINE = re.compile(
    r"(?P<file>[\w.]+):(?P<line>\d+): (?P<kind>warning|error) (?P<code>[WE]\d+): (?P<text>.+)"
)
CAN_LOG = """\
compile can.c
can.c:10: warning W101: unused variable
can.c:88: warning W205: missing newline at end of file
done
"""
OS_LOG = """\
os.c:12: warning W101: unused variable
os.c:42: error E007: undefined name 'TickCount'
os.c:57: warning W101: unused variable
"""


def messages(path: Path) -> Iterator[re.Match[str]]:
    """Read line by line, so that a log of any size needs little memory."""
    with path.open(encoding="utf-8", errors="replace") as file:
        for line in file:
            if match := LINE.fullmatch(line.rstrip("\n")):
                yield match


def main() -> None:
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        (root / "build").mkdir()
        (root / "build" / "can.log").write_text(CAN_LOG, encoding="utf-8")
        (root / "build" / "os.log").write_text(OS_LOG, encoding="utf-8")

        logs = sorted(root.rglob("*.log"))  # sorted: the file system gives any order
        print("logs found:", [p.relative_to(root).as_posix() for p in logs])
        found = [m for log in logs for m in messages(log)]

        warnings = Counter((m["code"], m["text"]) for m in found if m["kind"] == "warning")
        for (code, text), number in warnings.most_common():
            print(f"{number}  {code}  {text}")
        first = next(m for m in found if m["kind"] == "error")
        print(f"first error: {first['file']}:{first['line']}: {first['text']}")

        out = root / "list.txt"
        out.write_text("one\ntwo\n", encoding="utf-8", newline="\n")
        print("bytes on disk:", out.read_bytes())

    text = "25 °C"
    utf8, latin = text.encode("utf-8"), text.encode("latin-1")
    print("text  :", repr(text))
    print(f"utf-8 : {len(utf8)} bytes, latin-1: {len(latin)} bytes")
    print(f"wrong encoding, no error: '{utf8.decode('latin-1')}'")
    try:
        latin.decode("utf-8")
    except UnicodeDecodeError as err:
        print("wrong encoding, error   :", type(err).__name__)
    print("with replacement:", ascii(latin.decode("utf-8", errors="replace")))


if __name__ == "__main__":
    main()
