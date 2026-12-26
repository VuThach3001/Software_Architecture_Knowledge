r"""Purpose : read lines from a port that delivers pieces; the port here is a fake, so no board is needed.
Checked : Python 3.14 and 3.13; needs 3.11 or later. Standard library only.
Run     : python line_reader.py
Expected output:

    pieces: [b'T=2', b'1.5\nT=', b'', b'22.0\n', b'junk\nT=2']
    21.5
    22.0
    skipped: b'junk'
    no complete line within 0.3 s, rest: b'T=2'

With a real port (needs pySerial and a board, not run here):

    import serial
    port = serial.Serial("COM3", 115200, timeout=0.1)
"""

import time
from collections.abc import Callable, Iterator
from typing import Protocol


class Port(Protocol):
    """The one method that this program needs; serial.Serial has it too."""

    def read(self, size: int = 1) -> bytes: ...


class FakePort:
    """Gives one prepared piece per call, then nothing, like a port whose read timeout expires."""

    def __init__(self, pieces: list[bytes], wait: Callable[[float], None]):
        self._pieces = iter(pieces)
        self._wait = wait

    def read(self, size: int = 1) -> bytes:
        piece = next(self._pieces, b"")
        if not piece:
            self._wait(0.1)
        return piece  # simplified: a real port never returns more than `size` bytes


class FakeClock:
    """Time that moves only when somebody waits, so that the demo is fast and always the same."""

    def __init__(self) -> None:
        self.now = 0.0

    def __call__(self) -> float:
        return self.now

    def sleep(self, seconds: float) -> None:
        self.now += seconds


def lines(port: Port, limit: float, clock: Callable[[], float] = time.monotonic) -> Iterator[bytes]:
    """Yield complete lines. Raise TimeoutError when none arrives within `limit` seconds."""
    buffer = bytearray()
    deadline = clock() + limit
    while clock() < deadline:
        buffer += port.read(64)
        while (end := buffer.find(b"\n")) >= 0:
            yield bytes(buffer[:end])
            del buffer[: end + 1]
            deadline = clock() + limit
    raise TimeoutError(f"no complete line within {limit} s, rest: {bytes(buffer)}")


def main() -> None:
    pieces = [b"T=2", b"1.5\nT=", b"", b"22.0\n", b"junk\nT=2"]
    print("pieces:", pieces)
    clock = FakeClock()
    try:
        for line in lines(FakePort(pieces, clock.sleep), limit=0.3, clock=clock):
            name, _, value = line.partition(b"=")
            if name == b"T":
                print(float(value))
            else:
                print("skipped:", line)
    except TimeoutError as err:
        print(err)


if __name__ == "__main__":
    main()
