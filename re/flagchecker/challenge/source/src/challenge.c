/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

#include <gmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "flag_target.h"
#include "transform.h"

static int verify(const char *input) {
    if (strlen(input) < 16){
        return 0;
    }
    mpz_t y, target, x, mask;
    mpz_inits(y, target, x, mask, NULL);

    size_t n = strlen(input);
    mix(y, input, n);
    mpz_set_str(target, FLAG_TARGET_HEX, 16);
    mpz_xor(x, y, target);

    size_t bits = n * 8;
    mpz_set_ui(mask, 1);
    mpz_mul_2exp(mask, mask, bits);
    mpz_sub_ui(mask, mask, 1);

    int ok = (mpz_cmp(x, mask) == 0);
    mpz_clears(y, target, x, mask, NULL);
    return ok;
}

int main(int argc, char **argv) {
    if (argc != 2) {
        fputs("usage: flagcheck <flag>\n", stderr);
        return 2;
    }
    if (verify(argv[1])) {
        printf("correct: %s\n", argv[1]);
        return 0;
    }
    fputs("nope.\n", stderr);
    return 1;
}
