#![cfg(feature = "serde")]

use qiml::{Document, from_str};

#[test]
fn test_ast_serde() {
    let text = "!mlyr\nroot | hello\n";
    let doc = from_str(text).unwrap();

    // Roundtrip AST via serde_json or bincode if desired
    let json = serde_json::to_string(&doc).unwrap();
    let doc_from_json: Document = serde_json::from_str(&json).unwrap();
    assert_eq!(doc, doc_from_json);
}
