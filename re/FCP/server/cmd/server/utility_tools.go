package main

import (
	"context"
	"crypto/md5"
	"crypto/rand"
	"crypto/sha1"
	"crypto/sha256"
	"encoding/base64"
	"encoding/csv"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"math"
	"net"
	"net/netip"
	"net/url"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"time"
	"unicode"

	"github.com/modelcontextprotocol/go-sdk/mcp"
)

type TextParams struct {
	Text string `json:"text" jsonschema:"text to process"`
}

type NormalizeTextParams struct {
	Text      string `json:"text" jsonschema:"text to normalize"`
	Lowercase bool   `json:"lowercase,omitempty" jsonschema:"lowercase the text before normalizing whitespace"`
	Trim      bool   `json:"trim,omitempty" jsonschema:"trim leading and trailing whitespace"`
}

type CaesarShiftParams struct {
	Text  string `json:"text" jsonschema:"text to shift"`
	Shift int    `json:"shift" jsonschema:"number of alphabet positions to shift"`
}

type HashTextParams struct {
	Text      string `json:"text" jsonschema:"text to hash"`
	Algorithm string `json:"algorithm,omitempty" jsonschema:"hash algorithm: sha256, sha1, or md5"`
}

type TimestampParseParams struct {
	Value  string `json:"value" jsonschema:"timestamp to parse"`
	Layout string `json:"layout,omitempty" jsonschema:"Go time layout; RFC3339 is used when empty"`
}

type TimestampFormatParams struct {
	Unix   int64  `json:"unix" jsonschema:"Unix timestamp in seconds"`
	Layout string `json:"layout,omitempty" jsonschema:"Go time layout; RFC3339 is used when empty"`
}

type CSVSummaryParams struct {
	Data      string `json:"data" jsonschema:"CSV data"`
	Delimiter string `json:"delimiter,omitempty" jsonschema:"single-character delimiter; comma is used when empty"`
}

type RandomBytesParams struct {
	Length   int    `json:"length" jsonschema:"number of random bytes to generate"`
	Encoding string `json:"encoding,omitempty" jsonschema:"hex or base64"`
}

type SortLinesParams struct {
	Text       string `json:"text" jsonschema:"newline-separated lines"`
	Descending bool   `json:"descending,omitempty" jsonschema:"sort lines descending"`
	Unique     bool   `json:"unique,omitempty" jsonschema:"remove duplicate lines"`
}

type IPClassifyParams struct {
	IP string `json:"ip" jsonschema:"IP address to classify"`
}

type CIDRContainsParams struct {
	CIDR string `json:"cidr" jsonschema:"CIDR range"`
	IP   string `json:"ip" jsonschema:"IP address to test"`
}

type URLParseParams struct {
	URL string `json:"url" jsonschema:"URL to parse"`
}

type QueryParseParams struct {
	Query string `json:"query" jsonschema:"URL query string to parse"`
}

type ChecksumModParams struct {
	Text    string `json:"text" jsonschema:"text to checksum"`
	Modulus int    `json:"modulus,omitempty" jsonschema:"modulus to apply; 65535 is used when empty"`
}

type XorTextParams struct {
	Text string `json:"text" jsonschema:"text to XOR"`
	Key  string `json:"key" jsonschema:"repeating XOR key"`
}

type PrimeCheckParams struct {
	N int `json:"n" jsonschema:"integer to test for primality"`
}

type FibonacciParams struct {
	N int `json:"n" jsonschema:"sequence index, capped at 92"`
}

type RegexMatchParams struct {
	Pattern string `json:"pattern" jsonschema:"regular expression pattern"`
	Text    string `json:"text" jsonschema:"text to match"`
}

type DNSLabelParams struct {
	Name string `json:"name" jsonschema:"name to convert into DNS-safe labels"`
}

type PadTextParams struct {
	Text  string `json:"text" jsonschema:"text to pad"`
	Width int    `json:"width" jsonschema:"target width"`
	Fill  string `json:"fill,omitempty" jsonschema:"fill character; space is used when empty"`
}

type ChunkTextParams struct {
	Text string `json:"text" jsonschema:"text to split"`
	Size int    `json:"size" jsonschema:"chunk size in runes"`
}

type RangeSumParams struct {
	Start int `json:"start" jsonschema:"inclusive start"`
	End   int `json:"end" jsonschema:"inclusive end"`
}

