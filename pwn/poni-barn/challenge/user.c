/*
 * user.c - poni's pony barn!!
 */

#include <stdint.h>

extern uint64_t safe_load(uint64_t addr);

#define BARN_SIZE 256

typedef struct {
    char name[8];
    uint64_t magic;
} Pony;

#define BARN ((volatile Pony *)0x40020000UL)

static void sys_putchar(char c) {
    register uint64_t x0 __asm__("x0") = (uint64_t)c;
    register uint64_t x8 __asm__("x8") = 0;
    __asm__ volatile("svc #0" : : "r"(x0), "r"(x8) : "memory");
}
static char sys_getchar(void) {
    register uint64_t x0 __asm__("x0");
    register uint64_t x8 __asm__("x8") = 1;
    __asm__ volatile("svc #0" : "=r"(x0) : "r"(x8) : "memory");
    return (char)x0;
}
static void sys_tlbflush(void) {
    register uint64_t x8 __asm__("x8") = 2;
    __asm__ volatile("svc #0" : : "r"(x8) : "memory");
}
static void sys_exit(void) {
    register uint64_t x8 __asm__("x8") = 3;
    __asm__ volatile("svc #0" : : "r"(x8) : "memory");
    for (;;) ;
}

static void puts(const char *s) {
    while (*s) { if (*s == '\n') sys_putchar('\r'); sys_putchar(*s++); }
}
static void print_hex(uint64_t val) {
    const char h[] = "0123456789abcdef";
    puts("0x");
    for (int i = 60; i >= 0; i -= 4) sys_putchar(h[(val >> i) & 0xF]);
}
static void read_line(char *buf, int max) {
    int i = 0;
    while (i < max - 1) {
        char c = sys_getchar();
        if (c == '\r' || c == '\n') { sys_putchar('\r'); sys_putchar('\n'); break; }
        if (c == 127 || c == '\b') { if (i > 0) { i--; puts("\b \b"); } continue; }
        buf[i++] = c; sys_putchar(c);
    }
    buf[i] = '\0';
}
static int64_t parse_int(const char *s) {
    int64_t r = 0;
    int neg = 0, i = 0;
    while (s[i] == ' ') i++;
    if (s[i] == '-') { neg = 1; i++; }
    if (s[i] == '0' && (s[i+1] == 'x' || s[i+1] == 'X')) {
        i += 2;
        for (;; i++) {
            char c = s[i];
            if      (c >= '0' && c <= '9') r = r * 16 + (c - '0');
            else if (c >= 'a' && c <= 'f') r = r * 16 + (c - 'a' + 10);
            else if (c >= 'A' && c <= 'F') r = r * 16 + (c - 'A' + 10);
            else break;
        }
    } else {
        while (s[i] >= '0' && s[i] <= '9') r = r * 10 + (s[i++] - '0');
    }
    return neg ? -r : r;
}

/* ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~ */

static void cmd_select(volatile Pony **sel) {
    char buf[64];
    puts("which pony? (0-255): ");
    read_line(buf, sizeof(buf));
    long long int n = parse_int(buf);

    if (n >= BARN_SIZE) {
        puts("i just don't know what went wrong\n");
        return;
    }

    *sel = &BARN[n];
    puts("ok! you picked a pony!\n");
}

static void cmd_name(volatile Pony *sel) {
    if (!sel) { puts("pick a pony first silly!\n"); return; }
    char buf[16];
    puts("give your pony a name: ");
    read_line(buf, 9);
    for (int i = 0; i < 8; i++)
        ((volatile char *)sel->name)[i] = buf[i];
    puts("aww, cute name!\n");
}

static void cmd_show(volatile Pony *sel) {
    if (!sel) { puts("pick a pony first silly!\n"); return; }
    puts("~ your pony ~\nname: ");
    for (int i = 0; i < 8; i++) {
        char c = sel->name[i];
        if (c >= 0x20 && c < 0x7F) sys_putchar(c);
        else if (c == 0) break;
        else sys_putchar('.');
    }
    puts("\nmagic: ");
    print_hex(sel->magic);
    puts("\n");
}

static void cmd_pet(volatile Pony *sel) {
    if (!sel) { puts("pick a pony first silly!\n"); return; }
    puts("you pet ");
    for (int i = 0; i < 8 && sel->name[i]; i++) {
        char c = sel->name[i];
        if (c >= 0x20 && c < 0x7F) sys_putchar(c);
    }
    puts(".. they nuzzle your hand <3\n");
}

static void cmd_feed(volatile Pony *sel) {
    if (!sel) { puts("pick a pony first silly!\n"); return; }
    puts("you give ");
    for (int i = 0; i < 8 && sel->name[i]; i++) {
        char c = sel->name[i];
        if (c >= 0x20 && c < 0x7F) sys_putchar(c);
    }
    puts(" an apple. om nom nom!\n");
}

static void cmd_read_magic(volatile Pony *sel) {
    if (!sel) { puts("pick a pony first silly!\n"); return; }
    puts("VAL:");
    print_hex(sel->magic);
    puts("\n");
}

static void cmd_write_magic(volatile Pony *sel) {
    if (!sel) { puts("pick a pony first silly!\n"); return; }
    char buf[64];
    puts("new magic number: ");
    read_line(buf, sizeof(buf));
    sel->magic = (uint64_t)parse_int(buf);
    puts("DONE\n");
}

static void cmd_peek(void) {
    char buf[64];
    puts("where to look: ");
    read_line(buf, sizeof(buf));
    uint64_t addr = (uint64_t)parse_int(buf);
    uint64_t val = safe_load(addr);
    if (val == (uint64_t)-1) {
        puts("FAULT\n");
    } else {
        puts("VAL:");
        print_hex(val);
        puts("  |");
        for (int i = 0; i < 8; i++) {
            uint8_t b = (val >> (i * 8)) & 0xFF;
            sys_putchar((b >= 0x20 && b < 0x7F) ? b : '.');
        }
        puts("|\n");
    }
}

static void cmd_sparkle(void) {
    sys_tlbflush();
    puts("*:..sparkle dust..:*\nDONE\n");
}

void user_main(void) {
    char buf[64];
    volatile Pony *selected = 0;

    puts("~* welcome to poni's pony barn! *~\n");
    puts("we have 256 ponies and they all need a friend!\n\n");

    for (;;) {
        puts("\n");
        puts("1) pick a pony\n");
        puts("2) name your pony\n");
        puts("3) look at your pony\n");
        puts("4) pet your pony\n");
        puts("5) feed your pony\n");
        puts("6) read pony's magic number\n");
        puts("7) change pony's magic number\n");
        puts("8) peek somewhere\n");
        puts("9) sparkle dust\n");
        puts("0) leave the barn :(\n");
        puts("choose: ");
        read_line(buf, sizeof(buf));

        switch (buf[0]) {
        case '1': cmd_select(&selected); break;
        case '2': cmd_name(selected); break;
        case '3': cmd_show(selected); break;
        case '4': cmd_pet(selected); break;
        case '5': cmd_feed(selected); break;
        case '6': cmd_read_magic(selected); break;
        case '7': cmd_write_magic(selected); break;
        case '8': cmd_peek(); break;
        case '9': cmd_sparkle(); break;
        case '0': sys_exit(); break;
        default: puts("huh?\n"); break;
        }
    }
}
