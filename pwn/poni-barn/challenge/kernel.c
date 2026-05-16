#include <stdint.h>
#define UART_BASE    0x09000000UL
#define UART_DR      (*(volatile uint32_t *)(UART_BASE + 0x00))
#define UART_FR      (*(volatile uint32_t *)(UART_BASE + 0x18))
#define UART_FR_TXFF (1 << 5)
#define UART_FR_RXFE (1 << 4)
extern uint64_t __l1_table[], __l2_dev[], __l2_ram[], __l3_table[];
#define PTE_VALID   (1UL<<0)
#define PTE_TABLE   (1UL<<1)
#define PTE_PAGE    (1UL<<1)
#define PTE_ATTR(n) ((uint64_t)(n)<<2)
#define PTE_NORMAL  PTE_ATTR(0)
#define PTE_DEVICE  PTE_ATTR(1)
#define PTE_AP_K_RW (0UL<<6)
#define PTE_AP_ALL  (1UL<<6)
#define PTE_AP_RO   (3UL<<6)
#define PTE_ISH     (3UL<<8)
#define PTE_AF      (1UL<<10)
#define PTE_PXN     (1UL<<53)
#define PTE_UXN     (1UL<<54)
#define KERN_RX  (PTE_NORMAL|PTE_AP_K_RW|PTE_ISH|PTE_AF|PTE_UXN)
#define KERN_RW  (PTE_NORMAL|PTE_AP_K_RW|PTE_ISH|PTE_AF|PTE_UXN|PTE_PXN)
#define USER_RX  (PTE_NORMAL|PTE_AP_RO  |PTE_ISH|PTE_AF|PTE_PXN)
#define USER_RW  (PTE_NORMAL|PTE_AP_ALL |PTE_ISH|PTE_AF|PTE_UXN|PTE_PXN)
#define DEV_RW   (PTE_DEVICE|PTE_AP_K_RW|PTE_AF |PTE_UXN|PTE_PXN)
#define RAM_BASE  0x40000000UL
#define PAGE_SIZE 0x1000UL
static void uart_putc(char c) { while(UART_FR&UART_FR_TXFF); UART_DR=(uint32_t)c; }
static char uart_getc(void)   { while(UART_FR&UART_FR_RXFE); return (char)(UART_DR&0xFF); }
static void uart_puts(const char *s) { while(*s){if(*s=='\n')uart_putc('\r');uart_putc(*s++);} }
static uint64_t mk_tbl(uint64_t *p)              { return (uint64_t)p|PTE_TABLE|PTE_VALID; }
static uint64_t mk_page(uint64_t pa, uint64_t a) { return pa|a|PTE_PAGE|PTE_VALID; }

void mmu_init(void) {
    __l1_table[0] = mk_tbl(__l2_dev);
    __l1_table[1] = mk_tbl(__l2_ram);
    __l2_dev[0x09000000/0x200000] = 0x09000000UL|DEV_RW|PTE_VALID;
    __l2_ram[0] = mk_tbl(__l3_table);
    for (int i=0; i<8; i++)   __l3_table[i] = mk_page(RAM_BASE+i*PAGE_SIZE, KERN_RX);
    for (int i=8; i<=10; i++) __l3_table[i] = mk_page(RAM_BASE+i*PAGE_SIZE, KERN_RW);
    for (int i=11; i<=12; i++) __l3_table[i] = mk_page(RAM_BASE+i*PAGE_SIZE, KERN_RW);
    for (int i=16; i<32; i++) __l3_table[i] = mk_page(RAM_BASE+i*PAGE_SIZE, USER_RX);
    __l3_table[32] = mk_page(RAM_BASE+32*PAGE_SIZE, USER_RW);
    __l3_table[33] = mk_page(RAM_BASE+33*PAGE_SIZE, USER_RW); /* BUG */
    __l3_table[35] = mk_page(RAM_BASE+35*PAGE_SIZE, KERN_RW);
    for (int i=36; i<=39; i++) __l3_table[i] = mk_page(RAM_BASE+i*PAGE_SIZE, USER_RW);
}

struct trap_frame { uint64_t x[31]; uint64_t sp_el0, elr, spsr; };
void handle_syscall(struct trap_frame *tf) {
    switch (tf->x[8]) {
    case 0: uart_putc((char)tf->x[0]); break;
    case 1: tf->x[0] = (uint64_t)uart_getc(); break;
    case 2: __asm__ volatile("dsb ishst; tlbi vmalle1; dsb ish; isb"); break;
    case 3: uart_puts("\n\nbye bye! come back soon!\n"); for(;;)__asm__ volatile("wfi");
    default: break;
    }
}

void kernel_main(void) {
    uart_puts("\n");
    uart_puts("  ,;;,\n");
    uart_puts("  ;'  ';\n");
    uart_puts(" ;; ,  ;\n");
    uart_puts(" ';___; \n");
    uart_puts("  |   |\n");
    uart_puts("  |   |\n");
    uart_puts("  d   b\n\n");
}

__attribute__((section(".flag"), used))
const char flag_data[] = "CTF{p4g3_t4bl3s_4r3_just_d4t4_1n_m3m0ry}";
