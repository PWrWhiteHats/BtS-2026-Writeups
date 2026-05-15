# Crabuoros

The supplied wheel exposes `crab.check_serial_code()`. Reverse the native
extension to recover the expected order of the generated `drm.op_*()` calls,
then submit a base64-encoded Python snippet that imports `drm`, initializes the
state, executes the operations in order, and assigns `result = drm.fin()`.

One practical solve path is to run the challenge under Python and attach Frida
to intercept the final native function or dump the decoded flag state:

```sh
python solve.py &
frida -p "$(pgrep python)" -l stalker.js
```

The detailed working notes are in [writeup.md](writeup.md).
