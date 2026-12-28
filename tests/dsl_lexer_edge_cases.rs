use millmesh::dsl::parse_program;

#[test]
fn string_escape_error_paths_are_reported() {
    // Unknown escapes must not silently pass through as literal characters.
    let err = parse_program(r#""\q""#).unwrap_err();
    assert!(
        err.message.contains("unknown escape sequence '\\q'"),
        "got: {err}"
    );
    assert_eq!((err.line, err.col), (1, 4));

    // A raw newline inside a quoted string is rejected instead of spanning lines.
    let err = parse_program("\"line one\nline two\"").unwrap_err();
    assert!(
        err.message
            .contains("unterminated string literal (newline inside string)"),
        "got: {err}"
    );

    // A \u escape cut off by end of input reports a truncated escape.
    let err = parse_program(r#""\u12"#).unwrap_err();
    assert!(
        err.message.contains("truncated \\u escape in string"),
        "got: {err}"
    );

    // Non-hex digits in a four-digit \u escape name the bad escape.
    let err = parse_program(r#""\u12G4""#).unwrap_err();
    assert!(
        err.message.contains("invalid hex digit in \\u escape"),
        "got: {err}"
    );
}

#[test]
fn malformed_comments_and_out_of_range_numbers_are_rejected() {
    // Nested block comments still need enough closing delimiters.
    let err = parse_program("x = 1; /* outer /* inner */").unwrap_err();
    assert!(err.message.contains("unterminated block comment"), "got: {err}");

    // Numeric literals that overflow f64 are rejected by the lexer rather than
    // becoming an infinite value in the evaluator.
    for src in ["1e999", "-1e999"] {
        let err = parse_program(src).unwrap_err();
        assert!(
            err.message.contains("number out of range") && err.message.contains("1e999"),
            "{src}: got {err}"
        );
    }

    // A comment opened only after a complete expression still fails cleanly.
    let err = parse_program("/* never closed").unwrap_err();
    assert!(err.message.contains("unterminated block comment"), "got: {err}");
}

#[test]
fn deeply_nested_expressions_are_rejected_instead_of_overflowing_the_stack() {
    // Moderate nesting still parses normally.
    let ok = format!("x = {}1{};", "(".repeat(100), ")".repeat(100));
    parse_program(&ok).expect("100 nested parentheses should parse");

    // Runaway nesting used to exhaust the call stack and abort the process.
    for src in [
        format!("{}1{}", "(".repeat(10_000), ")".repeat(10_000)),
        format!("x = {}1;", "[".repeat(10_000)),
        format!("x = {}1;", "-".repeat(10_000)),
        format!("print({}1{});", "(".repeat(5_000), ")".repeat(5_000)),
    ] {
        let err = parse_program(&src).expect_err("deep nesting should be rejected");
        assert!(
            err.message.contains("expression nesting is too deep"),
            "unexpected error: {err}"
        );
    }

    // A long flat chain stays iterative and must keep parsing.
    let flat = format!("x = {}1;", "1 + ".repeat(2_000));
    parse_program(&flat).expect("flat chains are not nested");
}
