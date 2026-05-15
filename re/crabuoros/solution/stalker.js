function hookIt(mod) {
    const finAddr = mod.base.add(0x223f0) // offset from ghidra
    const offset = finAddr.sub(mod.base).toString(16);
    console.log(`Hooking fin at ${finAddr} (offset 0x${offset})`);

    const modBase = mod.base;
    const modEnd = modBase.add(mod.size);
    const log = [];

    function tryReadString(p) {
        try {
            const bytes = p.readByteArray(128);
            const arr = new Uint8Array(bytes);
            let len = 0;
            for (let i = 0; i < arr.length; i++) {
                if (arr[i] === 0) break;
                if (arr[i] >= 0x20 && arr[i] <= 0x7e) {
                    len++;
                } else {
                    break;
                }
            }
            if (len >= 4) {
                return p.readUtf8String(len);
            }
        } catch (e) { }
        return null;
    }

    Interceptor.attach(finAddr, {
        onEnter(args) {
            console.log('[fin] ENTER');
            this.tid = Process.getCurrentThreadId();

            Stalker.follow(this.tid, {
                events: { call: false, ret: false, exec: false, block: false, compile: false },
                transform(iterator) {
                    let instruction;
                    while ((instruction = iterator.next()) !== null) {
                        const addr = instruction.address;

                        if (addr.compare(modBase) >= 0 && addr.compare(modEnd) < 0) {
                            const mnemonic = instruction.mnemonic;
                            const opStr = instruction.opStr;

                            if (opStr.includes('[')) {
                                const capturedMnemonic = mnemonic;
                                const capturedOpStr = opStr;
                                const capturedOffset = addr.sub(modBase).toString(16);

                                iterator.putCallout(function (context) {
                                    const regs = [
                                        ['rax', context.rax],
                                        ['rbx', context.rbx],
                                        ['rcx', context.rcx],
                                        ['rdx', context.rdx],
                                        ['rsi', context.rsi],
                                        ['rdi', context.rdi],
                                        ['r8', context.r8],
                                        ['r9', context.r9],
                                    ];

                                    const strings = [];
                                    for (const [name, val] of regs) {
                                        const s = tryReadString(val);
                                        if (s) strings.push(`${name}="${s}"`);
                                    }

                                    if (strings.length > 0) {
                                        log.push(`[${capturedOffset}] ${capturedMnemonic} ${capturedOpStr} | ${strings.join(' ')}`);
                                    }
                                });
                            }
                        }

                        iterator.keep();
                    }
                }
            });
        },
        onLeave(retval) {
            Stalker.unfollow(this.tid);
            Stalker.flush();
            console.log(`[fin] LEAVE, ${log.length} string events captured`);

            const f = new File('/tmp/fin_strings.log', 'w');
            f.write(log.join('\n'));
            f.flush();
            f.close();

            console.log('Written to /tmp/fin_strings.log');
            console.log('[fin] return:', retval);
        }
    });
}

const modName = 'crab.cpython-314-x86_64-linux-gnu.so';
const poll = setInterval(() => {
    const m = Process.findModuleByName(modName);
    if (m) {
        clearInterval(poll);
        console.log('Found module at', m.base);
        hookIt(m);
    }
}, 100);

console.log('Polling for module...');