"""The work, without any input or output, so that it is easy to test."""


def count_data_bytes(text: str) -> int:
    """Add up the length fields of all data records (type 00)."""
    records = (line.strip() for line in text.splitlines())
    return sum(int(r[1:3], 16) for r in records if r.startswith(":") and r[7:9] == "00")
