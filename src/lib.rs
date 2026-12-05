#[cfg(feature = "serde")]
pub mod de;
pub mod error;
pub mod events;
pub mod model;
pub mod reader;
#[cfg(feature = "serde")]
pub mod se;
pub mod writer;

#[cfg(feature = "serde")]
pub use de::{from_document, from_reader as de_from_reader, from_str as de_from_str};
pub use error::{Error, ErrorKind, Result};
pub use events::{Event, NodeEnd, NodeLeaf, NodeStart, NodeValue};
pub use model::{Document, Node, NodeBody, Param, ParamValue};
pub use reader::{Reader, trim_ws};
#[cfg(feature = "serde")]
pub use se::{to_document, to_string as se_to_string};
pub use writer::Writer;

/// Parse a QIML document from a string slice
pub fn from_str(s: &str) -> Result<Document> {
    Reader::from_str(s)?.read_document()
}

/// Serialize a QIML document into a string
pub fn to_string(doc: &Document) -> Result<String> {
    doc.to_string()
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
