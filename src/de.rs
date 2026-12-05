use crate::error::{Error, Result};
use crate::model::{Document, Node, NodeBody, ParamValue};
use crate::reader::Reader;
use serde::de::{
    DeserializeOwned, DeserializeSeed, Deserializer, IntoDeserializer, MapAccess, SeqAccess,
    Visitor,
};

/// Deserialize an instance of type `T` from an NBF string.
pub fn from_str<T: DeserializeOwned>(s: &str) -> Result<T> {
    let doc = Reader::from_str(s)?.read_document()?;
    T::deserialize(DocumentDeserializer { doc })
}

/// Deserialize an instance of type `T` from an IO reader.
pub fn from_reader<R: std::io::Read, T: DeserializeOwned>(reader: R) -> Result<T> {
    let doc = Reader::from_reader(reader)?.read_document()?;
    T::deserialize(DocumentDeserializer { doc })
}

/// Deserialize directly from an existing `Document` AST.
pub fn from_document<T: DeserializeOwned>(doc: Document) -> Result<T> {
    T::deserialize(DocumentDeserializer { doc })
}

struct DocumentDeserializer {
    doc: Document,
}

impl<'de> Deserializer<'de> for DocumentDeserializer {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        self.deserialize_map(visitor)
    }

    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        visitor.visit_map(DocumentMapAccess {
            header: self.doc.header,
            nodes: self.doc.nodes.into_iter(),
            current_value: None,
        })
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value> {
        self.deserialize_map(visitor)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct enum identifier ignored_any
    }
}

struct DocumentMapAccess {
    header: Option<String>,
    nodes: std::vec::IntoIter<Node>,
    current_value: Option<NodeOrHeader>,
}

enum NodeOrHeader {
    Header(String),
    Node(Node),
}

impl<'de> MapAccess<'de> for DocumentMapAccess {
    type Error = Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>> {
        if let Some(h) = self.header.take() {
            self.current_value = Some(NodeOrHeader::Header(h));
            return seed.deserialize("!header".into_deserializer()).map(Some);
        }

        if let Some(node) = self.nodes.next() {
            let key = node.name.clone();
            self.current_value = Some(NodeOrHeader::Node(node));
            return seed.deserialize(key.into_deserializer()).map(Some);
        }

        Ok(None)
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value> {
        match self.current_value.take() {
            Some(NodeOrHeader::Header(h)) => seed.deserialize(h.into_deserializer()),
            Some(NodeOrHeader::Node(n)) => seed.deserialize(NodeDeserializer { node: n }),
            None => Err(Error::custom("expected value in map access")),
        }
    }
}

pub struct NodeDeserializer {
    pub node: Node,
}

impl<'de> Deserializer<'de> for NodeDeserializer {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        match &self.node.body {
            NodeBody::Empty => {
                if self.node.params.is_empty() {
                    visitor.visit_unit()
                } else {
                    visitor.visit_map(NodeMapAccess::new(self.node))
                }
            }
            NodeBody::Value { text, footer: None } if self.node.params.is_empty() => {
                visitor.visit_str(text)
            }
            _ => visitor.visit_map(NodeMapAccess::new(self.node)),
        }
    }

    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        if let NodeBody::Value { ref text, .. } = self.node.body {
            visitor.visit_str(text)
        } else {
            self.deserialize_any(visitor)
        }
    }

    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        if let NodeBody::Value { text, .. } = self.node.body {
            visitor.visit_string(text)
        } else {
            self.deserialize_any(visitor)
        }
    }

    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        if let NodeBody::Container(children) = self.node.body {
            visitor.visit_seq(NodeSeqAccess {
                iter: children.into_iter(),
            })
        } else {
            visitor.visit_seq(NodeSeqAccess {
                iter: vec![self.node].into_iter(),
            })
        }
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value> {
        visitor.visit_map(NodeMapAccess::new(self.node))
    }

    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        visitor.visit_map(NodeMapAccess::new(self.node))
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        visitor.visit_some(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char
        bytes byte_buf unit unit_struct newtype_struct tuple
        tuple_struct enum identifier ignored_any
    }
}

