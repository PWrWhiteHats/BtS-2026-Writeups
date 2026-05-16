/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

#pragma once
#include <gmp.h>
#include <stdlib.h>
#include <string.h>

#define K1_HEX "9e3779b97f4a7c15f39cc0605cedc835"
#define K2_HEX "517cc1b727220a94fe13abe8fa9a6ee0"
#define K3_HEX "c6bc279692b5cc83a0c83fbd5beecc4ad8c9aef72c87f3e16d7e4f5b9a3d8e2d"
#define K4_HEX "be5466cf34e90c6cc0ac29b7c97c50dd"
#define ROT_R     73UL
#define ROL_R     3u
#define ADD_SEED  0x5Au
#define ADD_STEP  7u

static void rol_bytes(unsigned char *b, size_t n) {
    for (size_t i = 0; i < n; i++)
        b[i] = (unsigned char)((b[i] << ROL_R) | (b[i] >> (8 - ROL_R)));
}

static void add_pos(unsigned char *b, size_t n) {
    for (size_t i = 0; i < n; i++)
        b[i] = (unsigned char)(b[i] + (unsigned char)(ADD_SEED + ADD_STEP * i));
}

static void to_bytes(unsigned char *buf, size_t n, const mpz_t x) {
    memset(buf, 0, n);
    size_t bytes = (mpz_sizeinbase(x, 2) + 7) / 8;
    if (bytes) mpz_export(buf + (n - bytes), NULL, 1, 1, 0, 0, x);
}

static void mix(mpz_t out, const char *s, size_t n) {
    mpz_t k, M, hi, lo;
    mpz_inits(k, M, hi, lo, NULL);
    mpz_set_ui(M, 1);
    mpz_mul_2exp(M, M, 8 * n);
    unsigned char *buf = (unsigned char *)malloc(n);

    mpz_import(out, n, 1, 1, 0, 0, s);

    mpz_set_str(k, K1_HEX, 16);
    mpz_mul(out, out, k);
    mpz_mod(out, out, M);

    mpz_set_str(k, K2_HEX, 16);
    mpz_xor(out, out, k);

    to_bytes(buf, n, out);
    rol_bytes(buf, n);
    mpz_import(out, n, 1, 1, 0, 0, buf);

    mpz_set_str(k, K3_HEX, 16);
    mpz_mul(out, out, k);
    mpz_mod(out, out, M);

    mpz_set_str(k, K4_HEX, 16);
    mpz_add(out, out, k);
    mpz_mod(out, out, M);

    to_bytes(buf, n, out);
    add_pos(buf, n);
    mpz_import(out, n, 1, 1, 0, 0, buf);

    unsigned long r = ROT_R % (8 * n);
    mpz_fdiv_q_2exp(hi, out, 8 * n - r);
    mpz_mul_2exp(lo, out, r);
    mpz_mod(lo, lo, M);
    mpz_ior(out, lo, hi);

    free(buf);
    mpz_clears(k, M, hi, lo, NULL);
}
