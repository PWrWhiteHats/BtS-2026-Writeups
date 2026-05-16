/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//TEST if math is mathing
#include <gmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flag_target.h"
#include "transform.h"

int main(void) {
    size_t n = FLAG_LEN;

    mpz_t x, k, M, hi, lo, kinv;
    mpz_inits(x, k, M, hi, lo, kinv, NULL);
    mpz_set_ui(M, 1);
    mpz_mul_2exp(M, M, 8 * n);

    unsigned char *buf = calloc(n + 1, 1);

    mpz_set_str(x, FLAG_TARGET_HEX, 16);

    /* undo final XOR with M-1 (done in makeflag's main) */
    mpz_sub_ui(k, M, 1);
    mpz_xor(x, x, k);

    /* undo rotate left by ROT_R */
    unsigned long r = ROT_R % (8 * n);
    mpz_fdiv_q_2exp(lo, x, r);
    mpz_mul_2exp(hi, x, 8 * n - r);
    mpz_mod(hi, hi, M);
    mpz_ior(x, lo, hi);

    /* undo add_pos (byte-level, between GMP ops) */
    to_bytes(buf, n, x);
    for (size_t i = 0; i < n; i++)
        buf[i] = (unsigned char)(buf[i] - (unsigned char)(ADD_SEED + ADD_STEP * i));
    mpz_import(x, n, 1, 1, 0, 0, buf);

    /* undo add K4 */
    mpz_set_str(k, K4_HEX, 16);
    mpz_sub(x, x, k);
    mpz_mod(x, x, M);

    /* undo mul K3 */
    mpz_set_str(k, K3_HEX, 16);
    mpz_invert(kinv, k, M);
    mpz_mul(x, x, kinv);
    mpz_mod(x, x, M);

    /* undo rol_bytes (byte-level, between GMP ops) */
    to_bytes(buf, n, x);
    for (size_t i = 0; i < n; i++)
        buf[i] = (unsigned char)((buf[i] >> ROL_R) | (buf[i] << (8 - ROL_R)));
    mpz_import(x, n, 1, 1, 0, 0, buf);

    /* undo xor K2 */
    mpz_set_str(k, K2_HEX, 16);
    mpz_xor(x, x, k);

    /* undo mul K1 */
    mpz_set_str(k, K1_HEX, 16);
    mpz_invert(kinv, k, M);
    mpz_mul(x, x, kinv);
    mpz_mod(x, x, M);

    to_bytes(buf, n, x);
    printf("%s\n", buf);

    free(buf);
    mpz_clears(x, k, M, hi, lo, kinv, NULL);
    return 0;
}
