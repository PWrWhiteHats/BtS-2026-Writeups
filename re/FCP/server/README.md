# CTF MCP TLS Challenge

This project builds a real MCP server using the official Go SDK and Streamable HTTP transport. The server listens on `https://127.0.0.1:8443/mcp`, embeds its self-signed RSA certificate and private key in the binary, and intentionally forces TLS 1.2 with `TLS_RSA_WITH_AES_128_CBC_SHA`.

This is deliberately weak TLS for a CTF/reversing challenge. Private-key PCAP decryption works here because TLS 1.2 RSA key exchange is forced. It would not work for TLS 1.3 or TLS 1.2 ECDHE/DHE cipher suites.

## Build

```sh
make build
```

This creates:

```text
./mcp-server
```

To build the separate hardcoded-flag server variant:

```sh
make build-release
```

This creates `./mcp-server-release`. It is built from the same server code with the `realflag` build tag and makes `get_flag` return the hardcoded release flag.

## Run

```sh
make run
```

Run the hardcoded-flag variant with:

```sh
make run-release
```

The runtime server does not read `cert.pem`, `key.pem`, `server.crt`, or `server.key`. It stores AES-256-GCM encrypted certificate/key envelopes in `internal/certs/embedded.go`, reconstructs the AES key from masked byte shares, decrypts both PEM blocks in memory, then calls `tls.X509KeyPair` before starting with `ListenAndServeTLS("", "")`.

## TLS Checks

Verify the intended TLS 1.2 RSA cipher:

```sh
openssl s_client -connect 127.0.0.1:8443 -tls1_2 -cipher AES128-SHA
```

The connection should negotiate `AES128-SHA`, which is OpenSSL's name for `TLS_RSA_WITH_AES_128_CBC_SHA`.

Verify TLS 1.3 is rejected:

```sh
openssl s_client -connect 127.0.0.1:8443 -tls1_3
```

Verify ECDHE-only TLS 1.2 clients fail:

```sh
openssl s_client -connect 127.0.0.1:8443 -tls1_2 -cipher ECDHE-RSA-AES128-GCM-SHA256
```

## Capture Traffic

Start the server, then capture loopback traffic while using a real MCP client such as Claude Code:

```sh
sudo tcpdump -i lo -w traffic.pcapng port 8443
```

## Decrypt the PCAP

Recover and decrypt the embedded private key envelope from the binary, or instrument `internal/certs.LoadCertificate` locally to dump the decrypted key into `server_key.pem` for verification. Then run:

```sh
tshark -r traffic.pcapng \
  -o 'tls.keys_list:127.0.0.1,8443,http,server_key.pem' \
  -Y 'http || json' \
  -V
```

In Wireshark, open `traffic.pcapng`, go to TLS protocol preferences, add an RSA keys list entry for `127.0.0.1`, port `8443`, protocol `http`, and the recovered `server_key.pem`.

## Development Certificate

Generate a fresh RSA certificate and key for experimentation:

```sh
make cert
```

That target writes `server.crt`, `server.key`, and `server.rsa.key` in the working directory. The compiled challenge server still uses the encrypted envelopes embedded in source unless you re-encrypt new PEM material into `internal/certs/embedded.go`.
