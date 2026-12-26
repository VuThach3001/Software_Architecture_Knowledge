/* Member 1 of the library: used by main.c. */
#include "filter.h"

int32_t filter_mean(int32_t a, int32_t b)
{
    return (int32_t)(((int64_t)a + b) / 2);
}
