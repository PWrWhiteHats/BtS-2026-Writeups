## Writeup for `misc/minfs`

Let's connect to the challenge

```bash
nc localhost 1337
ls
```

Nothing happened, but we weren't disconnected, perhaps it's a shell without stderr

```bash
ls 2>&1
/bin/bash: line 2: ls: command not found
```

We are now certain it is bash, but we're missing common binaries.

```bash
echo /*
/bin /dev /etc /flag /proc /sys
echo /flag/*
/flag/shard_1.png /flag/shard_10.png /flag/shard_11.png /flag/shard_12.png /flag/shard_2.png /flag/shard_3.png /flag/shard_4.png /flag/shard_5.png /flag/shard_6.png /flag/shard_7.png /flag/shard_8.png /flag/shard_9.png
```

We have to extract these `.png` files in order to proceed further.

### Extracting Flag Shards

We can only use builtin shell commands.

```bash
echo 'echo $(</flag/shard_1.png)' | nc localhost 1337 > shard_1.png
```

Typical `echo` fails as it misses null bytes `\0` which are necessary in PNG format. Let's use `printf`

```bash
nc localhost 1337 | tee shard_1.out
LC_ALL=C
i=0
printf 'i   byte\n'
while IFS= read -rd '' -n1 byte; do
  printf '%-3d %-3d\n' "$((i++))" "'$byte"
done < /flag/shard_1.png
```

We then have to merge these bytes back on our side.

```py
a = bytearray()
with open('res.out', 'r') as fin:
    data = fin.readlines()[1:]
    for b in data:
        b = b.strip()
        byte = b.split(" ")[-1]
        a.append(int(byte))
        
with open('flag.png', 'wb') as fout:
    fout.write(a)
```

And then merge the shards to read the answer.

![flag](./flag.png)

It is a simple ASCII sequence which we have to decode:

```
BtSCTF2026{00318f4bfrom_scratch_with_love3ff0e6b4}
```