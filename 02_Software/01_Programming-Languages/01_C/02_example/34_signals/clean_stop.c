/* Purpose: stop a program cleanly on Ctrl-C (SIGINT) or SIGTERM. The handler
 *          only sets a flag; the main loop does the real work.
 * Not compiled yet: needs Linux (or another POSIX system).
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic clean_stop.c -o clean_stop
 * Expected output after Ctrl-C (the terminal may show ^C first):
 *   waiting, press Ctrl-C
 *   signal 2: closing files, bye
 */
#define _POSIX_C_SOURCE 200809L          /* show POSIX names with -std=c11 */
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>

static volatile sig_atomic_t stop_signal = 0;

static void on_stop(int sig)
{
    stop_signal = sig;                   /* nothing else: no printf, no free */
}

int main(void)
{
    struct sigaction action = { 0 };
    sigset_t blocked;
    sigset_t previous;

    action.sa_handler = on_stop;
    (void)sigemptyset(&action.sa_mask);
    action.sa_flags = 0;                 /* blocking calls return with EINTR */
    if (sigaction(SIGINT, &action, NULL) == -1 ||
        sigaction(SIGTERM, &action, NULL) == -1) {
        perror("sigaction");
        return EXIT_FAILURE;
    }

    /* Hold both signals back, so that none can slip in between the test of
     * the flag and the wait. sigsuspend() lets them in while it waits. */
    (void)sigemptyset(&blocked);
    (void)sigaddset(&blocked, SIGINT);
    (void)sigaddset(&blocked, SIGTERM);
    if (sigprocmask(SIG_BLOCK, &blocked, &previous) == -1) {
        perror("sigprocmask");
        return EXIT_FAILURE;
    }

    puts("waiting, press Ctrl-C");
    while (stop_signal == 0) {
        (void)sigsuspend(&previous);     /* always returns -1 with EINTR */
    }
    printf("signal %d: closing files, bye\n", (int)stop_signal);
    return EXIT_SUCCESS;
}
