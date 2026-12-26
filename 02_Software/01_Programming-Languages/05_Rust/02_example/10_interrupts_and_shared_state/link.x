/* Memory of the QEMU machine "virt". It has only RAM; the first MiB plays the flash,
   so that the start-up code has a real copy to do. */
MEMORY
{
  FLASH (rx) : ORIGIN = 0x80000000, LENGTH = 1M
  RAM  (rwx) : ORIGIN = 0x80100000, LENGTH = 64K
}

ENTRY(_start)

SECTIONS
{
  .text : { KEEP(*(.text.start)) *(.text .text.*) } > FLASH
  .rodata : { *(.rodata .rodata.* .srodata .srodata.*) } > FLASH

  .data : ALIGN(4)
  {
    __data_start = .;
    *(.data .data.* .sdata .sdata.*)
    . = ALIGN(4);
    __data_end = .;
  } > RAM AT > FLASH
  __data_load = LOADADDR(.data);

  .bss (NOLOAD) : ALIGN(4)
  {
    __bss_start = .;
    *(.bss .bss.* .sbss .sbss.*)
    . = ALIGN(4);
    __bss_end = .;
  } > RAM

  __stack_top = ORIGIN(RAM) + LENGTH(RAM);
}
