/* The task table: the only file that changes when the schedule changes. */
#include "Os_Mini.h"
void Task_10ms(void);
void Task_20ms(void);
void Task_100ms(void);

const Os_TaskCfg Os_TaskTable[] = {
    { Task_10ms,   10u, 0u },
    { Task_20ms,   20u, 5u },
    { Task_100ms, 100u, 7u },
};
const uint8 Os_TaskCount = sizeof(Os_TaskTable) / sizeof(Os_TaskTable[0]);
uint32      Os_Activations[sizeof(Os_TaskTable) / sizeof(Os_TaskTable[0])];
