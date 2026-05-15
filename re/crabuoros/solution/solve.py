import crab
from base64 import b64encode
from time import sleep

print("Waiting for Frida...")
sleep(
    15
)  # we cant just spawn the process with frida because crab is loaded at runtime, so we attach during this window
print("Running...")
order = """drm.op_39();drm.op_29();drm.op_28();drm.op_59();drm.op_37();drm.op_18();drm.op_30();drm.op_12();drm.op_55();drm.op_20();drm.op_51();drm.op_4();drm.op_14();drm.op_19();drm.op_27();drm.op_6();drm.op_26();drm.op_3();drm.op_8();drm.op_48();drm.op_32();drm.op_16();drm.op_60();drm.op_36();drm.op_63();drm.op_33();drm.op_24();drm.op_21();drm.op_58();drm.op_54();drm.op_56();drm.op_46();drm.op_42();drm.op_38();drm.op_34();drm.op_40();drm.op_7();drm.op_2();drm.op_17();drm.op_47();drm.op_13();drm.op_52();drm.op_22();drm.op_23();drm.op_53();drm.op_35();drm.op_11();drm.op_15()"""
print(crab.check_serial_code(b64encode(order.encode()).decode()))
