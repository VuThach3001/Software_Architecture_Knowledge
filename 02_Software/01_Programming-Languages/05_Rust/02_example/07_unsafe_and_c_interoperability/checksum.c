/* C side of the example, see ffi.rs. */
#include <stddef.h>
#include <stdint.h>

typedef struct {
    uint8_t id;
    uint32_t value;
} Record;

typedef void (*Visit)(void *context, uint8_t byte);

extern int32_t rust_limit(int32_t value); /* defined in ffi.rs */

uint8_t sum8(const uint8_t *data, size_t length)
{
    uint8_t sum = 0;
    for (size_t i = 0; i < length; i++) {
        sum = (uint8_t)(sum + data[i]);
    }
    return sum;
}

void each_byte(const Record *record, Visit visit, void *context)
{
    for (int shift = 24; shift >= 0; shift -= 8) {
        visit(context, (uint8_t)(record->value >> shift));
    }
}

size_t record_size(void)
{
    return sizeof(Record);
}

int32_t limited_sum(int32_t a, int32_t b)
{
    return rust_limit(a) + rust_limit(b);
}
