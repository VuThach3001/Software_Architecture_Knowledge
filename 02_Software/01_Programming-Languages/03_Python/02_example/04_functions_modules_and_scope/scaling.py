"""A module: its top level runs once, at the first import. Used by main.py."""

print("scaling: top level runs")

_calls = 0  # the underscore says: private to this module


def to_physical(raw: int, *, factor: float = 1.0, offset: float = 0.0) -> float:
    """Factor and offset can be given only by name, so they cannot be swapped."""
    global _calls
    _calls += 1
    return raw * factor + offset


def calls() -> int:
    return _calls


if __name__ == "__main__":
    print("self-check:", to_physical(100, factor=0.5, offset=-40) == 10.0)
