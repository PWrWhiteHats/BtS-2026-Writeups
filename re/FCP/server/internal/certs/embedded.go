package certs

import (
	"crypto/aes"
	"crypto/cipher"
	"crypto/tls"
	"encoding/base64"
	"fmt"
)

var tableA = []byte{0xdd, 0x58, 0x39, 0x8e, 0x69, 0xaa, 0x01, 0xf9, 0x19, 0xdc, 0x60, 0x00, 0xcc, 0x74, 0x47, 0x87, 0x66, 0x54, 0x85, 0x4e, 0xbe, 0xc3, 0xd6, 0xe2, 0x0c, 0x5f, 0xae, 0x99, 0x70, 0x18, 0xd8, 0xc6}
var tableB = []byte{0x24, 0x73, 0x8d, 0xf5, 0x5d, 0xd1, 0xfb, 0x8a, 0x76, 0xde, 0x94, 0x64, 0x79, 0x01, 0x0c, 0x68, 0xfd, 0xf3, 0x28, 0xd3, 0xdb, 0xe0, 0x4f, 0xf9, 0x1b, 0xcb, 0x9c, 0x7d, 0x53, 0x71, 0x4d, 0x99}
var tableC = []byte{0x71, 0xe2, 0x80, 0x44, 0x05, 0xff, 0xc7, 0xf1, 0x09, 0xbb, 0x98, 0x90, 0x40, 0x80, 0x53, 0x5e, 0x38, 0xa6, 0x8c, 0x91, 0x40, 0x30, 0xb5, 0x10, 0xad, 0x96, 0x77, 0x69, 0x30, 0xf9, 0x5f, 0xd4}

const blobA = `zucNhCK2wXwFJ6NDehCie4jQmC3kjGQt6/hoilRXkQua3aUgrh6AfLZTe/g5bDq9i+Nxgvca1x7EYRSTIOtzxWLpe/kMy/x/0PNsLUB6SBWiFW/RQJAA8W9LatSBE3HXmx+Fhf9Y+I5QvRrSmNLxyaghYCVhnHa9VyTnwUlrvG97BbWtYuovCI44ytxKNzPRFPuTN9MQszzmBke+LzBbXCmJI/i/JFrlXs0u/3Wq5+14UpR2MjsKDFbe7ApR38MpWeczbMaZJzg7SaL5dRJZYu8hmG0RHTuiS+7aNF0QYEVBp49Mwh8jQofvG7ioiMjs0kLfsXecYJUoM0QxFVdfjSNuz4mLUQgOuZAdAcpoZmFWSQWeoA4l/JoUkptzJlwYTffOkjegQE5fDcsNIRE4CPdBmN5vyAxqQcfbdFR6Zpncb8fmcSBe6+L2cnrEQ910HE4s3Va5hXDrnnoWZzmcdZUv9T14tj9OeJouHiPRMbZa0XofuIVbCuBWm946iOWdQnqRt02CoRAPy/dJx3maGTGbznuPoGB2jHQ1Uee7NA1S+WJx8sBUjJ3E/wmn2v7Af9FFJIk/lrXgQIyWaZISbELpTWCw9WUTIslEj6cySDvgw8OfPb+eLfE83mhdpq/T05cO+2mXtB2Lk4RsOFWzTSzJ0cBzHmGTx+Hq8S1OyyuaVvam/XbpIRtQKLjioVGBhEoMCMNgobIZ2LOkRmpwAEFzC6raOhJtYSkoa3J2ssZZYhFci3Orjof9zzNxL/qGp1ZxZC7lRJkDjzxn3IJ3uAXrL8NKopvISebCVBRFjDwg+WYxKXN5ol+PD+yNmKq5dsquM6jIictTxjsPcZggmG1ZmBZOFubVa8mbOn5RBGwUZmaEsCA6eF0gD5bKCfIQlAQwKDq18k7X8ylY1PkyKZnG0to3A+UfsPvVJGnL0ph+uG6HF7XCd1C0VHwoii1PNuNpECP7LZtJlO8kJBOJ4sJo7Vz6LfugHjg7zLdSHzGXTH1CdLQrAJpe7eX+M+5jWAOvwIulHSkjgj67eCo3jqK7fmv8p8gdGcRC39xj4/gXNg30o+b5t9i1tjxkwvkQ3nN9LnTNmFW5y+twTrAvlBjmkGEKhrgNnJOHP64MCgvbHSVmUwBY1ZNpf0W6zuY1xXvJqbWpCjHLV/72GX3uGkc166wKeBQO0s43nEOAl1OIwYIrV7cEp2sNnX3joMy1wDtGRCAAOdzYo/3o+5xrHxvrkX0dcu23R9oyvUc8WVjYL/zIEvtzlSkELKHifuL9fYOEViCObMTzQW/sidf0YEax3VvtI1XYqS+E1mT2JtVuz9w17AcmCSobW8a5bEh2b8naUfFjBL+3Du5fuJa5weeDvNzRqryJ6tGIk73C8+aaLsEut+aBCMLeesG0sRdEzgL+0m/Sz6JUPmiqlSWvjyWp21LgdfNRfjaGsMXHdXn9nWnis236BtAsTgOHIi4D390eruJQq+ZOMc0tjy3Pp2KTw1lfA7FL2WNtJtHyN6AH70grLd0Jt1gZP6N9bg==`

const blobB = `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`

func LoadCertificate() (tls.Certificate, error) {
	certBlock, err := x(blobA)
	if err != nil {
		return tls.Certificate{}, fmt.Errorf("open certificate envelope: %w", err)
	}
	keyBlock, err := x(blobB)
	if err != nil {
		return tls.Certificate{}, fmt.Errorf("open key envelope: %w", err)
	}
	return tls.X509KeyPair(certBlock, keyBlock)
}

func x(encoded string) ([]byte, error) {
	wrapped, err := base64.StdEncoding.DecodeString(encoded)
	if err != nil {
		return nil, err
	}

	block, err := aes.NewCipher(y())
	if err != nil {
		return nil, err
	}
	gcm, err := cipher.NewGCM(block)
	if err != nil {
		return nil, err
	}
	if len(wrapped) < gcm.NonceSize() {
		return nil, fmt.Errorf("short envelope")
	}

	nonce := wrapped[:gcm.NonceSize()]
	ciphertext := wrapped[gcm.NonceSize():]
	return gcm.Open(nil, nonce, ciphertext, nil)
}

func y() []byte {
	key := make([]byte, 32)
	for i := range key {
		key[i] = tableA[i] ^ z(tableB[i], uint((i%7)+1)) ^ tableC[i]
	}
	return key
}

func z(value byte, shift uint) byte {
	shift &= 7
	if shift == 0 {
		return value
	}
	return value<<shift | value>>(8-shift)
}
