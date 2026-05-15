# WIP
find check_serial_code in the wheel -> find out the order of the functions needed -> craft a payload and intercept the final function with frida to dump the flag (or simulate the function chain execution yourself)

```sh
python solve.py &
frida -p $(pgrep python) -l stalker.js
```