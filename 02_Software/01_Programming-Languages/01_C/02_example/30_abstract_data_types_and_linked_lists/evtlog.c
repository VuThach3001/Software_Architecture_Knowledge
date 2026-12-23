/* Event log as a singly linked list. The nodes come from a static pool, no heap. */
#include "evtlog.h"

#define POOL_SIZE 4u

typedef struct Node { struct Node *next; uint16_t id; } Node;

struct EvtLog { Node *head; size_t count; bool open; };

static Node pool[POOL_SIZE];
static Node *free_list;                    /* unused nodes, linked like a list */
static struct EvtLog the_log;              /* one instance is enough here */

EvtLog *EvtLog_Open(void)
{
    if (the_log.open) { return NULL; }
    free_list = NULL;
    for (size_t i = 0u; i < POOL_SIZE; i++) {
        pool[i].next = free_list;
        free_list = &pool[i];
    }
    the_log = (struct EvtLog){ .head = NULL, .count = 0u, .open = true };
    return &the_log;
}

void EvtLog_Close(EvtLog *log)
{
    log->head = NULL;                      /* Open builds a new free list */
    log->count = 0u;
    log->open = false;
}

bool EvtLog_Add(EvtLog *log, uint16_t id)
{
    Node *n = free_list;
    if (n == NULL) { return false; }
    free_list = n->next;
    n->id = id;
    n->next = NULL;

    Node **link = &log->head;              /* the pointer that gets the new node */
    while (*link != NULL) { link = &(*link)->next; }
    *link = n;
    log->count++;
    return true;
}

bool EvtLog_Remove(EvtLog *log, uint16_t id)
{
    for (Node **link = &log->head; *link != NULL; link = &(*link)->next) {
        Node *n = *link;
        if (n->id == id) {
            *link = n->next;               /* the same line for head and middle */
            n->next = free_list;
            free_list = n;
            log->count--;
            return true;
        }
    }
    return false;
}

size_t EvtLog_Count(const EvtLog *log) { return log->count; }

void EvtLog_ForEach(const EvtLog *log, void (*visit)(uint16_t id, void *ctx), void *ctx)
{
    for (const Node *n = log->head; n != NULL; n = n->next) { visit(n->id, ctx); }
}
