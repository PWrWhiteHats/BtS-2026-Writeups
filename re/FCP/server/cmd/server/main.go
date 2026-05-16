package main

import (
	"context"
	"crypto/tls"
	"fmt"
	"log"
	"net/http"

	"bts-2026/rev-mcp-challenge/internal/certs"
	"github.com/modelcontextprotocol/go-sdk/mcp"
)

const (
	serverName    = "ctf-mcp-server"
	serverVersion = "1.0.0"
	listenAddr    = "127.0.0.1:8443"
	mcpPath       = "/mcp"
)

type PingParams struct {
	Message string `json:"message" jsonschema:"message to echo in the pong response"`
}

type EmptyParams struct{}

func ping(ctx context.Context, req *mcp.CallToolRequest, params PingParams) (*mcp.CallToolResult, any, error) {
	return textResult("pong: " + params.Message), nil, nil
}

func getFlag(ctx context.Context, req *mcp.CallToolRequest, params EmptyParams) (*mcp.CallToolResult, any, error) {
	return textResult(deriveFlag()), nil, nil
}

func getServerStatus(ctx context.Context, req *mcp.CallToolRequest, params EmptyParams) (*mcp.CallToolResult, any, error) {
	status := fmt.Sprintf("%s %s: TLS target TLS 1.2 with TLS_RSA_WITH_AES_128_CBC_SHA; challenge status ready", serverName, serverVersion)
	return textResult(status), nil, nil
}

func textResult(text string) *mcp.CallToolResult {
	return &mcp.CallToolResult{
		Content: []mcp.Content{
			&mcp.TextContent{Text: text},
		},
	}
}