type PercentParams struct {
	Part  float64 `json:"part" jsonschema:"part value"`
	Whole float64 `json:"whole" jsonschema:"whole value"`
}

type ClampParams struct {
	Value float64 `json:"value" jsonschema:"value to clamp"`
	Min   float64 `json:"min" jsonschema:"minimum value"`
	Max   float64 `json:"max" jsonschema:"maximum value"`
}

type SlugifyParams struct {
	Text string `json:"text" jsonschema:"text to slugify"`
}

func normalizeText(ctx context.Context, req *mcp.CallToolRequest, p NormalizeTextParams) (*mcp.CallToolResult, any, error) {
	text := strings.Join(strings.Fields(p.Text), " ")
	if p.Trim {
		text = strings.TrimSpace(text)
	}
	if p.Lowercase {
		text = strings.ToLower(text)
	}
	return textResult(text), nil, nil
}

func wordCount(ctx context.Context, req *mcp.CallToolRequest, p TextParams) (*mcp.CallToolResult, any, error) {
	return textResult(fmt.Sprintf("words=%d lines=%d bytes=%d runes=%d", len(strings.Fields(p.Text)), countLines(p.Text), len(p.Text), len([]rune(p.Text)))), nil, nil
}

func reverseText(ctx context.Context, req *mcp.CallToolRequest, p TextParams) (*mcp.CallToolResult, any, error) {
	r := []rune(p.Text)
	for i, j := 0, len(r)-1; i < j; i, j = i+1, j-1 {
		r[i], r[j] = r[j], r[i]
	}
	return textResult(string(r)), nil, nil
}

func base64Encode(ctx context.Context, req *mcp.CallToolRequest, p TextParams) (*mcp.CallToolResult, any, error) {
	return textResult(base64.StdEncoding.EncodeToString([]byte(p.Text))), nil, nil
}

func base64Decode(ctx context.Context, req *mcp.CallToolRequest, p TextParams) (*mcp.CallToolResult, any, error) {
	data, err := base64.StdEncoding.DecodeString(strings.TrimSpace(p.Text))
	if err != nil {
		return nil, nil, err
	}
	return textResult(string(data)), nil, nil
}

func hexEncode(ctx context.Context, req *mcp.CallToolRequest, p TextParams) (*mcp.CallToolResult, any, error) {
	return textResult(hex.EncodeToString([]byte(p.Text))), nil, nil
}

func hexDecode(ctx context.Context, req *mcp.CallToolRequest, p TextParams) (*mcp.CallToolResult, any, error) {
	data, err := hex.DecodeString(strings.TrimSpace(p.Text))
	if err != nil {
		return nil, nil, err
	}
	return textResult(string(data)), nil, nil
}

func rot13(ctx context.Context, req *mcp.CallToolRequest, p TextParams) (*mcp.CallToolResult, any, error) {
	return textResult(shiftLetters(p.Text, 13)), nil, nil
}

func caesarShift(ctx context.Context, req *mcp.CallToolRequest, p CaesarShiftParams) (*mcp.CallToolResult, any, error) {
	return textResult(shiftLetters(p.Text, p.Shift)), nil, nil
}

func hashText(ctx context.Context, req *mcp.CallToolRequest, p HashTextParams) (*mcp.CallToolResult, any, error) {
	switch strings.ToLower(defaultString(p.Algorithm, "sha256")) {
	case "sha256":
		sum := sha256.Sum256([]byte(p.Text))
		return textResult(hex.EncodeToString(sum[:])), nil, nil
	case "sha1":
		sum := sha1.Sum([]byte(p.Text))
		return textResult(hex.EncodeToString(sum[:])), nil, nil
	case "md5":
		sum := md5.Sum([]byte(p.Text))
		return textResult(hex.EncodeToString(sum[:])), nil, nil
	default:
		return nil, nil, fmt.Errorf("unsupported algorithm %q", p.Algorithm)
	}
}

func timestampParse(ctx context.Context, req *mcp.CallToolRequest, p TimestampParseParams) (*mcp.CallToolResult, any, error) {
	t, err := time.Parse(defaultString(p.Layout, time.RFC3339), p.Value)
	if err != nil {
		return nil, nil, err
	}
	return textResult(fmt.Sprintf("unix=%d utc=%s", t.Unix(), t.UTC().Format(time.RFC3339))), nil, nil
}

