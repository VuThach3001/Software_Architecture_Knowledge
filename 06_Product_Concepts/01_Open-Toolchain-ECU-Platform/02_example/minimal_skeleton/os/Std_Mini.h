#ifndef STD_MINI_H
#define STD_MINI_H
/* Stand-in for Std_Types.h and Platform_Types.h of a real stack. */
#include <stdint.h>
typedef uint8_t  uint8;
typedef uint16_t uint16;
typedef uint32_t uint32;
typedef uint8_t  boolean;
typedef uint8    Std_ReturnType;
#define E_OK     ((Std_ReturnType)0u)
#endif
