.PHONY: cert build build-release run run-release clean

BINS := mcp-server mcp-server-release
CHALLENGE_BIN := ../challenge/mcp-server
GO_BUILD := CGO_ENABLED=0 go build -trimpath -ldflags "-s -w"

cert:
	openssl req -x509 -newkey rsa:2048 \
		-keyout server.key \
		-out server.crt \
		-days 365 \
		-nodes \
		-subj "/CN=mcp.ctf.local"
	openssl rsa -in server.key -out server.rsa.key

build:
	$(GO_BUILD) -o mcp-server ./cmd/server
	cp mcp-server $(CHALLENGE_BIN)

build-release:
	$(GO_BUILD) -tags realflag -o mcp-server-release ./cmd/server

run: build
	./mcp-server

run-release: build-release
	./mcp-server-release

clean:
	rm -f $(BINS) mcp-client server.crt server.key server.rsa.key traffic.pcapng server_key.pem
