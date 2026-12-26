#ifndef OS_MINI_H
#define OS_MINI_H
#include "Std_Mini.h"
typedef struct {
    void  (*body)(void);
    uint16 period_ms;
    uint16 offset_ms;
} Os_TaskCfg;
extern const Os_TaskCfg Os_TaskTable[];
extern const uint8      Os_TaskCount;
extern uint32           Os_Activations[];
void Os_Tick(uint32 now_ms);                      /* call once per millisecond */
#endif
