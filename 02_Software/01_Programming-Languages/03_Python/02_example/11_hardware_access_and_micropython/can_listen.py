"""Purpose : two bus objects on the virtual CAN interface of python-can; no CAN hardware is needed.
Checked : NOT RUN. Only the syntax was compiled, because python-can is not installed here.
Run     : uv run can_listen.py      (uv then fetches python-can for this script only)
Expected output (from the documentation, not observed):

    0x123 11 22 33
    nothing within 0.2 s
"""
# /// script
# requires-python = ">=3.11"
# dependencies = ["python-can>=4.4"]
# ///

import can


def main() -> None:
    with (
        can.Bus("demo", interface="virtual") as sender,
        can.Bus("demo", interface="virtual") as listener,
    ):
        sender.send(can.Message(arbitration_id=0x123, data=[0x11, 0x22, 0x33], is_extended_id=False))
        for _ in range(2):
            message = listener.recv(timeout=0.2)  # None when the time is over
            if message is None:
                print("nothing within 0.2 s")
            else:
                print(f"{message.arbitration_id:#x}", message.data.hex(" "))


if __name__ == "__main__":
    main()
