/* filter.h: the contract between filter.c and its users. */
#ifndef FILTER_H
#define FILTER_H

#include <stdint.h>

#define FILTER_LENGTH 4u

/* Feed one sample, get the mean of the last FILTER_LENGTH samples. */
uint16_t Filter_Step(uint16_t sample);

#endif /* FILTER_H */
