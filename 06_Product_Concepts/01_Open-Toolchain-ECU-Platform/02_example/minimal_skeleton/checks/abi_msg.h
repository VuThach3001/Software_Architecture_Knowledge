#include <stdint.h>
typedef enum { MODE_OFF, MODE_RUN, MODE_LIMP } Mode_e;
typedef struct { uint8_t id; Mode_e mode; uint16_t val; } Msg_t;
