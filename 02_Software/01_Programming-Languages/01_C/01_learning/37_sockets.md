---
id: c-n-37-sockets
title: Sockets
kind: concept
packages: [NeoVBsw, configuration_output]
sources:
  ref:
    - { title: "POSIX.1-2017", section: "2.10 Sockets; getaddrinfo, accept, send, recv, shutdown", url: "https://pubs.opengroup.org/onlinepubs/9699919799/functions/V2_chap02.html" }
  code:
    - { package: NeoVBsw, path: "NeoVBsw" }
    - { package: configuration_output, path: "_neoout", symbols: [Xcp_Cfg.h, XcpOnEth_Cfg.h] }
status: reviewed
---

# Cornell Notes

## Topic: Sockets

### Cue Column
- Which calls does a server make, and which a client?
- Why does a server have two kinds of socket?
- What does it mean that TCP is a byte stream, and what must the program add?
- What do the return values >0, 0 and −1 of `recv` mean?
- Why do port and address need `htons` and `htonl`?
- When is UDP the better choice?
- How does one thread serve many clients?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant C as Client
    participant S as Server
    Note over S: socket, bind(port), listen
    C->>S: connect
    Note over S: accept returns a new descriptor
    C->>S: send "hello"
    S->>C: send "hello" (echo)
    C->>S: close
    Note over S: recv returns 0, close, back to accept
```
*A TCP conversation. The listening socket only takes new connections; the data runs over the descriptor from `accept`.*

**A socket is one end of a connection,** and in POSIX it is a file descriptor. `read`, `write`, `close` and `poll` work on it. The address
of a service is an IP address plus a *port*, a 16-bit number. Ports below 1024 are reserved for system services and usually
need special rights.

| | TCP (`SOCK_STREAM`) | UDP (`SOCK_DGRAM`) |
|---|---|---|
| Connection | Yes | No: `sendto`, `recvfrom` |
| Lost or swapped data | Repaired | Not repaired, not reported |
| Unit | Bytes without borders | Whole messages |
| Good for | Files, commands, web | Cyclic values, discovery, many receivers |

For a value that is sent again every 10 ms, UDP is often better: TCP would repeat an old value and hold back the new one.

**TCP has no messages.** This is the most frequent beginner's mistake. Two calls of `send` with 100 bytes can arrive as one `recv` of
200, or as 60 and 140. On a local test it nearly always looks right. The program must mark its messages itself: a fixed
length, a length field in front, or a separator such as a line end. And both calls may do only part of the work:

| Result | `recv` | `send` |
|---|---|---|
| > 0 | So many bytes, perhaps fewer than wanted | So many bytes taken over, repeat with the rest |
| 0 | The other side has finished sending | – |
| −1 | Error in `errno` | Error in `errno` |

![Two messages travel as one stream of bytes. The length in front of each message lets the receiver find the borders.](assets/37_sockets-stream.svg)
*TCP keeps the order of the bytes, not the borders of the messages. The length in front brings the borders back.*

`send` succeeds when the kernel has the data. It does not say that the other program has read it.

**Byte order.** Network headers are big-endian. `htons` and `htonl` convert 16-bit and 32-bit values from the CPU's order, `ntohs` and `ntohl` go
back. The same care applies to your own data: send defined bytes, never a whole `struct` with padding.

**Addresses.** `getaddrinfo` turns a name and a port into a list of ready address structures, for IPv4 and IPv6. It replaces
`gethostbyname`, `inet_addr` and filling `sockaddr_in` by hand. Its errors go to `gai_strerror`, not to `perror`.

**Server details**
- `INADDR_ANY` accepts connections on all network interfaces, `INADDR_LOOPBACK` only from the same machine. Start with loopback.
- `SO_REUSEADDR` before `bind` avoids "address already in use" after a restart, when old connections are still in the state TIME_WAIT.
- The number in `listen` is a hint for the length of the queue of connections that wait for `accept`. It does not limit the number of clients.
- Close the accepted descriptor after each client, not the listening one.

**Many clients.** `accept` and `recv` block. Solutions are one process or thread per client, or one loop with `poll`, which reports the
descriptors that are ready. A small system usually takes the loop: one stack, no locks.

**Ending.** `shutdown(fd, SHUT_WR)` says "I have finished sending" and still allows reading. `close` releases the descriptor. They are
different: `shutdown` with `SHUT_RDWR` does *not* free it. Writing to a closed connection raises `SIGPIPE`; use the flag
`MSG_NOSIGNAL` and test the result.

> [!WARNING]
> Everything from the network is untrusted. Check each length before you copy, limit waiting times, and use TLS from a tested library if
> the content matters.

#### 2. In the Reference Package
The networks are signal-based: CAN, FlexRay and LIN. Sockets would need more modules: an Ethernet interface, TCP/IP and a socket
adaptor. For the virtual ECU, `NeoVBsw` has Ethernet stubs
([Classic versus Adaptive Platform](../../../19_AUTOSAR/01_Layered-Architecture/01_learning/04_classic_vs_adaptive.md)).

The layers do a similar job there: the software sends a PDU by its number, and the modules below know the bus and the frame
([PDU concept and stack overview](../../../19_AUTOSAR/08_Communication-Stack/01_learning/01_pdu_concept_and_stack_overview.md)).

#### 3. Worked Example
**An echo service on one machine:** [echo_server.c](../02_example/37_sockets/echo_server.c) and
[echo_client.c](../02_example/37_sockets/echo_client.c). Not compiled yet: needs Linux. The part that beginners leave out is the send loop:

```c
while (len > 0u) {
    ssize_t n = send(fd, buf, len, MSG_NOSIGNAL);
    if (n == -1) { perror("send"); return false; }
    buf += n;
    len -= (size_t)n;
}
```

**Port 5000 on the wire.** 5000 = 0x1388. In network order the bytes are 13, 88. A little-endian PC stores 88, 13. Without
`htons` the network reads 0x8813, so the server listens on port 34,835, and no client finds it. `INADDR_LOOPBACK` is 0x7F000001,
the bytes 127, 0, 0, 1.

**A length field.** Each message starts with two bytes for its length, high byte first. To send "hello": 00 05 68 65 6C 6C 6F, seven bytes. The
receiver reads exactly 2 bytes, computes 5, checks it against its buffer size and then reads exactly 5 more, in a loop each time.

#### 4. Elsewhere

| Environment | Interface |
|---|---|
| Windows | Winsock: `WSAStartup` first, `closesocket`, errors from `WSAGetLastError` |
| lwIP (small devices) | Socket API with an RTOS, or a callback API without one |
| Python | `socket`, `asyncio` |
| Linux, CAN bus | SocketCAN: CAN frames through the same calls |
| AUTOSAR Classic with Ethernet | Socket adaptor between PDUs and TCP or UDP |
| Same machine | `AF_UNIX`: a file name instead of address and port |

MISRA C has no rule for sockets, but Dir 4.7 applies: test the error information of every call.

**Related**
- [33 Processes and IPC](33_processes_and_ipc.md) · [34 Signals](34_signals.md) · [36 Thread synchronisation](36_thread_synchronization.md) · [15 Packing data and bit-fields](15_packing_data_and_bit_fields.md)

### Summary Section
(I write this part myself, from memory, after practising.)
