/* Purpose: start threads with their own argument structure, join them and
 *          collect the results. No data is shared, so no lock is needed.
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic -pthread parallel_sum.c -o parallel_sum
 * Expected output:
 *   thread 0:    1.. 250 -> 31375
 *   thread 1:  251.. 500 -> 93875
 *   thread 2:  501.. 750 -> 156375
 *   thread 3:  751..1000 -> 218875
 *   total 500500
 */
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define THREADS 4u
#define LAST    1000u

typedef struct {
    uint32_t first, last;                /* input, written before the start */
    uint32_t sum;                        /* result, read after the join     */
} Job;

static void *sum_range(void *arg)
{
    Job *job = arg;
    uint32_t sum = 0u;
    for (uint32_t i = job->first; i <= job->last; i++) { sum += i; }
    job->sum = sum;
    return NULL;
}

/* pthread functions return the error number; they do not set errno. */
static void check(int err, const char *what)
{
    if (err != 0) {
        fprintf(stderr, "%s: %s\n", what, strerror(err));
        exit(EXIT_FAILURE);
    }
}

int main(void)
{
    pthread_t id[THREADS];
    Job job[THREADS];                    /* lives until all threads are joined */
    const uint32_t part = LAST / THREADS;
    uint32_t total = 0u;

    for (unsigned t = 0u; t < THREADS; t++) {
        job[t] = (Job){ .first = t * part + 1u, .last = (t + 1u) * part };
        check(pthread_create(&id[t], NULL, sum_range, &job[t]), "pthread_create");
    }
    for (unsigned t = 0u; t < THREADS; t++) {
        check(pthread_join(id[t], NULL), "pthread_join");
        printf("thread %u: %4u..%4u -> %u\n", t, (unsigned)job[t].first,
               (unsigned)job[t].last, (unsigned)job[t].sum);
        total += job[t].sum;
    }
    printf("total %u\n", (unsigned)total);
    return 0;
}
