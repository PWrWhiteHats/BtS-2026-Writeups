/*
 *   0x40000000  Kernel code        L3[0..7]    EL1 R/X
 *   0x40008000  L1 table           L3[8]       EL1 R/W
 *   0x40009000  L2 dev             L3[9]       EL1 R/W
 *   0x4000A000  L2 ram             L3[10]      EL1 R/W
 *   0x4000B000  Kernel stack (8K)  L3[11-12]   EL1 R/W
 *   0x40010000  User code          L3[16-31]   EL0 R/X
 *   0x40020000  Barn (4KB)         L3[32]      EL0 R/W
 *   0x40021000  L3 page table      L3[33]      EL0 R/W ← BUG
 *   0x40023000  Flag page          L3[35]      EL1 R/W
 *   0x40024000  User stack (16KB)  L3[36-39]   EL0 R/W
 */
ENTRY(_start)
SECTIONS
{
    . = 0x40000000;
    .text : { *(.text.boot) *(.vectors) start.o(.text .text.*) kernel.o(.text .text.*) }
    .rodata : ALIGN(16) { kernel.o(.rodata .rodata.*) }
    .data : ALIGN(16) { kernel.o(.data .data.* .got .got.plt) start.o(.data .data.* .got .got.plt) }
    .bss : ALIGN(16) { __bss_start = .; kernel.o(.bss .bss.* COMMON) __bss_end = .; }

    . = 0x40008000;
    .l1_table (NOLOAD) : ALIGN(0x1000) { __l1_table = .; . += 0x1000; }
    .l2_dev   (NOLOAD) : ALIGN(0x1000) { __l2_dev = .;   . += 0x1000; }
    .l2_ram   (NOLOAD) : ALIGN(0x1000) { __l2_ram = .;   . += 0x1000; }
    .kstack   (NOLOAD) : ALIGN(0x1000) { __kstack_bottom = .; . += 0x2000; __kstack_top = .; }

    . = 0x40010000;
    .user_text : ALIGN(0x1000) { __user_start = .; user_entry.o(.text .text.*) user.o(.text .text.*) }
    .user_rodata : ALIGN(16) { user.o(.rodata .rodata.*) user_entry.o(.rodata .rodata.*) }
    .user_data : ALIGN(16) { user.o(.data .data.* .got .got.plt) user_entry.o(.data .data.* .got .got.plt) }
    .user_bss (NOLOAD) : ALIGN(16) { user.o(.bss .bss.* COMMON) user_entry.o(.bss .bss.* COMMON) }

    . = 0x40020000;
    .barn (NOLOAD) : ALIGN(0x1000) { __barn = .; . += 0x1000; }

    . = 0x40021000;
    .l3_table (NOLOAD) : ALIGN(0x1000) { __l3_table = .; . += 0x1000; }

    . = 0x40023000;
    .flag : ALIGN(0x1000) { __flag_page = .; *(.flag) . = __flag_page + 0x1000; }

    . = 0x40024000;
    .ustack (NOLOAD) : { __ustack_bottom = .; . += 0x4000; __ustack_top = .; }

    /DISCARD/ : { *(.comment) *(.note*) *(.eh_frame*) }
}
