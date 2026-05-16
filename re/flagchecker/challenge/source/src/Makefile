# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

B=build

all: $(B)/flagchecker $(B)/unmix

$(B)/challenge.dbg: challenge.c transform.h $(B)/flag_target.h
	gcc -I$(B) challenge.c -lgmp -o $@

$(B)/flagchecker: $(B)/challenge.obf.c
	gcc -I$(B) $< -lgmp -o $@
	strip $@

$(B)/challenge.obf.c: challenge.c transform.h $(B)/flag_target.h ob.sh
	./ob.sh

$(B)/flag_target.h: $(B)/makeflag
	$(B)/makeflag > $@

$(B)/makeflag: makeflag.c transform.h | $(B)
	gcc $< -lgmp -o $@

$(B)/unmix: unmix.c transform.h $(B)/flag_target.h
	gcc -I$(B) $< -lgmp -o $@

$(B):
	mkdir -p $@

clean:
	rm -rf $(B)

.PHONY: all clean
