"""A command-line tool: compares section sizes with a limit. demo.py shows how it behaves.

Results go to stdout, messages to stderr.
Exit code: 0 all sections fit, 1 a section is too large or the input is bad, 2 wrong command line.
"""

import argparse
import logging
import sys
from pathlib import Path

log = logging.getLogger("checksize")


class SizeFileError(Exception):
    """The size file cannot be used. The message is meant for the user."""


def read_sizes(path: Path) -> dict[str, int]:
    """Read lines such as `.text 0x1200`; empty lines and # comments are skipped."""
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as err:
        raise SizeFileError(f"cannot read {path.name}: {err.strerror}") from err
    sizes = {}
    for number, line in enumerate(text.splitlines(), start=1):
        line = line.partition("#")[0].strip()
        if not line:
            continue
        try:
            name, size = line.split()
            sizes[name] = int(size, 0)  # base 0: reads 4608 and 0x1200
        except ValueError as err:
            raise SizeFileError(f"{path.name}:{number}: expected 'name size'") from err
    log.info("%d sections read", len(sizes))
    return sizes


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(prog="checksize", description="Compare section sizes with a limit.")
    parser.add_argument("file", type=Path, help="text file with one 'name size' per line")
    parser.add_argument("--limit", type=lambda s: int(s, 0), required=True, help="largest size in bytes")
    parser.add_argument("-v", "--verbose", action="store_true", help="show progress messages")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    logging.basicConfig(
        level=logging.INFO if args.verbose else logging.WARNING,
        format="%(levelname)s %(name)s: %(message)s",
    )
    try:
        sizes = read_sizes(args.file)
    except SizeFileError as err:
        log.error("%s", err)
        return 1
    too_large = {name: size for name, size in sizes.items() if size > args.limit}
    for name, size in too_large.items():
        print(f"{name} {size} > {args.limit}")
    return 1 if too_large else 0


if __name__ == "__main__":
    sys.exit(main())
