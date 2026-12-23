/* Interface of the small filter library of note 27. */
#ifndef FILTER_H
#define FILTER_H

#include <stdint.h>

int32_t filter_mean(int32_t a, int32_t b);
int32_t filter_clip(int32_t x, int32_t lo, int32_t hi);

#endif
