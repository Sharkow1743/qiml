use qiml::model::{Document, Node, NodeBody};
use qiml::{from_str, to_string};

#[test]
fn test_spec_example_generic_document() {
    let input = r#"server host="0.0.0.0" port="8080" tls=true [
	route path="/api" | proxy-pass
	allow-origin | https://example.com
	plugins []
]
"#;

    let doc = from_str(input).expect("parse spec example generic document");
    assert_eq!(doc.nodes.len(), 1);

    let server = &doc.nodes[0];
    assert_eq!(server.name, "server");
    assert_eq!(server.get_str("host"), Some("0.0.0.0"));
    assert_eq!(server.get_str("port"), Some("8080"));
    assert_eq!(server.get_enum("tls"), Some("true"));

    let children = server.body.children().expect("server is a container");
    assert_eq!(children.len(), 3);

    assert_eq!(children[0].name, "route");
    assert_eq!(children[0].get_str("path"), Some("/api"));
    assert_eq!(children[0].body.value_text(), Some("proxy-pass"));

    assert_eq!(children[1].name, "allow-origin");
    assert_eq!(children[1].body.value_text(), Some("https://example.com"));

    assert_eq!(children[2].name, "plugins");
    assert_eq!(children[2].body, NodeBody::Container(Vec::new()));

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
	voice id="v1" role=primary kind=person | Lead
	voice id="v2" role=secondary kind=person | Harmony A
	source kind="provider" name="unison" | https://unison.betterlyrics.org/song/xyz
]
lyrics [
	line offset="00:48.554" duration="2.844" voice="v1" | Take ~away ~what ~I ~have ~known
		@ 0.461 0.515 1.266 1.582 2.271

	line offset="00:51.651" duration="4.810" voice="v1" :
		Lock ~me ~up ~so ~I ~feel ~my ~bones ~of ~steel
		@ 0.292 0.347 0.560 0.616 1.022 1.420 1.786 2.140 3.600

	bg offset="01:22.457" duration="1.5" voice="v2" | (Oh-~oh-~oh-~oh-~oh)
		@ 0.375 0.656 0.937 1.219

	line offset="01:25.000" duration="2.0" voice="v1 v2" | [Chorus] Plain line
]
"#;

    let doc = from_str(input).expect("parse spec example mlyr document");
    assert_eq!(doc.header.as_deref(), Some("mlyr"));
    assert_eq!(doc.nodes.len(), 2);

    let metadata = &doc.nodes[0];
    assert_eq!(metadata.name, "metadata");
    let meta_children = metadata.body.children().unwrap();
    assert_eq!(meta_children[0].name, "title");
    assert_eq!(meta_children[0].body.value_text(), Some("Impurities"));
    assert_eq!(meta_children[3].name, "voice");
    assert_eq!(meta_children[3].get_str("id"), Some("v1"));
    assert_eq!(meta_children[3].get_enum("role"), Some("primary"));
    assert_eq!(meta_children[3].get_enum("kind"), Some("person"));

    let lyrics = &doc.nodes[1];
    let lines = lyrics.body.children().unwrap();
    assert_eq!(lines[0].get_str("offset"), Some("00:48.554"));
    assert_eq!(
        lines[0].body.footer(),
        Some("0.461 0.515 1.266 1.582 2.271")
    );
    assert_eq!(lines[3].get_str("voice"), Some("v1 v2"));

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
        .with_enum("mode", "fast"),
    );

    let serialized = to_string(&doc).unwrap();

    assert!(serialized.starts_with("!custom\n"));
    assert!(serialized.contains("parent mode=fast [\n"));
    assert!(serialized.contains("\tleaf_node\n"));
    assert!(serialized.contains("\tempty_container []\n"));
    assert!(serialized.contains("esc=\"quote\\\" and \\nnewline\""));
    assert!(serialized.contains("\tval esc=\"quote\\\" and \\nnewline\" | some text\n"));
    assert!(serialized.contains("\t@ footer note\n"));
}
