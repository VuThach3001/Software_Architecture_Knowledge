"""Purpose : a package that starts with `python -m`; shows which environment it runs in.
Checked : Python 3.14 and 3.13; needs 3.11 or later. Also run with uv 0.11.
Run     : python -m hexinfo            (in the folder of pyproject.toml)
Or      : uv run --no-dev -m hexinfo   (creates .venv and uv.lock; the last line is then "yes")
Expected output:

    data bytes: 6
    module name: __main__
    package: hexinfo
    version is new enough: yes
    virtual environment: no
"""

import sys

from . import count_data_bytes

SAMPLE = """\
:0410000001020304E2
:02100400A5A5A0
:00000001FF
"""


def yes(value: bool) -> str:
    return "yes" if value else "no"


def main() -> int:
    print("data bytes:", count_data_bytes(SAMPLE))
    print("module name:", __name__)
    print("package:", __package__)
    print("version is new enough:", yes(sys.version_info >= (3, 11)))
    print("virtual environment:", yes(sys.prefix != sys.base_prefix))
    return 0


if __name__ == "__main__":
    sys.exit(main())
