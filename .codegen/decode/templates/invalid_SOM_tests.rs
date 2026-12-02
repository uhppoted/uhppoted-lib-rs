{{ range $test := .Tests }}
#[test]
#[allow(non_snake_case)]
fn {{ .Name }}_with_invalid_SOM() {
    let packet: Msg = [
            {{- range $bytes := .InvalidSOM }}
            {{ $bytes }}{{ end }}
    ];

    let result = {{ .Function }}(&packet);
    let err = result.as_ref().unwrap_err();

    assert!(err.to_string().contains("Invalid reply start of message byte (13)"));
}
{{ end }}