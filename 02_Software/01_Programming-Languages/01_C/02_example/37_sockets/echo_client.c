/* Purpose: connect to echo_server, send five bytes and print the answer.
 * Not compiled yet: needs Linux (or another POSIX system).
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic echo_client.c -o echo_client
 * Run:     start echo_server first, then ./echo_client
 * Expected output:
 *   answer: hello
 */
#define _POSIX_C_SOURCE 200809L          /* show POSIX names with -std=c11 */
#include <netdb.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/socket.h>
#include <sys/types.h>
#include <unistd.h>

/* Try every address that the name resolves to; -1 if none answers. */
static int connect_to(const char *host, const char *port)
{
    struct addrinfo hints = { 0 };
    struct addrinfo *list;
    int fd = -1;
    hints.ai_family = AF_UNSPEC;         /* IPv4 or IPv6 */
    hints.ai_socktype = SOCK_STREAM;     /* TCP */
    int err = getaddrinfo(host, port, &hints, &list);
    if (err != 0) {
        fprintf(stderr, "getaddrinfo: %s\n", gai_strerror(err));
        return -1;
    }
    for (const struct addrinfo *a = list; a != NULL && fd == -1; a = a->ai_next) {
        fd = socket(a->ai_family, a->ai_socktype, a->ai_protocol);
        if (fd != -1 && connect(fd, a->ai_addr, a->ai_addrlen) == -1) {
            (void)close(fd);
            fd = -1;
        }
    }
    freeaddrinfo(list);
    return fd;
}

int main(void)
{
    static const char text[] = "hello";
    const size_t len = sizeof text - 1u; /* without the final '\0' */
    char answer[sizeof text] = "";
    size_t got = 0u;

    int fd = connect_to("127.0.0.1", "5000");
    if (fd == -1) { fputs("no connection\n", stderr); return EXIT_FAILURE; }
    if (send(fd, text, len, MSG_NOSIGNAL) != (ssize_t)len) {
        perror("send");
        return EXIT_FAILURE;
    }
    while (got < len) {                  /* TCP may deliver it in pieces */
        ssize_t n = recv(fd, answer + got, len - got, 0);
        if (n <= 0) { fputs("connection ended early\n", stderr); return EXIT_FAILURE; }
        got += (size_t)n;
    }
    printf("answer: %s\n", answer);
    (void)close(fd);
    return EXIT_SUCCESS;
}
