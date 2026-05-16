# poni's pony barn

pwn, aarch64 bare-metal

## deploy

```bash
docker compose up --build -d
```

serves on port 1337. each connection gets its own qemu instance, 120s timeout.

## local testing

```bash
make && make run    # ctrl-a x to quit
python3 solve.py    # needs pwntools
```

## solution

sizeof(Pony) = 16. barn at 0x40020000, L3 at 0x40021000, flag at 0x40023000.

`n >= 256` check is signed — 0xF000000000000111 is negative, passes.

`0xF000000000000111 * 16` shifts left 4, the F falls off: result 0x1110.

`barn + 0x1110 + 8 = 0x40021118 = L3[35]` = flag page PTE.

flip AP bit 6, sparkle dust (TLB flush), peek at 0x40023000.
