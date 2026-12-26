#ifndef FILTER_H
#define FILTER_H

#include <stdint.h>

struct filter {
    int32_t state;
    uint8_t shift;
};

int32_t filter_step(struct filter *filter, int32_t input);

/* Defined in main.zig: called when the output is above 40. */
void on_limit(int32_t value);

#endif
