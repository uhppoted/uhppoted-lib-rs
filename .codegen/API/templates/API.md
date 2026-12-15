# API
{{ range $function := .Functions }}
- [`{{ .Name }}`](#{{ .Name }}){{ end }}


---
{{template "preamble.md" .}}

## API
{{ range $function := .Functions }}
### `{{ .Name }}`
{{ range .Description}}
{{ . }}{{ end }}

```
pub fn {{ .Name }}(cfg: &Config{{ range .Args }}, {{ .Name }}: {{ .Type }}{{ end }}, timeout: Duration) -> Result<{{ .Returns }}>

where:
- {{ pad 10 "cfg"     }}  network configuration
{{- range .Args }}
- {{ pad 10 .Name     }}  {{ .Description }}{{end}}
- {{ pad 10 "timeout" }}  time limit on waiting for a response
```
Returns `Ok({{ .Returns }})` or `Error`.
{{ if gt (len .Errors) 0 }}
Raises:
{{ range .Errors }}
- {{ .Type }}{{end}}
{{ end }}
{{ end }}