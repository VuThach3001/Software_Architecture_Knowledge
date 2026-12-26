"""The code under test: a frame is a length byte, up to 8 data bytes and a check byte.

Checked : Python 3.14 with pytest 9.2; needs Python 3.11 or later and pytest 8 or later.
Run     : python -m pytest -q      (in this folder)
Expected: 14 passed
"""

import time
from pathlib import Path


class FrameError(ValueError):
    pass


def encode(data: bytes) -> bytes:
    if len(data) > 8:
        raise FrameError(f"{len(data)} data bytes, at most 8")
    body = bytes([len(data)]) + data
    return body + bytes([-sum(body) & 0xFF])


def decode(frame: bytes) -> bytes:
    if len(frame) < 2:
        raise FrameError("too short")
    if frame[0] > 8 or len(frame) != frame[0] + 2:
        raise FrameError("wrong length")
    if sum(frame) & 0xFF:
        raise FrameError("wrong check byte")
    return frame[1:-1]


def request(port, data: bytes, attempts: int = 3) -> bytes:
    """Send a frame and return the answer; try again when nothing or nonsense comes back."""
    for _ in range(attempts):
        port.write(encode(data))
        try:
            return decode(port.read(10))
        except FrameError:
            time.sleep(0.5)
    raise TimeoutError(f"no answer after {attempts} attempts")


def save(path: Path, frames: list[bytes]) -> None:
    path.write_text("".join(f"{f.hex()}\n" for f in frames), encoding="ascii", newline="\n")
