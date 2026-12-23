/*
 * Purpose : one allocation for a header and a payload of run-time length.
 * Build   : gcc -std=c11 -Wall -Wextra -Wpedantic flexible_frame.c -o flexible_frame
 * Expected: sizeof(Frame) = 4, data starts at 3
 *           10 payload bytes: 13 bytes needed
 *           copy: id 0x123, length 10, last byte 9
 */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    uint16_t id;
    uint8_t  length;
    uint8_t  data[];        /* flexible array member: last, no size */
} Frame;

static size_t Frame_Size(uint8_t length)
{
    return offsetof(Frame, data) + length;
}

static Frame *Frame_New(uint16_t id, const uint8_t *src, uint8_t length)
{
    size_t size = Frame_Size(length);
    Frame *f = malloc((size < sizeof(Frame)) ? sizeof(Frame) : size);

    if (f != NULL) {
        f->id = id;
        f->length = length;
        memcpy(f->data, src, length);
    }
    return f;
}

int main(void)
{
    const uint8_t payload[10] = { 0, 1, 2, 3, 4, 5, 6, 7, 8, 9 };
    Frame *a = Frame_New(0x123u, payload, 10u);
    Frame *b = (a != NULL) ? Frame_New(a->id, a->data, a->length) : NULL;

    printf("sizeof(Frame) = %u, data starts at %u\n",
           (unsigned)sizeof(Frame), (unsigned)offsetof(Frame, data));
    printf("10 payload bytes: %u bytes needed\n", (unsigned)Frame_Size(10u));
    if (b != NULL) {                 /* "*b = *a" would not copy the payload */
        printf("copy: id 0x%X, length %u, last byte %u\n",
               (unsigned)b->id, (unsigned)b->length, (unsigned)b->data[9]);
    }
    free(b);
    free(a);
    return 0;
}
