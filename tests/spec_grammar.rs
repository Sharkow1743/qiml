use qiml::error::ErrorKind;
use qiml::from_str;
use qiml::model::NodeBody;

#[test]
fn test_header_validation() {
    // Valid header
    let doc = from_str("!mlyr\nnode\n").unwrap();
    assert_eq!(doc.header.as_deref(), Some("mlyr"));

    // Multiple headers forbidden
    let dup = "!mlyr\n!other\nnode\n";
    assert!(matches!(
        from_str(dup).unwrap_err().kind,
        ErrorKind::MultipleHeaders
    ));

    // Header after node forbidden
    let after_node = "node\n!mlyr\n";
    assert!(matches!(
        from_str(after_node).unwrap_err().kind,
        ErrorKind::HeaderAfterNode
    ));

    // Trailing tokens on header forbidden
    let trailing = "!mlyr extra\nnode\n";
    assert!(matches!(
        from_str(trailing).unwrap_err().kind,
        ErrorKind::InvalidHeader(_)
    ));
}

#[test]
fn test_parameter_syntax() {
    // Mixed enum and key-value strings
    let doc = from_str(r#"node mode=fast key="value" enabled=true"#).unwrap();
    let node = &doc.nodes[0];
    assert_eq!(node.get_enum("mode"), Some("fast"));
    assert_eq!(node.get_str("mode"), None);
    assert_eq!(node.get_str("key"), Some("value"));
    assert_eq!(node.get_enum("key"), None);
    assert_eq!(node.get_enum("enabled"), Some("true"));

    // Bare flags are forbidden
    let bare_flag = "node flag\n";
    assert!(matches!(
        from_str(bare_flag).unwrap_err().kind,
        ErrorKind::InvalidParam(_)
    ));

    // Unquoted non-identifier values are forbidden
    let unquoted_num = "node key=123\n";
    assert!(matches!(
        from_str(unquoted_num).unwrap_err().kind,
        ErrorKind::InvalidParam(_)
    ));

    // Whitespace around '=' is forbidden
    let space_after = "node key= \"value\"\n";
    assert!(matches!(
        from_str(space_after).unwrap_err().kind,
        ErrorKind::InvalidParam(_)
    ));

    let space_before = "node key =\"value\"\n";
    assert!(from_str(space_before).is_err());
}

#[test]
fn test_duplicate_parameter_keys_forbidden() {
    let dup_kv = r#"node key="a" key="b""#;
    assert!(matches!(
        from_str(dup_kv).unwrap_err().kind,
        ErrorKind::DuplicateParamKey(k) if k == "key"
    ));

    let dup_enum_kv = r#"node key=a key="b""#;
    assert!(matches!(
        from_str(dup_enum_kv).unwrap_err().kind,
        ErrorKind::DuplicateParamKey(k) if k == "key"
    ));
}

#[test]
fn test_container_syntax() {
    // Empty inline container
    let empty_inline = "box []\n";
    let doc = from_str(empty_inline).unwrap();
    assert!(matches!(doc.nodes[0].body, NodeBody::Container(ref c) if c.is_empty()));

    // Multi-line container
    let multi = "box [\n\titem1\n\titem2\n]\n";
    let doc = from_str(multi).unwrap();
    if let NodeBody::Container(children) = &doc.nodes[0].body {
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].name, "item1");
        assert_eq!(children[1].name, "item2");
    } else {
        panic!("expected container body");
    }

    // Children on same line as '[' forbidden
    let bad_open = "box [ item1\n]\n";
    assert!(matches!(
        from_str(bad_open).unwrap_err().kind,
        ErrorKind::InvalidContainerSyntax(_)
    ));

    // Children or tokens on same line as ']' forbidden
    let bad_close = "box [\nitem1\n] extra\n";
    assert!(matches!(
        from_str(bad_close).unwrap_err().kind,
        ErrorKind::InvalidContainerSyntax(_)
    ));

    // Unclosed container at EOF
    let unclosed = "box [\nitem1\n";
    assert!(matches!(
        from_str(unclosed).unwrap_err().kind,
        ErrorKind::UnmatchedOpenBracket(_)
    ));

    // Unmatched closing ']'
    let extra_close = "]\n";
    assert!(matches!(
        from_str(extra_close).unwrap_err().kind,
        ErrorKind::UnmatchedCloseBracket
    ));
}

#[test]
fn test_value_syntax_pipe_and_colon() {
    // Inline '|' value: all content is literal
    let input = "node | literal [brackets] and \"quotes\" @and-at\n";
    let doc = from_str(input).unwrap();
    assert_eq!(
        doc.nodes[0].body.value_text(),
        Some("literal [brackets] and \"quotes\" @and-at")
    );

    // Empty '|' value
    let empty_val = "node |\n";
    let doc = from_str(empty_val).unwrap();
    assert_eq!(doc.nodes[0].body.value_text(), Some(""));

    // Next-line ':' value
    let colon_input = "node :\n\tindented value line\n";
    let doc = from_str(colon_input).unwrap();
    assert_eq!(doc.nodes[0].body.value_text(), Some("indented value line"));

    // Next-line ':' value that is blank
    let colon_blank = "node :\n\n";
    let doc = from_str(colon_blank).unwrap();
    assert_eq!(doc.nodes[0].body.value_text(), Some(""));

    // Reaching EOF immediately after ':' is forbidden
    let colon_eof = "node :";
    assert!(matches!(
        from_str(colon_eof).unwrap_err().kind,
        ErrorKind::InvalidValueSyntax(_)
    ));

    // Tokens on ':' line are forbidden
    let colon_tokens = "node : extra\nvalue\n";
    assert!(matches!(
        from_str(colon_tokens).unwrap_err().kind,
        ErrorKind::InvalidValueSyntax(_)
    ));
}

#[test]
fn test_footer_syntax() {
    // Valid footer after '|'
    let pipe_footer = "node | value\n\t@ footer text\n";
    let doc = from_str(pipe_footer).unwrap();
    assert_eq!(doc.nodes[0].body.footer(), Some("footer text"));

    // Valid footer after ':'
    let colon_footer = "node :\n\tvalue\n\t@ colon footer\n";
    let doc = from_str(colon_footer).unwrap();
    assert_eq!(doc.nodes[0].body.footer(), Some("colon footer"));

    // Bare '@' forbidden
    let bare_at = "node | value\n@\n";
    assert!(matches!(
        from_str(bare_at).unwrap_err().kind,
        ErrorKind::InvalidFooter(_)
    ));

    // Missing space after '@' forbidden
    let no_space = "node | value\n@footer\n";
    assert!(matches!(
        from_str(no_space).unwrap_err().kind,
        ErrorKind::InvalidFooter(_)
    ));

    // Second consecutive '@' line forbidden
    let double_at = "node | value\n@ f1\n@ f2\n";
    assert!(matches!(
        from_str(double_at).unwrap_err().kind,
        ErrorKind::InvalidFooter(_)
    ));

    // Orphan '@' without preceding value node
    let orphan = "@ footer\n";
    assert!(matches!(
        from_str(orphan).unwrap_err().kind,
        ErrorKind::InvalidFooter(_)
    ));

    // Blank line separating value and footer makes '@' an invalid orphan
    let separated = "node | val\n\n@ footer\n";
    assert!(matches!(
        from_str(separated).unwrap_err().kind,
        ErrorKind::InvalidFooter(_)
    ));
}
