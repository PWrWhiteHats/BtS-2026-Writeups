#!/usr/bin/env bash
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
cd "$(dirname "$0")"

: "${TIGRESS_HOME:=$(dirname "$(realpath ../tigress/*/tigress)")}"
GMP_DIR=$(realpath ../gmp-6.3.0)
export TIGRESS_HOME PATH="$TIGRESS_HOME:$PATH"

cp -f "$TIGRESS_HOME/tigress.h" build/

tigress \
    --Environment=x86_64:Linux:Gcc:11 \
    --Verbosity=0 --Seed=0x9f3c1e8a \
    -std=gnu11 -I build -I "$GMP_DIR" \
    --Transform=InitEntropy --Functions=main --InitEntropyKinds=vars \
    --Transform=InitOpaque --Functions=main \
        --InitOpaqueStructs=list,array,env,input,plugin \
    --Transform=EncodeLiterals --Functions=main,verify \
        --EncodeLiteralsKinds=integer,string \
    --Transform=Virtualize --Functions=verify,mix,rol_bytes,add_pos \
        --VirtualizeDispatch=direct --VirtualizeOperands=stack \
    --Transform=Flatten --Functions=main --FlattenDispatch=goto \
    --Transform=CleanUp --CleanUpKinds=annotations \
    --out=build/challenge.obf.c challenge.c
