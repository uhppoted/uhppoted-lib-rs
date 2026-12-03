{{ range $test := .Tests }}
#[test]
#[allow(non_snake_case)]
fn {{ .Name }}_with_invalid_opcode() {
    let packet: Msg = [
            {{- range $bytes := .InvalidOpCode }}
            {{ $bytes }}{{ end }}
    ];

    let result = {{ .Function }}(&packet);
    let err = result.as_ref().unwrap_err();
    let expected = format!("Invalid reply function code ({:02x})",packet[1]);

    assert!(err.to_string().contains(&expected));
}
{{ end }}