func timestampFormat(ctx context.Context, req *mcp.CallToolRequest, p TimestampFormatParams) (*mcp.CallToolResult, any, error) {
	return textResult(time.Unix(p.Unix, 0).UTC().Format(defaultString(p.Layout, time.RFC3339))), nil, nil
}

func jsonPretty(ctx context.Context, req *mcp.CallToolRequest, p TextParams) (*mcp.CallToolResult, any, error) {
	var v any
	if err := json.Unmarshal([]byte(p.Text), &v); err != nil {
		return nil, nil, err
	}
	out, err := json.MarshalIndent(v, "", "  ")
	if err != nil {
		return nil, nil, err
	}
	return textResult(string(out)), nil, nil
}

func jsonCompact(ctx context.Context, req *mcp.CallToolRequest, p TextParams) (*mcp.CallToolResult, any, error) {
	var v any
	if err := json.Unmarshal([]byte(p.Text), &v); err != nil {
		return nil, nil, err
	}
	out, err := json.Marshal(v)
	if err != nil {
		return nil, nil, err
	}
	return textResult(string(out)), nil, nil
}

func csvSummary(ctx context.Context, req *mcp.CallToolRequest, p CSVSummaryParams) (*mcp.CallToolResult, any, error) {
	reader := csv.NewReader(strings.NewReader(p.Data))
	if p.Delimiter != "" {
		runes := []rune(p.Delimiter)
		if len(runes) != 1 {
			return nil, nil, fmt.Errorf("delimiter must be one rune")
		}
		reader.Comma = runes[0]
	}
	records, err := reader.ReadAll()
	if err != nil {
		return nil, nil, err
	}
	cols := 0
	if len(records) > 0 {
		cols = len(records[0])
	}
	return textResult(fmt.Sprintf("rows=%d columns=%d header=%v", len(records), cols, firstRecord(records))), nil, nil
}

func uuidV4(ctx context.Context, req *mcp.CallToolRequest, p EmptyParams) (*mcp.CallToolResult, any, error) {
	b := make([]byte, 16)
	if _, err := rand.Read(b); err != nil {
		return nil, nil, err
	}
	b[6] = (b[6] & 0x0f) | 0x40
	b[8] = (b[8] & 0x3f) | 0x80
	return textResult(fmt.Sprintf("%x-%x-%x-%x-%x", b[0:4], b[4:6], b[6:8], b[8:10], b[10:])), nil, nil
}

func randomBytes(ctx context.Context, req *mcp.CallToolRequest, p RandomBytesParams) (*mcp.CallToolResult, any, error) {
	if p.Length < 0 || p.Length > 4096 {
		return nil, nil, fmt.Errorf("length must be between 0 and 4096")
	}
	b := make([]byte, p.Length)
	if _, err := rand.Read(b); err != nil {
		return nil, nil, err
	}
	if strings.EqualFold(p.Encoding, "base64") {
		return textResult(base64.StdEncoding.EncodeToString(b)), nil, nil
	}
	return textResult(hex.EncodeToString(b)), nil, nil
}

func sortLines(ctx context.Context, req *mcp.CallToolRequest, p SortLinesParams) (*mcp.CallToolResult, any, error) {
	lines := strings.Split(strings.ReplaceAll(p.Text, "\r\n", "\n"), "\n")
	if p.Unique {
		lines = uniqueStrings(lines)
	}
	sort.Strings(lines)
	if p.Descending {
		for i, j := 0, len(lines)-1; i < j; i, j = i+1, j-1 {
			lines[i], lines[j] = lines[j], lines[i]
		}
	}
	return textResult(strings.Join(lines, "\n")), nil, nil
}

func dedupeWords(ctx context.Context, req *mcp.CallToolRequest, p TextParams) (*mcp.CallToolResult, any, error) {
	return textResult(strings.Join(uniqueStrings(strings.Fields(p.Text)), " ")), nil, nil
}

func ipClassify(ctx context.Context, req *mcp.CallToolRequest, p IPClassifyParams) (*mcp.CallToolResult, any, error) {
	ip, err := netip.ParseAddr(p.IP)
	if err != nil {
		return nil, nil, err
	}
	return textResult(fmt.Sprintf("ip=%s loopback=%t private=%t multicast=%t unspecified=%t", ip, ip.IsLoopback(), ip.IsPrivate(), ip.IsMulticast(), ip.IsUnspecified())), nil, nil
}

