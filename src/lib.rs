pub mod error;
pub mod events;
pub mod model;
pub mod reader;
pub mod writer;

pub use error::{Error, ErrorKind, Result};
pub use events::{Event, NodeEnd, NodeLeaf, NodeStart, NodeValue};
pub use model::{Document, Node, NodeBody, Param};
pub use reader::{Reader, trim_ws};
pub use writer::Writer;

/// Parse a QIML document from a string slice
pub fn from_str(s: &str) -> Result<Document> {
    Reader::from_str(s)?.read_document()
}

/// Serialize a QIML document into a string
pub fn to_string(doc: &Document) -> Result<String> {
    let mut writer = Writer::new(Vec::new());
    writer.write_document(doc)?;
    let bytes = writer.into_inner();
    String::from_utf8(bytes).map_err(|e| Error::custom(e.to_string()))
}

/// Parse a QIML document from any [`std::io::Read`] stream
pub fn from_reader<R: std::io::Read>(reader: R) -> Result<Document> {
    Reader::from_reader(reader)?.read_document()
}

/// Serialize a QIML document to any [`std::io::Write`] destination
pub fn to_writer<W: std::io::Write>(writer: W, doc: &Document) -> Result<()> {
    let mut w = Writer::new(writer);
    w.write_document(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spec_example_generic() {
        let text = r#"server host="0.0.0.0" port="8080" tls [
	route path="/api" | proxy-pass
	allow-origin | https://example.com
	plugins []
]"#;

        let doc = from_str(text).expect("should parse generic doc");
        assert_eq!(doc.header, None);
        assert_eq!(doc.nodes.len(), 1);

        let server = &doc.nodes[0];
        assert_eq!(server.name, "server");
        assert_eq!(server.get("host"), Some("0.0.0.0"));
        assert_eq!(server.get("port"), Some("8080"));
        assert!(server.has_flag("tls"));

        let children = server.body.children().expect("children container");
        assert_eq!(children.len(), 3);
        assert_eq!(children[0].name, "route");
        assert_eq!(children[0].get("path"), Some("/api"));
        assert_eq!(children[0].body.value_text(), Some("proxy-pass"));

        assert_eq!(children[1].name, "allow-origin");
        assert_eq!(children[1].body.value_text(), Some("https://example.com"));

        assert_eq!(children[2].name, "plugins");
        assert_eq!(children[2].body, NodeBody::Container(Vec::new()));

        let roundtrip = to_string(&doc).expect("serialize");
        let doc2 = from_str(&roundtrip).expect("parse roundtrip");
        assert_eq!(doc, doc2);
    }

    #[test]
    fn test_spec_example_mlyr() {
        let text = r#"!mlyr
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

        let doc = from_str(text).expect("should parse mlyr");
        assert_eq!(doc.header.as_deref(), Some("mlyr"));
        assert_eq!(doc.nodes.len(), 2);

        let lyrics = &doc.nodes[1];
        let lyrics_children = lyrics.body.children().unwrap();
        assert_eq!(lyrics_children.len(), 4);

        // Next-line value (colon) node check
        let line2 = &lyrics_children[1];
        assert_eq!(line2.name, "line");
        assert_eq!(
            line2.body.value_text(),
            Some("Lock ~me ~up ~so ~I ~feel ~my ~bones ~of ~steel")
        );
        assert_eq!(
            line2.body.footer(),
            Some("0.292 0.347 0.560 0.616 1.022 1.420 1.786 2.140 3.600")
        );

        // Plain line with brackets in literal text
        let chorus = &lyrics_children[3];
        assert_eq!(chorus.body.value_text(), Some("[Chorus] Plain line"));

        let roundtrip = to_string(&doc).expect("serialize");
        let doc2 = from_str(&roundtrip).expect("parse roundtrip");
        assert_eq!(doc, doc2);
    }

    #[test]
    fn test_streaming_reader_writer() {
        let input = "root [\n\tchild | hello\n]\n";
        let mut reader = Reader::from_str(input).unwrap();
        let mut writer = Writer::new(Vec::new());

        loop {
            let ev = reader.read_event().unwrap();
            if matches!(ev, Event::Eof) {
                break;
            }
            writer.write_event(ev).unwrap();
        }

        let output = String::from_utf8(writer.into_inner()).unwrap();
        assert_eq!(output, "root [\n\tchild | hello\n]\n");
    }

    #[test]
    fn test_strict_rules() {
        // Bare CR
        assert!(matches!(
            from_str("foo\rbar\n").unwrap_err().kind,
            ErrorKind::BareCarriageReturn
        ));

        // Duplicate params
        assert!(matches!(
            from_str("node a=\"1\" a=\"2\"\n").unwrap_err().kind,
            ErrorKind::DuplicateParamKey(_)
        ));

        // Duplicate flag and key-value
        assert!(matches!(
            from_str("node a a=\"1\"\n").unwrap_err().kind,
            ErrorKind::DuplicateParamKey(_)
        ));

        // Whitespace around '='
        assert!(matches!(
            from_str("node a = \"1\"\n").unwrap_err().kind,
            ErrorKind::UnexpectedToken(_) | ErrorKind::InvalidParam(_)
        ));

        // Unquoted parameter
        assert!(matches!(
            from_str("node a=1\n").unwrap_err().kind,
            ErrorKind::InvalidParam(_)
        ));

        // Multiple headers
        assert!(matches!(
            from_str("!a\n!b\n").unwrap_err().kind,
            ErrorKind::MultipleHeaders
        ));

        // Header after node
        assert!(matches!(
            from_str("node\n!a\n").unwrap_err().kind,
            ErrorKind::HeaderAfterNode
        ));

        // Empty footer / no space footer
        assert!(matches!(
            from_str("node | val\n@foo\n").unwrap_err().kind,
            ErrorKind::InvalidFooter(_)
        ));
        assert!(matches!(
            from_str("node | val\n@   \n").unwrap_err().kind,
            ErrorKind::InvalidFooter(_)
        ));

        // Second consecutive footer
        assert!(matches!(
            from_str("node | val\n@ a\n@ b\n").unwrap_err().kind,
            ErrorKind::InvalidFooter(_)
        ));

        // Child node on same line as [
        assert!(matches!(
            from_str("node [ child\n]\n").unwrap_err().kind,
            ErrorKind::InvalidContainerSyntax(_)
        ));
    }

    #[test]
    fn test_preserve_non_ascii_whitespace() {
        // U+3000 ideographic space must not be trimmed
        let input = "node | \u{3000}content\u{3000} \t\n";
        let doc = from_str(input).unwrap();
        assert_eq!(
            doc.nodes[0].body.value_text(),
            Some("\u{3000}content\u{3000}")
        );
    }
}
