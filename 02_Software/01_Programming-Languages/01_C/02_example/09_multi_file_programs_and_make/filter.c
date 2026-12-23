/* filter.c: moving average. The history is private to this file. */
#include "filter.h"

static uint16_t history[FILTER_LENGTH];
static uint32_t next;

uint16_t Filter_Step(uint16_t sample)
{
    uint32_t sum = 0u;

    history[next] = sample;
    next = (next + 1u) % FILTER_LENGTH;
    for (uint32_t i = 0u; i < FILTER_LENGTH; i++) {
        sum += history[i];
    }
    return (uint16_t)(sum / FILTER_LENGTH);
}
