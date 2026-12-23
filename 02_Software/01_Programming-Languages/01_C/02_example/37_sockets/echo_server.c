/* Purpose: a TCP server on the local machine that sends back what it receives.
 *          It serves one client after the other (iterative server).
 * Not compiled yet: needs Linux (or another POSIX system).
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic echo_server.c -o echo_server
 * Run:     ./echo_server      (stop with Ctrl-C), then start echo_client
 * Expected output with one run of echo_client:
 *   listening on 127.0.0.1:5000
 *   client done, 5 bytes
 */
#define _POSIX_C_SOURCE 200809L          /* show POSIX names with -std=c11 */
#include <arpa/inet.h>
#include <netinet/in.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/socket.h>
#include <sys/types.h>
#include <unistd.h>

static bool send_all(int fd, const char *buf, size_t len)
{
    while (len > 0u) {
        ssize_t n = send(fd, buf, len, MSG_NOSIGNAL);   /* no SIGPIPE */
        if (n == -1) { perror("send"); return false; }
        buf += n;
        len -= (size_t)n;
    }
    return true;
}

static void serve(int client)
{
    char buf[256];
    size_t total = 0u;
    ssize_t n;
    while ((n = recv(client, buf, sizeof buf, 0)) > 0) {  /* 0: peer closed */
        if (!send_all(client, buf, (size_t)n)) { return; }
        total += (size_t)n;
    }
    if (n == -1) { perror("recv"); }
    printf("client done, %zu bytes\n", total);
}

int main(void)
{
    struct sockaddr_in addr = { 0 };
    const int on = 1;
    addr.sin_family = AF_INET;
    addr.sin_port = htons(5000);                        /* network byte order */
    addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);      /* this machine only */

    int listener = socket(AF_INET, SOCK_STREAM, 0);
    if (listener == -1) { perror("socket"); return EXIT_FAILURE; }
    (void)setsockopt(listener, SOL_SOCKET, SO_REUSEADDR, &on, sizeof on);
    if (bind(listener, (const struct sockaddr *)&addr, sizeof addr) == -1 ||
        listen(listener, 5) == -1) {
        perror("bind/listen");
        return EXIT_FAILURE;
    }
    puts("listening on 127.0.0.1:5000");
    for (;;) {
        int client = accept(listener, NULL, NULL);      /* a new descriptor */
        if (client == -1) { perror("accept"); continue; }
        serve(client);
        (void)close(client);             /* the listener stays open */
    }
}
