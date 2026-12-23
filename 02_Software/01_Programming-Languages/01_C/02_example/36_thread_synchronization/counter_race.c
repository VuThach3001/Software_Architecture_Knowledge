/* Purpose: two threads increment three counters: a volatile one (a data race,
 *          here on purpose), one under a mutex and an atomic one.
 * Build:   gcc -std=c11 -O2 -Wall -Wextra -Wpedantic -pthread counter_race.c -o counter_race
 * Expected output (the first number changes from run to run):
 *   volatile: usually below 2000000
 *   mutex:    2000000
 *   atomic:   2000000
 */
#include <pthread.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>

#define ROUNDS 1000000L

static volatile long   n_volatile;       /* WRONG: undefined behaviour */
static long            n_mutex;
static atomic_long     n_atomic;
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;

static void *count(void *arg)
{
    (void)arg;
    for (long i = 0; i < ROUNDS; i++) {
        n_volatile++;
        (void)pthread_mutex_lock(&lock);
        n_mutex++;
        (void)pthread_mutex_unlock(&lock);
        atomic_fetch_add(&n_atomic, 1);
    }
    return NULL;
}

int main(void)
{
    pthread_t a, b;
    if (pthread_create(&a, NULL, count, NULL) != 0 ||
        pthread_create(&b, NULL, count, NULL) != 0) {
        fputs("pthread_create failed\n", stderr);
        return EXIT_FAILURE;
    }
    (void)pthread_join(a, NULL);
    (void)pthread_join(b, NULL);
    printf("volatile: %ld\nmutex:    %ld\natomic:   %ld\n",
           n_volatile, n_mutex, atomic_load(&n_atomic));
    return 0;
}
