/*
 * Purpose : a fixed-block pool, the usual replacement for malloc in small targets.
 *           All memory is static, every call takes constant time, and the high-water
 *           mark shows how many blocks were ever in use together.
 * Build   : gcc -std=c11 -Wall -Wextra -Wpedantic block_pool.c -o block_pool
 * Expected: 4 blocks of 32 bytes
 *           5 requests: 4 served, 1 refused
 *           freed one, next request: served
 *           high-water mark: 4
 */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#define BLOCK_SIZE  32u
#define BLOCK_COUNT 4u

typedef union Block {
    union Block *next;              /* valid while the block is free */
    max_align_t  align;             /* aligned for every basic type  */
    uint8_t      data[BLOCK_SIZE];  /* valid while it is in use      */
} Block;

static Block    pool[BLOCK_COUNT];
static Block   *free_list;
static uint32_t used, used_max;

static void Pool_Init(void)
{
    free_list = NULL;
    for (uint32_t i = 0u; i < BLOCK_COUNT; i++) {
        pool[i].next = free_list;
        free_list = &pool[i];
    }
}

static void *Pool_Alloc(void)       /* NULL when the pool is empty */
{
    Block *b = free_list;
    if (b != NULL) {
        free_list = b->next;
        used++;
        if (used > used_max) { used_max = used; }
    }
    return b;
}

static void Pool_Free(void *p)      /* p must come from Pool_Alloc */
{
    Block *b = p;
    if (b != NULL) {
        b->next = free_list;
        free_list = b;
        used--;
    }
}

int main(void)
{
    void *got[5];
    unsigned served = 0u;

    Pool_Init();
    printf("%u blocks of %u bytes\n", BLOCK_COUNT, (unsigned)sizeof(Block));
    for (int i = 0; i < 5; i++) {
        got[i] = Pool_Alloc();
        if (got[i] != NULL) { served++; }
    }
    printf("5 requests: %u served, %u refused\n", served, 5u - served);
    Pool_Free(got[1]);
    got[1] = NULL;                  /* no dangling pointer left behind */
    printf("freed one, next request: %s\n", (Pool_Alloc() != NULL) ? "served" : "refused");
    printf("high-water mark: %u\n", (unsigned)used_max);
    return 0;
}
