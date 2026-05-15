.section .text, "ax"
.global _user_entry
.global safe_load
_user_entry:
    bl user_main
    mov x8, #3
    svc #0
1:  b 1b
safe_load:
    ldr x0, [x0]
    ret
