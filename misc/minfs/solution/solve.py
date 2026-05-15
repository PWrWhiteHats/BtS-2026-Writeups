a = bytearray()
with open('shard_1.out', 'r') as fin:
    data = fin.readlines()[1:]
    for b in data:
        b = b.strip()
        byte = b.split(" ")[-1]
        a.append(int(byte))
        
with open('shard_1.png', 'wb') as fout:
    fout.write(a)
