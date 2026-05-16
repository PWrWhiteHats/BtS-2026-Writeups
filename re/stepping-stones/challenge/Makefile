.PHONY: all build test test_anti_debug

all: build test test_anti_debug

FLAGS = -fPIE -pie -std=c++23 -O3 -fno-asynchronous-unwind-tables -fno-unwind-tables -fno-rtti -Wl,-T,ld.txt
build:
	g++ $(FLAGS) chall.cpp -o chall
	llvm-objcopy --dump-section .text=text chall
	python3 fix_src.py chall.cpp
	g++ $(FLAGS) chall.cpp -o chall -s
	llvm-strip --strip-all chall

test:
	./chall <<<     "BtSCTF{5T3P-P1NG-STON-ES00-8D9F}"
	not ./chall <<< "BtSCTF{1337-B33F-CAFE-CODE-6C7E}"
	not ./chall <<< "BtSCTF{XXXX-YYYY-ZZZZ-WWWW-1A2B}"
	not ./chall <<< "BtSCTF{AAAA-BBBB-CCCC-DDDD-3F4E}"
	not ./chall <<< "BtSCTF{QWER-TYUI-OPAS-DFGH-9C8D}"

test_anti_debug:
	g++ $(FLAGS) chall.cpp -o chall_gdb
	echo -e "break main\nr\nc\nBtSCTF{5T3P-P1NG-STON-ES00-8D9F} quit" | gdb -q chall_gdb | grep "Program received signal SIGABRT, Aborted"
	echo "Done :)"