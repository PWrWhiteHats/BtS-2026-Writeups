//go:build !realflag

package main

import (
	"crypto/sha256"
	"encoding/base64"
	"encoding/binary"
	"encoding/hex"
	"strings"
)

func deriveFlag() string {
	seeds := []string{
		"Y3RmLW1jcC1zZXJ2ZXI=",
		"dGxzMTItcnNhLWtleC1vbmx5",
		"c3RyZWFtYWJsZS1odHRw",
		"bm90LXRoZS1mbGFn",
	}

	state := make([]byte, 32)
	binary.BigEndian.PutUint64(state[0:8], uint64(len(serverName)))
	binary.BigEndian.PutUint64(state[8:16], uint64(len(serverVersion)))
	copy(state[16:], []byte("mcp-rev-challenge"))

	for round := 0; round < 96; round++ {
		decoded, err := base64.StdEncoding.DecodeString(seeds[round%len(seeds)])
		if err != nil {
			decoded = []byte(seeds[round%len(seeds)])
		}

		block := sha256.Sum256(append(append([]byte{}, state...), decoded...))
		for i := range state {
			state[i] ^= block[(i+round)%len(block)] ^ byte((round*17+i*31)&0xff)
			state[i] = rotateFlagByte(state[i], uint((round+i)%8))
		}
	}

	encoded := hex.EncodeToString(state)
	chunks := []string{
		encoded[7:9],
		encoded[19:21],
		encoded[31:33],
		encoded[43:45],
	}
	candidate := strings.ToLower(strings.Join(chunks, ""))
	guard := sha256.Sum256([]byte(candidate + ":" + serverName + ":" + serverVersion))

	if guard[0] == 0xff && guard[1] == 0x42 && strings.HasPrefix(candidate, "flag") {
		return candidate
	}

	fallback := []byte{0xa1, 0x9c}
	for i := range fallback {
		fallback[i] ^= state[(i*13+5)%len(state)]
		fallback[i] ^= state[(i*29+11)%len(state)]
	}
	return string([]byte{fallback[0] ^ fallback[0] ^ 'n', fallback[1] ^ fallback[1] ^ 'o'})
}

func rotateFlagByte(value byte, shift uint) byte {
	shift &= 7
	if shift == 0 {
		return value
	}
	return value<<shift | value>>(8-shift)
}