func cidrContains(ctx context.Context, req *mcp.CallToolRequest, p CIDRContainsParams) (*mcp.CallToolResult, any, error) {
	prefix, err := netip.ParsePrefix(p.CIDR)
	if err != nil {
		return nil, nil, err
	}
	ip, err := netip.ParseAddr(p.IP)
	if err != nil {
		return nil, nil, err
	}
	return textResult(strconv.FormatBool(prefix.Contains(ip))), nil, nil
}

func dnsLabelSanitize(ctx context.Context, req *mcp.CallToolRequest, p DNSLabelParams) (*mcp.CallToolResult, any, error) {
	labels := strings.Split(strings.ToLower(p.Name), ".")
	for i, label := range labels {
		labels[i] = sanitizeDNSLabel(label)
	}
	return textResult(strings.Join(labels, ".")), nil, nil
}

func urlParse(ctx context.Context, req *mcp.CallToolRequest, p URLParseParams) (*mcp.CallToolResult, any, error) {
	u, err := url.Parse(p.URL)
	if err != nil {
		return nil, nil, err
	}
	host := u.Hostname()
	port := u.Port()
	if parsedIP := net.ParseIP(host); parsedIP != nil {
		host = parsedIP.String()
	}
	return textResult(fmt.Sprintf("scheme=%s host=%s port=%s path=%s query=%s fragment=%s", u.Scheme, host, port, u.EscapedPath(), u.RawQuery, u.Fragment)), nil, nil
}

func queryParse(ctx context.Context, req *mcp.CallToolRequest, p QueryParseParams) (*mcp.CallToolResult, any, error) {
	values, err := url.ParseQuery(strings.TrimPrefix(p.Query, "?"))
	if err != nil {
		return nil, nil, err
	}
	out, err := json.MarshalIndent(values, "", "  ")
	if err != nil {
		return nil, nil, err
	}
	return textResult(string(out)), nil, nil
}

func checksumMod(ctx context.Context, req *mcp.CallToolRequest, p ChecksumModParams) (*mcp.CallToolResult, any, error) {
	modulus := p.Modulus
	if modulus == 0 {
		modulus = 65535
	}
	if modulus < 0 {
		return nil, nil, fmt.Errorf("modulus must be positive")
	}
	sum := 0
	for _, b := range []byte(p.Text) {
		sum = (sum + int(b)) % modulus
	}
	return textResult(strconv.Itoa(sum)), nil, nil
}

func entropyScore(ctx context.Context, req *mcp.CallToolRequest, p TextParams) (*mcp.CallToolResult, any, error) {
	if p.Text == "" {
		return textResult("0.000000 bits/byte"), nil, nil
	}
	counts := make(map[byte]int)
	for _, b := range []byte(p.Text) {
		counts[b]++
	}
	var entropy float64
	for _, count := range counts {
		prob := float64(count) / float64(len(p.Text))
		entropy -= prob * math.Log2(prob)
	}
	return textResult(fmt.Sprintf("%.6f bits/byte", entropy)), nil, nil
}

func xorText(ctx context.Context, req *mcp.CallToolRequest, p XorTextParams) (*mcp.CallToolResult, any, error) {
	if p.Key == "" {
		return nil, nil, fmt.Errorf("key must not be empty")
	}
	out := make([]byte, len(p.Text))
	key := []byte(p.Key)
	for i, b := range []byte(p.Text) {
		out[i] = b ^ key[i%len(key)]
	}
	return textResult(hex.EncodeToString(out)), nil, nil
}

func primeCheck(ctx context.Context, req *mcp.CallToolRequest, p PrimeCheckParams) (*mcp.CallToolResult, any, error) {
	return textResult(strconv.FormatBool(isPrime(p.N))), nil, nil
}

func fibonacci(ctx context.Context, req *mcp.CallToolRequest, p FibonacciParams) (*mcp.CallToolResult, any, error) {
	if p.N < 0 || p.N > 92 {
		return nil, nil, fmt.Errorf("n must be between 0 and 92")
	}
	a, b := uint64(0), uint64(1)
	for i := 0; i < p.N; i++ {
		a, b = b, a+b
	}
	return textResult(strconv.FormatUint(a, 10)), nil, nil
}

func regexMatch(ctx context.Context, req *mcp.CallToolRequest, p RegexMatchParams) (*mcp.CallToolResult, any, error) {
	re, err := regexp.Compile(p.Pattern)
	if err != nil {
		return nil, nil, err
	}
	matches := re.FindAllStringSubmatch(p.Text, 20)
	out, err := json.MarshalIndent(matches, "", "  ")
	if err != nil {
		return nil, nil, err
	}
	return textResult(string(out)), nil, nil
}

