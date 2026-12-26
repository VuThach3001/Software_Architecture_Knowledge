/* Linker fragment, GNU ld syntax. All addresses are invented. */
MEMORY
{
  FLASH (rx)  : ORIGIN = 0x00000000, LENGTH = 256K
  CAL   (r)   : ORIGIN = 0x00040000, LENGTH = 16K
  RAM   (rwx) : ORIGIN = 0x20000000, LENGTH = 32K
}
SECTIONS
{
  .text    : { KEEP(*(.vectors)) *(.text .text.* .rodata .rodata.*) } > FLASH
  .caldata : { __cal_start = .; KEEP(*(.caldata .caldata.*)) __cal_end = .; } > CAL
  .data    : { __data_start = .; *(.data .data.*) __data_end = .; } > RAM AT > FLASH
  __data_load = LOADADDR(.data);
  .bss (NOLOAD) : { __bss_start = .; *(.bss .bss.* COMMON) __bss_end = .; } > RAM
}
ASSERT(__cal_end - __cal_start <= 12K, "calibration data is over its budget")
