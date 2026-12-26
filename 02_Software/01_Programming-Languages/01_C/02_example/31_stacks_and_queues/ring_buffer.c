/* Purpose: an array stack and a ring buffer queue without dynamic memory.
 *          The queue is safe for one producer (interrupt) and one consumer (task).
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic ring_buffer.c -o ring_buffer
 * Expected output:
 *   stack: 30 20 10
 *   put A:1 B:1 C:1 D:1 E:0
 *   get A, then put F:1
 *   queue: B C D F, empty: 1
 *   counters after wrap: head=2 tail=2
 */
#include <limits.h>
#include <stdatomic.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#define STACK_SIZE 3u
#define RING_SIZE  4u                    /* must be a power of two */
#define RING_MASK  (RING_SIZE - 1u)
_Static_assert((RING_SIZE & RING_MASK) == 0u, "RING_SIZE: power of two");

typedef struct { int data[STACK_SIZE]; unsigned count; } Stack;
static bool Stack_Push(Stack *s, int value)
{
    if (s->count == STACK_SIZE) { return false; }          /* full */
    s->data[s->count++] = value;
    return true;
}

static bool Stack_Pop(Stack *s, int *value)
{
    if (s->count == 0u) { return false; }                  /* empty */
    *value = s->data[--s->count];
    return true;
}

typedef struct {
    uint8_t     data[RING_SIZE];
    atomic_uint head;                    /* written by the producer only */
    atomic_uint tail;                    /* written by the consumer only */
} Ring;
static bool Ring_Put(Ring *r, uint8_t value)
{
    unsigned head = atomic_load_explicit(&r->head, memory_order_relaxed);
    unsigned tail = atomic_load_explicit(&r->tail, memory_order_acquire);
    if (head - tail == RING_SIZE) { return false; }        /* full */
    r->data[head & RING_MASK] = value;
    atomic_store_explicit(&r->head, head + 1u, memory_order_release);
    return true;
}

static bool Ring_Get(Ring *r, uint8_t *value)
{
    unsigned tail = atomic_load_explicit(&r->tail, memory_order_relaxed);
    unsigned head = atomic_load_explicit(&r->head, memory_order_acquire);
    if (head == tail) { return false; }                    /* empty */
    *value = r->data[tail & RING_MASK];
    atomic_store_explicit(&r->tail, tail + 1u, memory_order_release);
    return true;
}

int main(void)
{
    Stack s = { .count = 0u };
    for (int i = 10; i <= 30; i += 10) { (void)Stack_Push(&s, i); }
    printf("stack:");
    for (int v; Stack_Pop(&s, &v); ) { printf(" %d", v); }
    static Ring r;
    atomic_init(&r.head, UINT_MAX - 2u); /* start just before the counters wrap */
    atomic_init(&r.tail, UINT_MAX - 2u);
    printf("\nput");
    for (int c = 'A'; c <= 'E'; c++) { printf(" %c:%d", c, Ring_Put(&r, (uint8_t)c)); }
    uint8_t byte;
    if (!Ring_Get(&r, &byte)) { return 1; }
    printf("\nget %c, then put F:%d\nqueue:", byte, Ring_Put(&r, (uint8_t)'F'));
    while (Ring_Get(&r, &byte)) { printf(" %c", byte); }
    printf(", empty: %d\n", !Ring_Get(&r, &byte));
    printf("counters after wrap: head=%u tail=%u\n", atomic_load(&r.head), atomic_load(&r.tail));
    return 0;
}
