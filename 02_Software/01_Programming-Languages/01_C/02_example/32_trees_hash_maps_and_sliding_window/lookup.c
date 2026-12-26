/* Purpose: a fixed-size hash map from CAN id to signal index (open addressing,
 *          linear probing) with two hash functions, and a moving average that
 *          needs one addition and one subtraction per sample.
 * Build:   gcc -std=c11 -Wall -Wextra -Wpedantic lookup.c -o lookup
 * Expected output:
 *   low bits:       100:1 108:2 110:3 118:4 120:5  miss 200:6
 *   multiplicative: 100:1 108:2 110:1 118:4 120:1  miss 200:2
 *   mean of 4: 10 15 20 25 35
 */
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#define MAP_BITS 3u
#define MAP_SIZE (1u << MAP_BITS)
#define WINDOW   4u

typedef uint32_t (*HashFn)(uint32_t key);
typedef struct { uint32_t key; uint8_t value; bool used; } Slot;
typedef struct { Slot slot[MAP_SIZE]; HashFn hash; } Map;

static uint32_t hash_low(uint32_t key)  { return key & (MAP_SIZE - 1u); }
static uint32_t hash_mult(uint32_t key) { return (uint32_t)(key * UINT32_C(2654435769)) >> (32u - MAP_BITS); }

/* Slot of the key, or the first free slot, or NULL if the key is absent and
 * the table is full. *probes counts the slots that were looked at. */
static Slot *Map_Find(Map *m, uint32_t key, unsigned *probes)
{
    uint32_t i = m->hash(key);
    for (*probes = 1u; *probes <= MAP_SIZE; (*probes)++) {
        Slot *s = &m->slot[i];
        if (!s->used || s->key == key) { return s; }
        i = (i + 1u) & (MAP_SIZE - 1u);
    }
    return NULL;
}

static void show(const char *name, HashFn hash)
{
    static const uint32_t ids[] = { 0x100u, 0x108u, 0x110u, 0x118u, 0x120u };
    Map m = { .hash = hash };
    unsigned probes = 0u;
    printf("%-15s", name);
    for (uint8_t n = 0u; n < 5u; n++) {
        Slot *s = Map_Find(&m, ids[n], &probes);
        if (s != NULL) { *s = (Slot){ .key = ids[n], .value = n, .used = true }; }
        printf(" %X:%u", (unsigned)ids[n], probes);
    }
    (void)Map_Find(&m, 0x200u, &probes);
    printf("  miss 200:%u\n", probes);
}

typedef struct { uint16_t sample[WINDOW]; uint32_t sum; unsigned pos, count; } Mean;

static uint16_t Mean_Add(Mean *m, uint16_t x)
{
    if (m->count == WINDOW) { m->sum -= m->sample[m->pos]; } /* oldest leaves */
    else                    { m->count++; }
    m->sum += x;                                             /* newest enters */
    m->sample[m->pos] = x;
    m->pos = (m->pos + 1u) % WINDOW;
    return (uint16_t)(m->sum / m->count);
}

int main(void)
{
    static const uint16_t input[] = { 10u, 20u, 30u, 40u, 50u };
    Mean mean = { .count = 0u };
    show("low bits:", hash_low);
    show("multiplicative:", hash_mult);
    printf("mean of %u:", WINDOW);
    for (unsigned i = 0u; i < 5u; i++) { printf(" %u", (unsigned)Mean_Add(&mean, input[i])); }
    printf("\n");
    return 0;
}
