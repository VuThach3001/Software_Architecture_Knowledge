/*
 * Purpose : pointer to pointer as an out-parameter and as an argv-style list,
 *           void pointer for a generic swap and for reading bytes safely.
 * Build   : gcc -std=c11 -Wall -Wextra -Wpedantic pointers.c -o pointers
 * Expected output:
 *   take: unit 7, then unit 9, then status -1 (p is NULL)
 *   3 names, first after swap: rpm
 *   word at offset 1: 0x12345678
 */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct { int unit; } Channel;

static Channel channel[2] = { { 7 }, { 9 } };
static size_t used;

/* Hands out the next free channel. *out is always written. */
static int channel_take(Channel **out)
{
    if (used >= sizeof channel / sizeof channel[0]) {
        *out = NULL;
        return -1;
    }
    *out = &channel[used];
    used++;
    return 0;
}

/* Works for objects of any type up to 16 bytes: the caller gives the size. */
static int swap_any(void *a, void *b, size_t size)
{
    unsigned char tmp[16];

    if (size > sizeof tmp) { return -1; }
    memcpy(tmp, a, size);
    memmove(a, b, size);          /* a and b may be the same object */
    memcpy(b, tmp, size);
    return 0;
}

static size_t count_names(const char *const *list)
{
    size_t n = 0u;
    while (list[n] != NULL) {     /* a null pointer ends the list, as in argv */
        n++;
    }
    return n;
}

/* No alignment and no aliasing problem: memcpy copies bytes. */
static uint32_t read_u32(const void *src)
{
    uint32_t value;
    memcpy(&value, src, sizeof value);
    return value;
}

int main(void)
{
    Channel *p;
    (void)channel_take(&p);
    printf("take: unit %d", p->unit);
    (void)channel_take(&p);
    printf(", then unit %d", p->unit);
    int status = channel_take(&p);
    printf(", then status %d (p is %s)\n", status, (p == NULL) ? "NULL" : "set");

    const char *name[] = { "speed", "rpm", "torque", NULL };
    (void)swap_any(&name[0], &name[1], sizeof name[0]);
    printf("%d names, first after swap: %s\n", (int)count_names(name), name[0]);

    unsigned char frame[1 + sizeof(uint32_t)] = { 0 };
    const uint32_t word = 0x12345678u;
    memcpy(&frame[1], &word, sizeof word);
    printf("word at offset 1: 0x%08lX\n", (unsigned long)read_u32(&frame[1]));
    return 0;
}
