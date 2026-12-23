/* Purpose: a bounded queue between two threads: one mutex for the data and two
 *          condition variables, "not empty" and "not full".
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic -pthread blocking_queue.c -o blocking_queue
 * Expected output:
 *   received 100 items, sum 5050, highest fill level 4 or less: yes
 */
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>

#define CAPACITY 4u
#define ITEMS    100

static struct {
    int             data[CAPACITY];
    unsigned        first, count, max_count;
    pthread_mutex_t lock;
    pthread_cond_t  not_empty, not_full;
} q = { .lock = PTHREAD_MUTEX_INITIALIZER,
        .not_empty = PTHREAD_COND_INITIALIZER, .not_full = PTHREAD_COND_INITIALIZER };

static void put(int value)
{
    pthread_mutex_lock(&q.lock);
    while (q.count == CAPACITY) { pthread_cond_wait(&q.not_full, &q.lock); }
    q.data[(q.first + q.count) % CAPACITY] = value;
    q.count++;
    if (q.count > q.max_count) { q.max_count = q.count; }
    pthread_cond_signal(&q.not_empty);
    pthread_mutex_unlock(&q.lock);
}

static int get(void)
{
    pthread_mutex_lock(&q.lock);
    while (q.count == 0u) { pthread_cond_wait(&q.not_empty, &q.lock); }
    int value = q.data[q.first];
    q.first = (q.first + 1u) % CAPACITY;
    q.count--;
    pthread_cond_signal(&q.not_full);
    pthread_mutex_unlock(&q.lock);
    return value;
}

static void *producer(void *arg)
{
    (void)arg;
    for (int i = 1; i <= ITEMS; i++) { put(i); }
    return NULL;
}

int main(void)
{
    pthread_t id;
    int sum = 0;
    if (pthread_create(&id, NULL, producer, NULL) != 0) {
        fputs("pthread_create failed\n", stderr);
        return EXIT_FAILURE;
    }
    for (int i = 0; i < ITEMS; i++) { sum += get(); }
    (void)pthread_join(id, NULL);
    printf("received %d items, sum %d, highest fill level %u or less: %s\n",
           ITEMS, sum, CAPACITY, q.max_count <= CAPACITY ? "yes" : "no");
    return 0;
}
