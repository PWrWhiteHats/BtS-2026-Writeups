import sys
from pathlib import Path


cc_quota = Path("text").read_bytes().count(b"\xcc")
src = Path(sys.argv[1]).read_text().splitlines()

modifications = 0
for i, line in enumerate(src):
    if "int cc_quota =" in line:
        src[i] = f"int cc_quota = {cc_quota};"
        modifications += 1

assert modifications == 1

Path(sys.argv[1]).write_text("\n".join(src))
