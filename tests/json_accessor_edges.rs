use millmesh::json::Json;

#[test]
fn accessors_reject_mismatched_json_types() {
    let value = Json::parse(r#"{"s":"text","n":3.5,"b":false,"a":[1,2],"o":{"k":"v"},"z":null}"#)
        .expect("valid document");

    let s = value.get("s").unwrap();
    assert_eq!(s.as_str(), Some("text"));
    assert_eq!(s.as_f64(), None);
    assert_eq!(s.as_bool(), None);
    assert_eq!(s.as_array(), None);
    assert_eq!(s.as_object(), None);
    assert!(!s.is_null());

    let n = value.get("n").unwrap();
    assert_eq!(n.as_f64(), Some(3.5));
    assert_eq!(n.as_str(), None);
    assert_eq!(n.as_bool(), None);
    assert_eq!(n.as_array(), None);
    assert_eq!(n.as_object(), None);

    let b = value.get("b").unwrap();
    assert_eq!(b.as_bool(), Some(false));
    assert_eq!(b.as_str(), None);
    assert_eq!(b.as_f64(), None);

    let a = value.get("a").unwrap();
    assert_eq!(a.as_array().unwrap().len(), 2);
    assert_eq!(a.as_object(), None);

    let o = value.get("o").unwrap();
    assert_eq!(o.as_object().unwrap().len(), 1);
    assert_eq!(o.as_array(), None);
    assert_eq!(o.get("k").and_then(Json::as_str), Some("v"));

    let z = value.get("z").unwrap();
    assert!(z.is_null());
    assert_eq!(z.as_str(), None);
    assert_eq!(z.as_f64(), None);
    assert_eq!(z.as_bool(), None);
    assert_eq!(z.as_array(), None);
    assert_eq!(z.as_object(), None);

    assert!(value.get("missing").is_none());
    assert!(s.get("nested").is_none());
    assert_eq!(Json::Null.get("x"), None);
}

#[test]
fn escaped_strings_and_surrogate_pairs_parse_to_scalar_values() {
    assert_eq!(
        Json::parse(r#""line\tbreak\/slash\\quote\"slash""#).unwrap(),
        Json::str("line\tbreak/slash\\quote\"slash")
    );
    assert_eq!(
        Json::parse(r#""hello\u0020\u4e16\u754c""#).unwrap(),
        Json::str("hello 世界")
    );
    assert_eq!(
        Json::parse(r#""\uD83D\uDE00""#).unwrap(),
        Json::str("😀")
    );
    assert_eq!(
        Json::parse(r#""\u0008\u000C\u000A\u000D""#).unwrap(),
        Json::str("\u{08}\u{0C}\n\r")
    );
    // Raw UTF-8 bytes in strings are kept as-is, including astral code points.
    assert_eq!(Json::parse("\"äö 😀\"").unwrap().as_str(), Some("äö 😀"));
}

#[test]
fn pretty_printing_keeps_scalar_arrays_compact_and_nests_objects() {
    assert_eq!(Json::obj(vec![]).pretty(), "{}");
    assert_eq!(Json::arr(vec![]).pretty(), "[]");
    assert_eq!(Json::arr(vec![Json::Num(1.0), Json::Bool(true)]).pretty(), "[1,true]");
    let nested = Json::obj(vec![
        ("rows", Json::arr(vec![Json::obj(vec![("id", Json::Num(7.0))])])),
        ("ok", Json::Bool(true)),
    ]);
    assert_eq!(
        nested.pretty(),
        "{\n  \"rows\": [\n    {\n      \"id\": 7\n    }\n  ],\n  \"ok\": true\n}"
    );
    assert_eq!(Json::parse(&nested.pretty()).unwrap(), nested);
}