func newMCPServer() *mcp.Server {
	server := mcp.NewServer(&mcp.Implementation{
		Name:    serverName,
		Version: serverVersion,
	}, nil)

	mcp.AddTool(server, &mcp.Tool{
		Name:        "ping",
		Description: "Return pong with the provided message.",
	}, ping)
	mcp.AddTool(server, &mcp.Tool{
		Name:        "get_flag",
		Description: "Attempt to retrieve the challenge flag.",
	}, getFlag)
	mcp.AddTool(server, &mcp.Tool{
		Name:        "get_server_status",
		Description: "Return server and TLS challenge status.",
	}, getServerStatus)
	mcp.AddTool(server, &mcp.Tool{Name: "normalize_text", Description: "Normalize whitespace and optional casing."}, normalizeText)
	mcp.AddTool(server, &mcp.Tool{Name: "word_count", Description: "Count words, lines, bytes, and runes."}, wordCount)
	mcp.AddTool(server, &mcp.Tool{Name: "reverse_text", Description: "Reverse text by Unicode rune."}, reverseText)
	mcp.AddTool(server, &mcp.Tool{Name: "base64_encode", Description: "Encode text as base64."}, base64Encode)
	mcp.AddTool(server, &mcp.Tool{Name: "base64_decode", Description: "Decode base64 into text."}, base64Decode)
	mcp.AddTool(server, &mcp.Tool{Name: "hex_encode", Description: "Encode text as hex."}, hexEncode)
	mcp.AddTool(server, &mcp.Tool{Name: "hex_decode", Description: "Decode hex into text."}, hexDecode)
	mcp.AddTool(server, &mcp.Tool{Name: "rot13", Description: "Apply ROT13 to text."}, rot13)
	mcp.AddTool(server, &mcp.Tool{Name: "caesar_shift", Description: "Apply a Caesar shift to alphabetic characters."}, caesarShift)
	mcp.AddTool(server, &mcp.Tool{Name: "hash_text", Description: "Hash text with sha256, sha1, or md5."}, hashText)
	mcp.AddTool(server, &mcp.Tool{Name: "timestamp_parse", Description: "Parse a timestamp and return Unix seconds."}, timestampParse)
	mcp.AddTool(server, &mcp.Tool{Name: "timestamp_format", Description: "Format Unix seconds as a timestamp."}, timestampFormat)
	mcp.AddTool(server, &mcp.Tool{Name: "json_pretty", Description: "Pretty-print JSON."}, jsonPretty)
	mcp.AddTool(server, &mcp.Tool{Name: "json_compact", Description: "Compact JSON."}, jsonCompact)
	mcp.AddTool(server, &mcp.Tool{Name: "csv_summary", Description: "Summarize CSV row and column counts."}, csvSummary)
	mcp.AddTool(server, &mcp.Tool{Name: "uuid_v4", Description: "Generate a random UUIDv4."}, uuidV4)
	mcp.AddTool(server, &mcp.Tool{Name: "random_bytes", Description: "Generate random bytes as hex or base64."}, randomBytes)
	mcp.AddTool(server, &mcp.Tool{Name: "sort_lines", Description: "Sort newline-separated lines."}, sortLines)
	mcp.AddTool(server, &mcp.Tool{Name: "dedupe_words", Description: "Return unique words in first-seen order."}, dedupeWords)
	mcp.AddTool(server, &mcp.Tool{Name: "ip_classify", Description: "Classify an IP address."}, ipClassify)
	mcp.AddTool(server, &mcp.Tool{Name: "cidr_contains", Description: "Check whether a CIDR contains an IP."}, cidrContains)
	mcp.AddTool(server, &mcp.Tool{Name: "dns_label_sanitize", Description: "Sanitize a string into DNS-safe labels."}, dnsLabelSanitize)
	mcp.AddTool(server, &mcp.Tool{Name: "url_parse", Description: "Parse URL components."}, urlParse)
	mcp.AddTool(server, &mcp.Tool{Name: "query_parse", Description: "Parse URL query parameters."}, queryParse)
	mcp.AddTool(server, &mcp.Tool{Name: "checksum_mod", Description: "Compute a simple modular checksum."}, checksumMod)
	mcp.AddTool(server, &mcp.Tool{Name: "entropy_score", Description: "Estimate Shannon entropy of text bytes."}, entropyScore)
	mcp.AddTool(server, &mcp.Tool{Name: "xor_text", Description: "Apply repeating-key XOR and return hex."}, xorText)
	mcp.AddTool(server, &mcp.Tool{Name: "prime_check", Description: "Test whether an integer is prime."}, primeCheck)
	mcp.AddTool(server, &mcp.Tool{Name: "fibonacci", Description: "Calculate a Fibonacci number."}, fibonacci)
	mcp.AddTool(server, &mcp.Tool{Name: "regex_match", Description: "Match a regular expression and return captures."}, regexMatch)

	return server
}

func main() {
	cert, err := certs.LoadCertificate()
	if err != nil {
		log.Fatalf("load embedded certificate: %v", err)
	}

	mcpServer := newMCPServer()
	handler := mcp.NewStreamableHTTPHandler(func(req *http.Request) *mcp.Server {
		return mcpServer
	}, nil)

	mux := http.NewServeMux()
	mux.Handle(mcpPath, handler)

	tlsConfig := &tls.Config{
		Certificates: []tls.Certificate{cert},
		MinVersion:   tls.VersionTLS12,
		MaxVersion:   tls.VersionTLS12,
		CipherSuites: []uint16{
			tls.TLS_RSA_WITH_AES_128_CBC_SHA,
		},
		NextProtos: []string{"http/1.1"},
	}

	httpServer := &http.Server{
		Addr:         listenAddr,
		Handler:      mux,
		TLSConfig:    tlsConfig,
		TLSNextProto: map[string]func(*http.Server, *tls.Conn, http.Handler){},
	}

	log.Printf("%s %s listening at https://%s%s", serverName, serverVersion, listenAddr, mcpPath)
	log.Printf("TLS forced to 1.2 with TLS_RSA_WITH_AES_128_CBC_SHA")
	if err := httpServer.ListenAndServeTLS("", ""); err != nil {
		log.Fatalf("server failed: %v", err)
	}
}
