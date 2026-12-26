"""Tests for frame.py: a table, an expected error, a fixture with a fake port, a temporary file."""

import pytest

import frame
from frame import FrameError, decode, encode, request, save


class FakePort:
    """Stands for a serial port: gives prepared answers and remembers what was sent."""

    def __init__(self, *answers: bytes):
        self.answers = list(answers)
        self.sent: list[bytes] = []

    def write(self, data: bytes) -> None:
        self.sent.append(data)

    def read(self, size: int) -> bytes:
        return self.answers.pop(0)[:size] if self.answers else b""


@pytest.fixture
def no_sleep(monkeypatch):
    """Replace the waiting time; pytest puts the real function back after the test."""
    waits = []
    monkeypatch.setattr(frame.time, "sleep", waits.append)
    return waits


@pytest.mark.parametrize("data", [b"", b"\x00", b"\xff" * 8], ids=["empty", "zero", "full"])
def test_round_trip(data):
    assert decode(encode(data)) == data


def test_known_bytes():  # a round trip alone would not see the same mistake in both functions
    assert encode(b"\x10\x20") == bytes.fromhex("02 10 20 ce")


@pytest.mark.parametrize(
    ("raw", "message"),
    [
        ("", "too short"),
        ("00", "too short"),
        ("02 10 ce", "wrong length"),
        ("09 00 00 00 00 00 00 00 00 00 f7", "wrong length"),
        ("02 10 20 cf", "wrong check byte"),
    ],
)
def test_bad_frames(raw, message):
    with pytest.raises(FrameError, match=message):
        decode(bytes.fromhex(raw))


def test_too_much_data():
    with pytest.raises(FrameError, match="at most 8"):
        encode(bytes(9))


def test_request_answers_at_once(no_sleep):
    port = FakePort(encode(b"\x01"))
    assert request(port, b"\x22") == b"\x01"
    assert port.sent == [encode(b"\x22")]
    assert no_sleep == []


def test_request_tries_again(no_sleep):
    port = FakePort(b"", b"\xff\xff", encode(b"\x01"))
    assert request(port, b"\x22") == b"\x01"
    assert len(port.sent) == 3
    assert no_sleep == [0.5, 0.5]


def test_request_gives_up(no_sleep):
    with pytest.raises(TimeoutError, match="3 attempts"):
        request(FakePort(), b"\x22")


def test_save(tmp_path):
    target = tmp_path / "frames.txt"
    save(target, [encode(b"\x01"), encode(b"")])
    assert target.read_bytes() == b"0101fe\n0000\n"