enum NodeFieldEntry {
    Param { value: ParamValue },
    ValueText(String),
    Footer(String),
    ChildNode(Node),
}

struct NodeMapAccess {
    entries: std::vec::IntoIter<(String, NodeFieldEntry)>,
    current_value: Option<NodeFieldEntry>,
}

impl NodeMapAccess {
    fn new(node: Node) -> Self {
        let mut entries = Vec::new();

        for p in node.params {
            let key = format!("@{}", p.key);
            entries.push((key, NodeFieldEntry::Param { value: p.value }));
        }

        match node.body {
            NodeBody::Empty => {}
            NodeBody::Container(children) => {
                for child in children {
                    let key = child.name.clone();
                    entries.push((key, NodeFieldEntry::ChildNode(child)));
                }
            }
            NodeBody::Value { text, footer } => {
                entries.push(("$value".to_string(), NodeFieldEntry::ValueText(text)));
                if let Some(f) = footer {
                    entries.push(("$footer".to_string(), NodeFieldEntry::Footer(f)));
                }
            }
        }

        Self {
            entries: entries.into_iter(),
            current_value: None,
        }
    }
}

impl<'de> MapAccess<'de> for NodeMapAccess {
    type Error = Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>> {
        if let Some((k, entry)) = self.entries.next() {
            self.current_value = Some(entry);
            seed.deserialize(k.into_deserializer()).map(Some)
        } else {
            Ok(None)
        }
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value> {
        let entry = self
            .current_value
            .take()
            .ok_or_else(|| Error::custom("missing map value"))?;
        match entry {
            NodeFieldEntry::Param { value } => seed.deserialize(ParamValueDeserializer(value)),
            NodeFieldEntry::ValueText(text) => seed.deserialize(text.into_deserializer()),
            NodeFieldEntry::Footer(footer) => seed.deserialize(footer.into_deserializer()),
            NodeFieldEntry::ChildNode(child) => seed.deserialize(NodeDeserializer { node: child }),
        }
    }
}

struct NodeSeqAccess {
    iter: std::vec::IntoIter<Node>,
}

impl<'de> SeqAccess<'de> for NodeSeqAccess {
    type Error = Error;

    fn next_element_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>> {
        if let Some(node) = self.iter.next() {
            seed.deserialize(NodeDeserializer { node }).map(Some)
        } else {
            Ok(None)
        }
    }
}

struct ParamValueDeserializer(ParamValue);

impl ParamValueDeserializer {
    fn into_string(self) -> String {
        match self.0 {
            ParamValue::String(s) | ParamValue::Enum(s) => s,
        }
    }
}

impl<'de> Deserializer<'de> for ParamValueDeserializer {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        match self.0 {
            ParamValue::Enum(ref s) if s == "true" => visitor.visit_bool(true),
            ParamValue::Enum(ref s) if s == "false" => visitor.visit_bool(false),
            ParamValue::String(s) | ParamValue::Enum(s) => visitor.visit_string(s),
        }
    }

    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        match &self.0 {
            ParamValue::Enum(s) if s == "true" => visitor.visit_bool(true),
            ParamValue::Enum(s) if s == "false" => visitor.visit_bool(false),
            ParamValue::Enum(s) => Err(Error::custom(format!(
                "expected boolean enum (true/false), found '{s}'"
            ))),
            ParamValue::String(s) => Err(Error::custom(format!(
                "expected unquoted boolean (true/false), found quoted string \"{s}\""
            ))),
        }
    }

    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        match self.0 {
            ParamValue::String(s) => visitor.visit_string(s),
            ParamValue::Enum(e) => Err(Error::custom(format!(
                "expected quoted string, found unquoted enum '{e}'"
            ))),
        }
    }

    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        self.deserialize_str(visitor)
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        visitor.visit_some(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value> {
        match self.0 {
            ParamValue::Enum(e) => visitor.visit_enum(e.into_deserializer()),
            ParamValue::String(s) => Err(Error::custom(format!(
                "expected unquoted enum, found quoted string \"{s}\""
            ))),
        }
    }

    serde::forward_to_deserialize_any! {
        i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char
        bytes byte_buf unit unit_struct newtype_struct seq tuple
        tuple_struct map struct identifier ignored_any
    }
}
