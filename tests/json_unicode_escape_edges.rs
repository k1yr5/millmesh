use millmesh::json::Json;

#[test]
fn json_escape_errors_cover_invalid_low_surrogate_and_truncated_hex() {
    let invalid_low = Json::parse(r#""\uD800\u0041""#).unwrap_err();
    assert!(
        invalid_low.contains("invalid low surrogate"),
        "unexpected error: {invalid_low:?}"
    );

    let truncated = Json::parse("\"\\u12").unwrap_err();
    assert!(
        truncated.contains("truncated unicode escape"),
        "unexpected error: {truncated:?}"
    );
}

#[test]
fn short_control_escapes_serialize_canonically_and_roundtrip() {
    let value = Json::str("\u{08}\u{0C}\r\u{1F}");
    let text = value.to_string();
    assert_eq!(text, r#""\b\f\r\u001f""#);
    assert_eq!(Json::parse(&text).unwrap(), value);
}
