.section .text.boot, "ax"
.global _start
_start:
    mrs x0, CurrentEL
    lsr x0, x0, #2
    cmp x0, #3
    b.eq from_el3
    cmp x0, #2
    b.eq from_el2
    b at_el1
from_el3:
    mrs x0, scr_el3
    orr x0, x0, #(1<<10)
    orr x0, x0, #(1<<0)
    bic x0, x0, #(1<<1)
    msr scr_el3, x0
    mov x0, #0x3C5
    msr spsr_el3, x0
    adr x0, at_el1
    msr elr_el3, x0
    eret
from_el2:
    mov x0, #(1<<31)
    msr hcr_el2, x0
    mov x0, #0x3C5
    msr spsr_el2, x0
    adr x0, at_el1
    msr elr_el2, x0
    eret
at_el1:
    ldr x0, =__kstack_top
    mov sp, x0
    ldr x0, =__bss_start
    ldr x1, =__bss_end
1:  cmp x0, x1
    b.ge 2f
    str xzr, [x0], #8
    b 1b
2:  /* Zero L1+L2 tables (3 pages = 1536 qwords) */
    ldr x0, =__l1_table
    mov x1, #1536
3:  str xzr, [x0], #8
    subs x1, x1, #1
    b.ne 3b
    /* Zero L3 table (512 qwords) */
    ldr x0, =__l3_table
    mov x1, #512
4:  str xzr, [x0], #8
    subs x1, x1, #1
    b.ne 4b
    /* Zero barn (512 qwords) */
    ldr x0, =__barn
    mov x1, #512
5:  str xzr, [x0], #8
    subs x1, x1, #1
    b.ne 5b
    bl mmu_init
    ldr x0, =0x00000000000004FF
    msr mair_el1, x0
    ldr x0, =(25|(1<<8)|(1<<10)|(3<<12)|(1<<23))
    msr tcr_el1, x0
    ldr x0, =__l1_table
    msr ttbr0_el1, x0
    isb
    dsb ish
    mrs x0, sctlr_el1
    orr x0, x0, #(1<<0)
    orr x0, x0, #(1<<2)
    orr x0, x0, #(1<<12)
    msr sctlr_el1, x0
    isb
    ldr x0, =exception_vectors
    msr vbar_el1, x0
    isb
    bl kernel_main
    ldr x0, =__user_start
    msr elr_el1, x0
    ldr x0, =__ustack_top
    msr sp_el0, x0
    mov x0, #0
    msr spsr_el1, x0
    eret
.section .vectors, "ax"
.balign 0x800
.global exception_vectors
exception_vectors:
.balign 0x80; b unhandled
.balign 0x80; b unhandled
.balign 0x80; b unhandled
.balign 0x80; b unhandled
.balign 0x80; b unhandled
.balign 0x80; b unhandled
.balign 0x80; b unhandled
.balign 0x80; b unhandled
.balign 0x80; b el0_sync
.balign 0x80; b unhandled
.balign 0x80; b unhandled
.balign 0x80; b unhandled
.balign 0x80; b unhandled
.balign 0x80; b unhandled
.balign 0x80; b unhandled
.balign 0x80; b unhandled
.section .text, "ax"
el0_sync:
    sub sp, sp, #(34*8)
    stp x0,x1,[sp,#0]
    stp x2,x3,[sp,#16]
    stp x4,x5,[sp,#32]
    stp x6,x7,[sp,#48]
    stp x8,x9,[sp,#64]
    stp x10,x11,[sp,#80]
    stp x12,x13,[sp,#96]
    stp x14,x15,[sp,#112]
    stp x16,x17,[sp,#128]
    stp x18,x19,[sp,#144]
    stp x20,x21,[sp,#160]
    stp x22,x23,[sp,#176]
    stp x24,x25,[sp,#192]
    stp x26,x27,[sp,#208]
    stp x28,x29,[sp,#224]
    str x30,[sp,#240]
    mrs x0, sp_el0
    str x0,[sp,#248]
    mrs x0, elr_el1
    str x0,[sp,#256]
    mrs x0, spsr_el1
    str x0,[sp,#264]
    mrs x0, esr_el1
    lsr x1, x0, #26
    cmp x1, #0x15
    b.eq do_svc
    cmp x1, #0x24
    b.eq do_dabort
    b unhandled
do_svc:
    mov x0, sp
    bl handle_syscall
    b ret_el0
do_dabort:
    mov x0, #-1
    str x0,[sp,#0]
    ldr x0,[sp,#256]
    add x0, x0, #4
    str x0,[sp,#256]
    b ret_el0
ret_el0:
    ldr x0,[sp,#264]
    msr spsr_el1, x0
    ldr x0,[sp,#256]
    msr elr_el1, x0
    ldr x0,[sp,#248]
    msr sp_el0, x0
    ldp x0,x1,[sp,#0]
    ldp x2,x3,[sp,#16]
    ldp x4,x5,[sp,#32]
    ldp x6,x7,[sp,#48]
    ldp x8,x9,[sp,#64]
    ldp x10,x11,[sp,#80]
    ldp x12,x13,[sp,#96]
    ldp x14,x15,[sp,#112]
    ldp x16,x17,[sp,#128]
    ldp x18,x19,[sp,#144]
    ldp x20,x21,[sp,#160]
    ldp x22,x23,[sp,#176]
    ldp x24,x25,[sp,#192]
    ldp x26,x27,[sp,#208]
    ldp x28,x29,[sp,#224]
    ldr x30,[sp,#240]
    add sp, sp, #(34*8)
    eret
unhandled:
    b .
