{{ range $test := .Tests }}
    {{- range .Annotations}}
    #[{{ . }}]{{ end }}
    fn {{ .Name }}() {
        let expected: Msg = [
            {{- range $bytes := .Expected }}
            {{ $bytes }}{{ end }}
        ];

        let result = {{ .Function }}({{ join .Args }}).unwrap();

        assert_eq!(result, expected);
    }
{{ end }}