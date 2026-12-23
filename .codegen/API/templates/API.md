# API
{{ range $function := .Functions }}
- [`{{ .Name }}`](#{{ .Name }}){{ end }}

{{ range $record := .Records }}
- [`{{ .Name }}`](#{{ lowercase .Name }}){{ end }}


---
{{template "overview" .}}

## API
{{ range $function := .Functions }}
### `{{ .Name }}`
{{ range .Description}}
{{ . }}{{ end }}

```
pub fn {{ .Name }}(cfg: &Config{{ range .Args }}, {{ .Name }}: {{ .Type }}{{ end }}, timeout: Duration) -> Result<{{ .Returns }}>

where:
- {{ pad 12 "cfg"     }}  network configuration
{{- range .Args }}
- {{ pad 12 .Name     }}  {{ .Description }}{{end}}
- {{ pad 12 "timeout" }}  time limit on waiting for a response
```
Returns `Ok({{ .Returns }})` or `Error`.
{{ if gt (len .Errors) 0 }}
Errors:
{{- range .Errors }}
- {{ .Type }}{{end}}
{{ end }}
{{ end }}
### structs
{{ range $record := .Records }}
#### `{{ .Name }}`
```{{ range $field := .Fields }}
{{ pad 16 .Name }} {{ pad 19 .Type }}  {{ .Description }}{{ end }}
```
{{ end }}
