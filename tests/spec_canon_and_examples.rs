use qiml::model::{Document, Node, NodeBody};
use qiml::{from_str, to_string};

#[test]
fn test_spec_example_generic_document() {
    let input = r#"server host="0.0.0.0" port="8080" tls [
	route path="/api" | proxy-pass
	allow-origin | https://example.com
	plugins []
]
"#;

    let doc = from_str(input).expect("parse spec example generic document");
    assert_eq!(doc.nodes.len(), 1);

    let server = &doc.nodes[0];
    assert_eq!(server.name, "server");
    assert_eq!(server.get("host"), Some("0.0.0.0"));
    assert_eq!(server.get("port"), Some("8080"));
    assert!(server.has_flag("tls"));

    let children = server.body.children().expect("server is a container");
    assert_eq!(children.len(), 3);

    // route
    assert_eq!(children[0].name, "route");
    assert_eq!(children[0].get("path"), Some("/api"));
    assert_eq!(children[0].body.value_text(), Some("proxy-pass"));

    // allow-origin
    assert_eq!(children[1].name, "allow-origin");
    assert_eq!(children[1].body.value_text(), Some("https://example.com"));

    // plugins []
    assert_eq!(children[2].name, "plugins");
    assert_eq!(children[2].body, NodeBody::Container(Vec::new()));

    // Roundtrip verification
    let serialized = to_string(&doc).expect("serialize canonical document");
    let reparsed = from_str(&serialized).expect("reparse serialized document");
    assert_eq!(doc, reparsed);
}

#[test]
fn test_spec_example_mlyr_document() {
    let input = r#"!mlyr
metadata [
	title | Impurities
	artist | SleepyKats
	length | 04:00.001
	voices [
		primary id="v1" | Lead
		secondary id="v2" | Harmony A
		group id="v1000"
	]
	source type="provider" name="unison" | https://unison.betterlyrics.org/song/xyz
]
lyrics [
	line offset="00:48.554" duration="2.844" voice="v1" | Take ~away ~what ~I ~have ~known
		@ 0.461 0.515 1.266 1.582 2.271

	line offset="00:51.651" duration="4.810" voice="v1" :
		Lock ~me ~up ~so ~I ~feel ~my ~bones ~of ~steel
		@ 0.292 0.347 0.560 0.616 1.022 1.420 1.786 2.140 3.600

	bg offset="01:22.457" duration="1.5" voice="v2" | (Oh-~oh-~oh-~oh-~oh)
		@ 0.375 0.656 0.937 1.219

	line offset="01:25.000" duration="2.0" voice="v1" | [Chorus] Plain line
]
"#;

    let doc = from_str(input).expect("parse spec example mlyr document");
    assert_eq!(doc.header.as_deref(), Some("mlyr"));
    assert_eq!(doc.nodes.len(), 2);

    // metadata
    let metadata = &doc.nodes[0];
    assert_eq!(metadata.name, "metadata");
    let meta_children = metadata.body.children().unwrap();
    assert_eq!(meta_children[0].name, "title");
    assert_eq!(meta_children[0].body.value_text(), Some("Impurities"));

    // voices inside metadata
    let voices = &meta_children[3];
    assert_eq!(voices.name, "voices");
    let voice_children = voices.body.children().unwrap();
    assert_eq!(voice_children[2].name, "group");
    assert_eq!(voice_children[2].get("id"), Some("v1000"));
    assert_eq!(voice_children[2].body, NodeBody::Empty);

    // lyrics with footers
    let lyrics = &doc.nodes[1];
    assert_eq!(lyrics.name, "lyrics");
    let lines = lyrics.body.children().unwrap();

    // line 1 (| value with footer)
    assert_eq!(lines[0].name, "line");
    assert_eq!(lines[0].get("offset"), Some("00:48.554"));
    assert_eq!(
        lines[0].body.value_text(),
        Some("Take ~away ~what ~I ~have ~known")
    );
    assert_eq!(
        lines[0].body.footer(),
        Some("0.461 0.515 1.266 1.582 2.271")
    );

    // line 2 (: value with footer)
    assert_eq!(lines[1].name, "line");
    assert_eq!(
        lines[1].body.value_text(),
        Some("Lock ~me ~up ~so ~I ~feel ~my ~bones ~of ~steel")
    );
    assert_eq!(
        lines[1].body.footer(),
        Some("0.292 0.347 0.560 0.616 1.022 1.420 1.786 2.140 3.600")
    );

    // line 4 (no footer)
    assert_eq!(lines[3].body.footer(), None);
    assert_eq!(lines[3].body.value_text(), Some("[Chorus] Plain line"));

    // Ensure roundtrip matches
    let out = to_string(&doc).unwrap();
    let reparsed = from_str(&out).unwrap();
    assert_eq!(doc, reparsed);
}

#[test]
fn test_canonical_serialization_rules() {
    let mut doc = Document::with_header("custom");
    doc.nodes.push(
        Node::container(
            "parent",
            vec![
                Node::leaf("leaf_node"),
                Node::container("empty_container", Vec::new()),
                Node::value_with_footer("val", "some text", "footer note")
                    .with_key_value("esc", "quote\" and \nnewline"),
            ],
        )
        .with_flag("flag"),
    );

    let serialized = to_string(&doc).unwrap();

    // Check canonical rules:
    // 1. Header is emitted as "!custom\n"
    assert!(serialized.starts_with("!custom\n"));
    // 2. Tab indentation for containers
    assert!(serialized.contains("\tleaf_node\n"));
    // 3. Empty containers serialize as "[]", empty leaves without "[]"
    assert!(serialized.contains("\tempty_container []\n"));
    // 4. Escapes in parameter values
    assert!(serialized.contains("esc=\"quote\\\" and \\nnewline\""));
    // 5. Value and footer indentation
    assert!(serialized.contains("\tval esc=\"quote\\\" and \\nnewline\" | some text\n"));
    assert!(serialized.contains("\t@ footer note\n"));
}
