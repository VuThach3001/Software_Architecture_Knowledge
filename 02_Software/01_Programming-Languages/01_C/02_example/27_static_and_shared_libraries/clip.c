/* Member 2 of the library: nobody calls it, so a static link leaves it out. */
#include "filter.h"

int32_t filter_clip(int32_t x, int32_t lo, int32_t hi)
{
    return (x < lo) ? lo : ((x > hi) ? hi : x);
}
