CROSS   ?= aarch64-linux-gnu-
CC       = $(CROSS)gcc
LD       = $(CROSS)ld
OBJCOPY  = $(CROSS)objcopy
OBJDUMP  = $(CROSS)objdump

CFLAGS   = -O1 -ffreestanding -nostdlib -nostartfiles \
           -fno-builtin -fno-stack-protector \
           -Wall -Wextra -mcpu=cortex-a53

ASFLAGS  = -mcpu=cortex-a53

OBJS     = start.o kernel.o user_entry.o user.o

.PHONY: all clean run disasm

all: rom.elf rom.bin

start.o: start.S
	$(CC) $(ASFLAGS) -c -o $@ $<

kernel.o: kernel.c
	$(CC) $(CFLAGS) -c -o $@ $<

user_entry.o: user_entry.S
	$(CC) $(ASFLAGS) -c -o $@ $<

user.o: user.c
	$(CC) $(CFLAGS) -c -o $@ $<

rom.elf: $(OBJS) linker.ld
	$(LD) -T linker.ld -o $@ $(OBJS)

rom.bin: rom.elf
	$(OBJCOPY) -O binary $< $@

disasm: rom.elf
	$(OBJDUMP) -d -M no-aliases $< > rom.dis

run: rom.elf
	qemu-system-aarch64 \
		-M virt \
		-cpu cortex-a53 \
		-m 128M \
		-nographic \
		-nic none \
		-kernel rom.elf

clean:
	rm -f *.o rom.elf rom.bin rom.dis
