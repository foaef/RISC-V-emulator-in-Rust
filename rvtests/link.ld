ENTRY(_start)
SECTIONS {
    . = 0;
    .text : { *(.text*) }
    .data : { *(.data*) *(.sdata*) *(.bss*) *(.sbss*) }
}
