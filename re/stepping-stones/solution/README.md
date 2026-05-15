# Solution

This solution uses decompilation analysis from Binary Ninja.

## Anti-Debugging Mechanism

There is a call to an anti-debugging function before the flag check:

```cpp
0040087a        if (__str._M_string_length == 0x20)
0040087a        {
004008b1            char* _M_p = __str._M_dataplus._M_p
004008b6            sub_4005f0()
004008c9            int64_t r8_1 = 0
004008cc            int64_t r9_1 = 0
004008e1            int64_t r10_2 = sx.q(data_403034) + 0xd
```

The function `sub_4005f0` serves two purposes:

1. It causes the binary to crash if the count of `0xcc` bytes (`int3` instructions,
representing software breakpoints) is altered.
2. It prevents the binary from accepting the correct key if the call is NOP'ed out.
This happens because skipping the function causes an out-of-bounds array check for
the input key. The check relies on the global variable `data_403034` (seen at
address `004008c5`), which must evaluate to `0` for successful execution.

### Disabling the Anti-Debug Checks

To debug the check logic, you can bypass the anti-debugging features by NOP'ing out the call to `sub_4005f0` and patching the `data_403034` variable so that it is always set to `0`.

## Win Condition

The success state triggers a call to `sub_400480` and a zero return value:

```cpp
0040095e                do
0040095e                {
0040094e                    uint64_t rsi_3
0040094e                    rsi_3.b = *((zx.q(rdx_6.d) & 0x1f) + r14_2 + &data_401680 + 0x10) == *i
00400952                    i = &i[1]
00400956                    rdx_6 += *(&data_401688 + r14_2)
00400959                    rcx_1 &= rsi_3.d
0040095e                } while (i != &_M_p[0x20])
0040095e                
00400967                if (r10_2 == r9_1 && rcx_1.b != 0)
00400967                {
00400982                    sub_400460()
00400987                    result = 0
00400989                    break
00400967                }
```

To find the correct license, we just need to note which characters the user input (`*i`) is being compared against during the 14th (and final) loop iteration.

Following this procedure yields the correct input key, which is also the final flag:

```text
BtSCTF{5T3P-P1NG-STON-ES00-8D9F}
```