use crate::error::{Error, Result};
use crate::events::Event;
use crate::model::{Document, Node, NodeBody, Param, ParamValue};
use crate::reader::trim_ws;
use std::borrow::Borrow;
use std::io::Write;

/// Escapes a quoted string
pub fn escape_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out
}

pub struct Writer<W: Write> {
    inner: W,
    indent_level: usize,
    indent_char: char,
    indent_count: usize,
}

impl<W: Write> Writer<W> {
    pub fn new(inner: W) -> Self {
        Self {
            inner,
            indent_level: 0,
            indent_char: '\t',
            indent_count: 1,
        }
    }

    pub fn set_indent(&mut self, indent_char: char, indent_count: usize) {
        self.indent_char = indent_char;
        self.indent_count = indent_count;
    }

    pub fn inner(&self) -> &W {
        &self.inner
    }

    pub fn inner_mut(&mut self) -> &mut W {
        &mut self.inner
    }

    pub fn into_inner(self) -> W {
        self.inner
    }

    fn write_indent(&mut self, level: usize) -> Result<()> {
        for _ in 0..level {
            for _ in 0..self.indent_count {
                write!(self.inner, "{}", self.indent_char).map_err(|e| Error::io(e.to_string()))?;
            }
        }
        Ok(())
    }

    fn write_params(&mut self, params: &[Param]) -> Result<()> {
        for p in params {
            write!(self.inner, " ").map_err(|e| Error::io(e.to_string()))?;
            match &p.value {
                ParamValue::String(val) => {
                    write!(self.inner, "{}=\"{}\"", p.key, escape_string(val))
                        .map_err(|e| Error::io(e.to_string()))?;
                }
                ParamValue::Enum(val) => {
                    write!(self.inner, "{}={}", p.key, val)
                        .map_err(|e| Error::io(e.to_string()))?;
                }
            }
        }
        Ok(())
    }

    /// Write a single event to the output
    pub fn write_event<'a>(&mut self, event: impl Borrow<Event<'a>>) -> Result<()> {
        match event.borrow() {
            Event::Header(h) => {
                writeln!(self.inner, "!{h}").map_err(|e| Error::io(e.to_string()))?;
            }
            Event::Start(start) => {
                self.write_indent(self.indent_level)?;
                write!(self.inner, "{}", start.name).map_err(|e| Error::io(e.to_string()))?;
                self.write_params(&start.params)?;
                writeln!(self.inner, " [").map_err(|e| Error::io(e.to_string()))?;
                self.indent_level += 1;
            }
            Event::End(_) => {
                if self.indent_level > 0 {
                    self.indent_level -= 1;
                }
                self.write_indent(self.indent_level)?;
                writeln!(self.inner, "]").map_err(|e| Error::io(e.to_string()))?;
            }
            Event::Empty(leaf) => {
                self.write_indent(self.indent_level)?;
                write!(self.inner, "{}", leaf.name).map_err(|e| Error::io(e.to_string()))?;
                self.write_params(&leaf.params)?;
                if leaf.is_container {
                    writeln!(self.inner, " []").map_err(|e| Error::io(e.to_string()))?;
                } else {
                    writeln!(self.inner).map_err(|e| Error::io(e.to_string()))?;
                }
            }
            Event::Value(val) => {
                self.write_indent(self.indent_level)?;
                write!(self.inner, "{}", val.name).map_err(|e| Error::io(e.to_string()))?;
                self.write_params(&val.params)?;
                if val.text.is_empty() {
                    writeln!(self.inner, " |").map_err(|e| Error::io(e.to_string()))?;
                } else {
                    writeln!(self.inner, " | {}", val.text)
                        .map_err(|e| Error::io(e.to_string()))?;
                }
                if let Some(ref footer) = val.footer {
                    let trimmed = trim_ws(footer);
                    if !trimmed.is_empty() {
                        self.write_indent(self.indent_level)?;
                        writeln!(self.inner, "@ {trimmed}")
                            .map_err(|e| Error::io(e.to_string()))?;
                    }
                }
            }
            Event::Eof => {
                self.inner.flush().map_err(|e| Error::io(e.to_string()))?;
            }
        }
        Ok(())
    }

    /// Recursively serializes a [`Document`]
    pub fn write_document(&mut self, doc: &Document) -> Result<()> {
        if let Some(ref h) = doc.header {
            self.write_event(Event::Header(std::borrow::Cow::Borrowed(h)))?;
        }
        for node in &doc.nodes {
            self.write_node(node)?;
        }
        self.write_event(Event::Eof)?;
        Ok(())
    }

    fn write_node(&mut self, node: &Node) -> Result<()> {
        match &node.body {
            NodeBody::Empty => {
                self.write_event(Event::Empty(crate::events::NodeLeaf {
                    name: std::borrow::Cow::Borrowed(&node.name),
                    params: node.params.clone(),
                    is_container: false,
                }))?;
            }
            NodeBody::Container(children) => {
                if children.is_empty() {
                    self.write_event(Event::Empty(crate::events::NodeLeaf {
                        name: std::borrow::Cow::Borrowed(&node.name),
                        params: node.params.clone(),
                        is_container: true,
                    }))?;
                } else {
                    self.write_event(Event::Start(crate::events::NodeStart {
                        name: std::borrow::Cow::Borrowed(&node.name),
                        params: node.params.clone(),
                    }))?;
                    for child in children {
                        self.write_node(child)?;
                    }
                    self.write_event(Event::End(crate::events::NodeEnd {
                        name: std::borrow::Cow::Borrowed(&node.name),
                    }))?;
                }
            }
            NodeBody::Value { text, footer } => {
                self.write_event(Event::Value(crate::events::NodeValue {
                    name: std::borrow::Cow::Borrowed(&node.name),
                    params: node.params.clone(),
                    text: std::borrow::Cow::Borrowed(text),
                    footer: footer.as_deref().map(std::borrow::Cow::Borrowed),
                }))?;
            }
        }
        Ok(())
    }
}
