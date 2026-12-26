/* Interface of an event log: an abstract data type. Users see only the name. */
#ifndef EVTLOG_H
#define EVTLOG_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

typedef struct EvtLog EvtLog;              /* incomplete type: no size, no members */

EvtLog *EvtLog_Open(void);                 /* NULL if the log is in use already */
void    EvtLog_Close(EvtLog *log);         /* gives all nodes back */
bool    EvtLog_Add(EvtLog *log, uint16_t id);     /* at the end; false: pool empty */
bool    EvtLog_Remove(EvtLog *log, uint16_t id);  /* first match; false: not found */
size_t  EvtLog_Count(const EvtLog *log);
void    EvtLog_ForEach(const EvtLog *log, void (*visit)(uint16_t id, void *ctx), void *ctx);

#endif
