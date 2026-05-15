import marshal
import dis

test = 1
b = []
src = "test = 6969; xyz = test ^ 0xdeadc0de; b.append(xyz)"
code = compile(src, "<string>", "exec")
bytecode = marshal.dumps(code)
print(code)
print(dis.dis(code))
exec(code)
print(test)
