ENTRY(entry)
SECTIONS {
    . = 0;
    .text : { *(.text.entry) *(.text*) *(.rodata*) }
    /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.comment*) }
}
ASSERT(SIZEOF(.text) <= 4112, "VC font loader too large")
