/* Purpose: a parent process sends bytes through a pipe to a child process,
 *          then waits for the child and checks how it ended.
 * Not compiled yet: needs Linux (or another POSIX system).
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic pipe_child.c -o pipe_child
 * Expected output:
 *   child: 4 bytes, sum 100
 *   parent: child exited with 0
 */
#define _POSIX_C_SOURCE 200809L          /* show POSIX names with -std=c11 */
#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>

static int child_main(int fd)
{
    uint8_t buf[16];
    unsigned count = 0u;
    unsigned sum = 0u;
    ssize_t n;
    while ((n = read(fd, buf, sizeof buf)) > 0) {   /* 0: all writers closed */
        for (ssize_t i = 0; i < n; i++) { sum += buf[i]; }
        count += (unsigned)n;
    }
    printf("child: %u bytes, sum %u\n", count, sum);
    return (n == 0 && fflush(stdout) == 0) ? EXIT_SUCCESS : EXIT_FAILURE;
}

int main(void)
{
    static const uint8_t data[] = { 10u, 20u, 30u, 40u };
    int fd[2];                           /* fd[0]: read end, fd[1]: write end */
    if (pipe(fd) == -1) { perror("pipe"); return EXIT_FAILURE; }

    pid_t pid = fork();
    if (pid == -1) { perror("fork"); return EXIT_FAILURE; }
    if (pid == 0) {
        (void)close(fd[1]);              /* or read() would never return 0 */
        _exit(child_main(fd[0]));        /* do not run the parent's atexit */
    }

    (void)close(fd[0]);
    if (write(fd[1], data, sizeof data) != (ssize_t)sizeof data) { perror("write"); }
    (void)close(fd[1]);                  /* end of data for the child */

    int status;
    while (waitpid(pid, &status, 0) == -1) {
        if (errno != EINTR) { perror("waitpid"); return EXIT_FAILURE; }
    }
    if (WIFEXITED(status)) {
        printf("parent: child exited with %d\n", WEXITSTATUS(status));
    } else if (WIFSIGNALED(status)) {
        printf("parent: child killed by signal %d\n", WTERMSIG(status));
    }
    return EXIT_SUCCESS;
}
