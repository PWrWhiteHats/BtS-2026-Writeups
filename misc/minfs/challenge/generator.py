#!/usr/bin/env python3
import matplotlib.pyplot as plt
from PIL import Image
import os

output = "output"
flag = open("flag").read().strip()
flag_temp = "flag.png"
shard_name = lambda i: f"{output}/shard_{i+1}.png"

print("Flag:", flag)

plt.figure(figsize=(10, 5))
plt.scatter(range(len(flag)), [ord(c) for c in flag], color="blue")
for i, c in enumerate(flag):
    plt.text(i, ord(c) - 4, str(ord(c)), ha="center", va="bottom", fontsize=6)
plt.title("Flag")
plt.xlim(-1, len(flag))
plt.grid()
plt.tight_layout()
plt.savefig(flag_temp)

os.makedirs(output,exist_ok=True)

img = Image.open(flag_temp)
width, height = img.size
n = 12
shard_width = width // n

for i in range(n):
    left = i * shard_width
    right = (i + 1) * shard_width if i < n - 1 else width
    shard = img.crop((left, 0, right, height))
    shard.save(shard_name(i))