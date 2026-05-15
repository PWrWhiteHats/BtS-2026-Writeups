Solution in steps
<br>
1.
<br>
binwalk -a picture1.png
<br>
2.
<br>
zip2john secret.zip > hash.txt
<br>
3.
<br>
john --wordlist=/path/to/rockyou.txt hash.txt
<br>
4.
<br>
unzip with obtained password
<br>
5.
<br>
Script reading even lsb from rgb, for example:
``` 

#!/bin/bash

if [ -z "$1" ]; then
    echo "Using: $0 <file>"
    exit 1
fi
magick "$1" -depth 8 rgb:- | od -v -An -t u1 | awk '
{
    for (i=1; i<=NF; i++) {
        #byte_idx starting at 0
        current_idx = total_bytes++
        #Only even index (0, 2, 4...2n)
        if (current_idx % 2 == 0) {
            #Extracting LSB
            bit = $i % 2
            char_code = (char_code * 2) + bit
            bit_count++
            if (bit_count == 8) {
                if (char_code > 0) printf("%c", char_code)
                char_code = 0
                bit_count = 0
            }
        }
    }
}
END { printf "\n" }
'
``` 
<br>
6.
<br>
./script.sh picture2.png
<br>
7.
<br>
decode from base64

