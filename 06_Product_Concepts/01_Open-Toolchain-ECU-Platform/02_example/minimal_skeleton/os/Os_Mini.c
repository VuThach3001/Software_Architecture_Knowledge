/* A run-to-completion dispatcher. It is not an OSEK kernel: no preemption, no resources. */
#include "Os_Mini.h"

void Os_Tick(uint32 now_ms)
{
    for (uint8 i = 0u; i < Os_TaskCount; i++) {   /* table order = priority */
        const Os_TaskCfg *t = &Os_TaskTable[i];
        if ((now_ms >= t->offset_ms) && ((now_ms - t->offset_ms) % t->period_ms == 0u)) {
            Os_Activations[i]++;
            t->body();
        }
    }
}
