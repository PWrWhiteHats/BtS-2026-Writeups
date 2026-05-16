# Crabuoros

The supplied wheel exposes `crab.check_serial_code()`. Reverse the native
extension to recover the expected order of the generated `drm.op_*()` calls,
then submit a base64-encoded Python snippet that imports `drm`, initializes the
state, executes the operations in order, and assigns `result = drm.fin()`.

The flag itself is being build after each op_* call, so after recovering the correct sequence you can extract it from memory at the `fin` function. I used Frida for that, code is in stalker.js

```sh
python solve.py &
frida -p "$(pgrep python)" -l stalker.js
```

The detailed working notes are in [writeup.md](writeup.md).