func padText(ctx context.Context, req *mcp.CallToolRequest, p PadTextParams) (*mcp.CallToolResult, any, error) {
	fill := " "
	if p.Fill != "" {
		fill = string([]rune(p.Fill)[0])
	}
	for len([]rune(p.Text)) < p.Width {
		p.Text = fill + p.Text
	}
	return textResult(p.Text), nil, nil
}

func chunkText(ctx context.Context, req *mcp.CallToolRequest, p ChunkTextParams) (*mcp.CallToolResult, any, error) {
	if p.Size <= 0 {
		return nil, nil, fmt.Errorf("size must be positive")
	}
	runes := []rune(p.Text)
	var chunks []string
	for len(runes) > 0 {
		n := p.Size
		if len(runes) < n {
			n = len(runes)
		}
		chunks = append(chunks, string(runes[:n]))
		runes = runes[n:]
	}
	out, err := json.Marshal(chunks)
	if err != nil {
		return nil, nil, err
	}
	return textResult(string(out)), nil, nil
}

func rangeSum(ctx context.Context, req *mcp.CallToolRequest, p RangeSumParams) (*mcp.CallToolResult, any, error) {
	start, end := p.Start, p.End
	if start > end {
		start, end = end, start
	}
	n := end - start + 1
	sum := n * (start + end) / 2
	return textResult(strconv.Itoa(sum)), nil, nil
}

func percent(ctx context.Context, req *mcp.CallToolRequest, p PercentParams) (*mcp.CallToolResult, any, error) {
	if p.Whole == 0 {
		return nil, nil, fmt.Errorf("whole must not be zero")
	}
	return textResult(fmt.Sprintf("%.4f%%", p.Part/p.Whole*100)), nil, nil
}

func clampNumber(ctx context.Context, req *mcp.CallToolRequest, p ClampParams) (*mcp.CallToolResult, any, error) {
	if p.Min > p.Max {
		return nil, nil, fmt.Errorf("min must be less than or equal to max")
	}
	return textResult(fmt.Sprintf("%g", math.Min(math.Max(p.Value, p.Min), p.Max))), nil, nil
}

func slugify(ctx context.Context, req *mcp.CallToolRequest, p SlugifyParams) (*mcp.CallToolResult, any, error) {
	return textResult(strings.Trim(sanitizeDNSLabel(p.Text), "-")), nil, nil
}

func shiftLetters(text string, shift int) string {
	shift = ((shift % 26) + 26) % 26
	return strings.Map(func(r rune) rune {
		switch {
		case r >= 'a' && r <= 'z':
			return 'a' + (r-'a'+rune(shift))%26
		case r >= 'A' && r <= 'Z':
			return 'A' + (r-'A'+rune(shift))%26
		default:
			return r
		}
	}, text)
}

func countLines(text string) int {
	if text == "" {
		return 0
	}
	return strings.Count(text, "\n") + 1
}

func defaultString(value, fallback string) string {
	if value == "" {
		return fallback
	}
	return value
}

func firstRecord(records [][]string) []string {
	if len(records) == 0 {
		return nil
	}
	return records[0]
}

func uniqueStrings(values []string) []string {
	seen := make(map[string]bool)
	var out []string
	for _, value := range values {
		if seen[value] {
			continue
		}
		seen[value] = true
		out = append(out, value)
	}
	return out
}

func sanitizeDNSLabel(value string) string {
	var b strings.Builder
	lastDash := false
	for _, r := range strings.ToLower(value) {
		ok := unicode.IsLetter(r) || unicode.IsDigit(r)
		if ok {
			b.WriteRune(r)
			lastDash = false
			continue
		}
		if !lastDash {
			b.WriteByte('-')
			lastDash = true
		}
	}
	out := strings.Trim(b.String(), "-")
	if len(out) > 63 {
		out = out[:63]
	}
	if out == "" {
		return "x"
	}
	return out
}

func isPrime(n int) bool {
	if n < 2 {
		return false
	}
	if n == 2 {
		return true
	}
	if n%2 == 0 {
		return false
	}
	for d := 3; d*d <= n; d += 2 {
		if n%d == 0 {
			return false
		}
	}
	return true
}
