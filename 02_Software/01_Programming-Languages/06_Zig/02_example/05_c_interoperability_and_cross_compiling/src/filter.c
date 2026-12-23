#include "filter.h"

/* First-order low pass; meant for inputs that are not below the state. */
int32_t filter_step(struct filter *filter, int32_t input)
{
    filter->state += (input - filter->state) >> filter->shift;
    if (filter->state > 40) {
        on_limit(filter->state);
    }
    return filter->state;
}
