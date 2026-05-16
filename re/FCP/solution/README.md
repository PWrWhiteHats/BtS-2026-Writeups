# Solution

1. Reverse `mcp-server` and recover the AES-unwrapped RSA private key used by the embedded TLS certificate.
2. Save the recovered key as `server_key.pem`.
3. Decrypt `capture.pcapng` with Wireshark or tshark.

```sh
tshark -r capture.pcapng \
  -o 'tls.keys_list:127.0.0.1,8443,http,server_key.pem' \
  -Y 'http || json' \
  -V
```

The server intentionally forces TLS 1.2 RSA key exchange, so private-key PCAP decryption works.
