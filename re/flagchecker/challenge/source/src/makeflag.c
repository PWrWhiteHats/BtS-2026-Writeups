/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

#include <gmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "transform.h"

const char flag[] = "BtSCTF{ME_T#IHK_M3_U$ED_WRoNGG_L1CENSE11}";

int main(void) {
    size_t n = strlen(flag);

    mpz_t y, mask;
    mpz_inits(y, mask, NULL);
    mix(y, flag, n);

    size_t bits = n * 8;
    mpz_set_ui(mask, 1);
    mpz_mul_2exp(mask, mask, bits);
    mpz_sub_ui(mask, mask, 1);
    mpz_xor(y, y, mask);

    char *hex = mpz_get_str(NULL, 16, y);

    printf("#pragma once\n\n");
    printf("#define FLAG_LEN %zu\n\n", n);
    printf("#define FLAG_TARGET_HEX \"%s\"\n", hex);

    free(hex);
    mpz_clears(y, mask, NULL);
    return 0;
}
