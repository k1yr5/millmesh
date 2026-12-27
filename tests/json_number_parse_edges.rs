use millmesh::json::{fmt_number, Json};

#[test]
fn number_formatting_handles_zero_integers_and_fractions() {
    assert_eq!(fmt_number(0.0), "0");
    assert_eq!(fmt_number(-0.0), "0");
    assert_eq!(fmt_number(-42.0), "-42");
    assert_eq!(fmt_number(1234567890.0), "1234567890");
    assert_eq!(fmt_number(1.25), "1.25");
    assert_eq!(fmt_number(-0.5), "-0.5");
    assert_eq!(fmt_number(f64::NAN), "null");
    assert_eq!(fmt_number(f64::NEG_INFINITY), "null");

    // Integers at or past 1e15 fall back to the generic float formatter, and
    // every finite result must still parse back as JSON.
    let big = 1e15;
    let text = fmt_number(big);
    assert_eq!(Json::parse(&text).unwrap().as_f64(), Some(big));
}

#[test]
fn parser_reports_specific_errors_for_malformed_numbers_and_structures() {
    let cases = [
        ("01", "leading zeros"),
        ("-01", "leading zeros"),
        ("1.", "after decimal point"),
        ("1e", "exponent"),
        ("1e+", "exponent"),
        ("-", "invalid number"),
        ("[1,]", "unexpected character"),
        ("{\"a\":1,}", "expected string key"),
        ("[1 2]", "expected ',' or ']'"),
        ("{\"a\":1 \"b\":2}", "expected ',' or '}'"),
        ("\"bad\\u12\"", "invalid hex digit"),
        ("\"\\uD800x\"", "unpaired high surrogate"),
        ("\"\\uDC00\"", "unpaired low surrogate"),
        ("\"line\nbreak\"", "unescaped control character"),
        ("\"trailing\\", "unterminated escape"),
        ("true false", "trailing characters"),
    ];
    for (input, needle) in cases {
        let err = Json::parse(input).expect_err(input);
        assert!(
            err.contains(needle),
            "input {input:?}: expected {needle:?} in error, got {err:?}"
        );
    }
}

#[test]
fn whitespace_is_accepted_only_between_tokens() {
    assert_eq!(
        Json::parse(" \t\r\n { \"a\" : [ true , false , null ] } \n").unwrap(),
        Json::obj(vec![(
            "a",
            Json::arr(vec![Json::Bool(true), Json::Bool(false), Json::Null])
        )])
    );
    assert_eq!(Json::parse("  -0.25e+2  ").unwrap().as_f64(), Some(-25.0));
    for empty in ["", "\t\n"] {
        assert!(Json::parse(empty).unwrap_err().contains("unexpected end of input"));
    }
}
