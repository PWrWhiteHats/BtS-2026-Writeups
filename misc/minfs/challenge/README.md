## Minfs

We are targeting a flag stored on a host with no utilities. Can you manage to get it?

Connection info `nc localhost 1337`

## Build

### Dependencies

Both `socat` and `bash` must be statically compiles as the are no dynamic libraries, nor ldd in container fs.

`socat-static`

```bash
git clone https://repo.or.cz/socat.git socat-src
cd socat-src
export CC=musl-gcc
export CFLAGS="-static -O2 -fstack-protector-all"
export LDFLAGS="-static -Wl,-z,relro,-z,now"
./configure --disable-openssl --disable-readline

make clean
make -j
cp socat ../socat
```

`bash-static`

```bash
wget https://ftp.gnu.org/gnu/bash/bash-5.3.tar.gz
tar -xzf bash-5.3.tar.gz
rm bash-5.3.tar.gz
cd bash-5.3
export CC=gcc
export CFLAGS="-static-pie -fstack-protector-all"
export LDFLAGS="-static-pie -Wl,-z,relro,-z,now"
./configure

make clean
make -j
cp bash ../bash
```

### Container

`misc/minfs`

Create and run docker image using 

```bash
./generator.py # if output/ not present  
docker compose up -d --build
```
