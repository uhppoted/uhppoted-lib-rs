package codegen

import (
	"regexp"
	"strings"
	"text/template"
	"unicode"
)

var Functions = template.FuncMap{
	"pad":       Pad,
	"lowercase": LowerCase,
}

type KV struct {
	Name  string
	Value string
}

func SnakeCase(s string) string {
	tokens := regexp.MustCompile(`\s+|[-.:]+`).Split(s, -1)

	for i, token := range tokens[1:] {
		tokens[i+1] = strings.ToLower(token)
	}

	return strings.Join(tokens, "_")
}

func TitleCase(s string) string {
	tokens := regexp.MustCompile(`\s+|[-:]`).Split(s, -1)

	for i, token := range tokens {
		tokens[i] = capitalize(token)
	}

	return strings.Join(tokens, "")
}

func LowerCase(s string) string {
	return strings.ToLower(s)
}

func Pad(length int, s string) string {
	if len(s) >= length {
		return s
	}

	return s + strings.Repeat(" ", length-len(s))
}

func capitalize(s string) string {
	runes := []rune(s)

	if len(runes) > 0 {
		runes[0] = unicode.ToUpper(runes[0])
	}

	if strings.ToLower(string(runes)) == "ip" {
		return "IP"
	}

	if strings.ToLower(string(runes)) == "ipv4" {
		return "IPv4"
	}

	return string(runes)
}
