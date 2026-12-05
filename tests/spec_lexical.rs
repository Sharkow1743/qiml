use qiml::error::ErrorKind;
use qiml::{from_str, trim_ws};

#[test]
fn test_bom_stripping() {
    let with_bom = "\u{FEFF}root\n";
    let doc = from_str(with_bom).expect("BOM should be stripped");
    assert_eq!(doc.nodes.len(), 1);
    assert_eq!(doc.nodes[0].name, "root");

    let without_bom = "root\n";
    let doc2 = from_str(without_bom).expect("valid without BOM");
    assert_eq!(doc, doc2);
}

#[test]
fn test_line_endings_crlf_lf_and_eof() {
    // Unix LF
    let lf = "a\nb\n";
    assert_eq!(from_str(lf).unwrap().nodes.len(), 2);

    // Windows CRLF
    let crlf = "a\r\nb\r\n";
    assert_eq!(from_str(crlf).unwrap().nodes.len(), 2);

    // EOF on final line without trailing newline
    let no_eol = "a\nnode | value";
    let doc = from_str(no_eol).unwrap();
    assert_eq!(doc.nodes.len(), 2);
    assert_eq!(doc.nodes[1].body.value_text(), Some("value"));
}

#[test]
fn test_bare_carriage_return_error() {
    let bad = "root\rchild\n";
    let err = from_str(bad).unwrap_err();
    assert!(matches!(err.kind, ErrorKind::BareCarriageReturn));
}

#[test]
fn test_whitespace_trimming_preserves_non_ascii_whitespace() {
    // Only ASCII space (0x20) and tab (0x09) should be stripped
    assert_eq!(trim_ws(" \t hello \t "), "hello");

    // Preserves ideographic space U+3000 and non-breaking space U+00A0
    let text = "\u{3000}content\u{00A0}";
    let trimmed = trim_ws(text);
    assert_eq!(trimmed, text);

    // Within node values
    let input = "node | \u{3000}japanese\u{3000}\n";
    let doc = from_str(input).unwrap();
    assert_eq!(
        doc.nodes[0].body.value_text(),
        Some("\u{3000}japanese\u{3000}")
    );
}

#[test]
fn test_identifier_rules() {
    // Valid identifiers
    let valid = "_leading valid_name with-hyphen PascalCase UPPERCASE [ ]";
    assert!(from_str(valid).is_ok());

    // Case sensitive
    let doc = from_str("node\nNode\nNODE\n").unwrap();
    assert_eq!(doc.nodes[0].name, "node");
    assert_eq!(doc.nodes[1].name, "Node");
    assert_eq!(doc.nodes[2].name, "NODE");

    // Invalid start character
    let invalid_start = "123node\n";
    assert!(matches!(
        from_str(invalid_start).unwrap_err().kind,
        ErrorKind::InvalidIdentifier(_)
    ));

    let invalid_hyphen_start = "-node\n";
    assert!(from_str(invalid_hyphen_start).is_err());
}

#[test]
fn test_quoted_string_escapes() {
    let input = r#"node msg="Hello \"World\" \\ \n \r \t""#;
    let doc = from_str(input).unwrap();
    assert_eq!(
        doc.nodes[0].get_str("msg"),
        Some("Hello \"World\" \\ \n \r \t")
    );
}

#[test]
fn test_quoted_string_errors() {
    // Invalid escape sequence (\x)
    let bad_escape = r#"node key="hello \x world""#;
    assert!(matches!(
        from_str(bad_escape).unwrap_err().kind,
        ErrorKind::InvalidString(_)
    ));

    // Raw newline inside quotes
    let raw_newline = "node key=\"hello\nworld\"\n";
    assert!(matches!(
        from_str(raw_newline).unwrap_err().kind,
        ErrorKind::InvalidString(_)
    ));

    // Unclosed quote
    let unclosed = "node key=\"hello world\n";
    assert!(matches!(
        from_str(unclosed).unwrap_err().kind,
        ErrorKind::InvalidString(_)
    ));
}
