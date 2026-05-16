#!/usr/bin/env python3
"""
solve.py — ESP32-S3 WS2812 CTF solver

Usage:
    python3 solve.py enc_K1.bin enc_image.bin <BT_MAC> <BASE_MAC>

Example:
    python3 solve.py enc_K1.bin enc_image.bin 7c:df:a1:b2:c3:d6 7c:df:a1:b2:c3:d4
"""
import sys
from PIL import Image

W, H = 269, 197
K1_LEN, K2_LEN = 32, 16

def parse_mac(s):
    return bytes(int(b, 16) for b in s.replace('-', ':').split(':'))

def derive_outer_key(bt):
    """FUN_420096ec mirror"""
    acc = 0xA5A5A5A5
    out = bytearray(K2_LEN)
    for i in range(K2_LEN):
        acc = (acc * 1664525 + 1013904223) & 0xFFFFFFFF
        out[i] = bt[i % 6] ^ ((acc >> 16) & 0xFF) ^ ((i * 0x37) & 0xFF)
    return bytes(out)

def unwrap_inner_key(enc, k2):
    """FUN_4200f714 mirror"""
    s = 0
    for i in range(8):
        s = (s << 8) | k2[i]
    s &= (1 << 64) - 1
    out = bytearray(K1_LEN)
    for i in range(K1_LEN):
        s ^= (s << 13) & ((1 << 64) - 1)
        s ^= (s >> 7)
        s ^= (s << 17) & ((1 << 64) - 1)
        ks = (s & 0xFF) ^ k2[i % K2_LEN]
        out[i] = enc[i] ^ ks
    return bytes(out)

def bind_key_to_chip(k1, chip_id):
    """FUN_420095d0 mirror — opaque predicate i*(i+1)&1==0 always taken"""
    return bytes(k1[i] ^ chip_id[i % 6] for i in range(K1_LEN))

def decode_byte(idx, enc, k1):
    """FUN_42009628 mirror — opaque predicate (idx-1)*idx&1==0 always taken"""
    ks  = k1[idx % K1_LEN]
    ks ^= k1[(idx * 7 + 13) % K1_LEN]
    ks ^= (idx >> 5) & 0xFF
    ks ^= 0x5A
    return enc ^ ks

def main():
    if len(sys.argv) != 5:
        print(__doc__)
        return 1

    enc_k1 = open(sys.argv[1], 'rb').read()
    enc_im = open(sys.argv[2], 'rb').read()
    bt_mac = parse_mac(sys.argv[3])
    base   = parse_mac(sys.argv[4])
    chip_id = base + b'\x00\x00'        # esp_efuse_mac_get_default zeroes top 2 bytes

    assert len(enc_k1) == K1_LEN, f"enc_K1 must be 32 bytes, got {len(enc_k1)}"
    if len(enc_im) < W * H * 3:
        print(f"[!] enc_image is {len(enc_im)} bytes, expected at least {W*H*3}")
        return 1
    enc_im = enc_im[:W * H * 3]         # truncate any extra

    k2  = derive_outer_key(bt_mac)
    k1  = unwrap_inner_key(enc_k1, k2)
    k1p = bind_key_to_chip(k1, chip_id)

    raw = bytes(decode_byte(i, b, k1p) for i, b in enumerate(enc_im))

    Image.frombytes("RGB", (W, H), raw).save("solved.png")
    print(f"[+] Wrote solved.png ({W}x{H})")
    return 0

if __name__ == "__main__":
    sys.exit(main())
