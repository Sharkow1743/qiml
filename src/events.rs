use crate::model::{Node, NodeBody, Param, ParamValue};
use std::borrow::Cow;

/// Streaming events emitted by [`Reader`](crate::Reader) and accepted by [`Writer`](crate::Writer)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event<'a> {
    /// Optional format header
    Header(Cow<'a, str>),
    /// Opening tag of a container
    Start(NodeStart<'a>),
    /// Closing tag of a container
    End(NodeEnd<'a>),
    /// An empty leaf or empty container
    Empty(NodeLeaf<'a>),
    /// A value node
    Value(NodeValue<'a>),
    /// End of Document
    Eof,
}

impl<'a> Event<'a> {
    pub fn into_owned(self) -> Event<'static> {
        match self {
            Event::Header(h) => Event::Header(Cow::Owned(h.into_owned())),
            Event::Start(s) => Event::Start(s.into_owned()),
            Event::End(e) => Event::End(e.into_owned()),
            Event::Empty(l) => Event::Empty(l.into_owned()),
            Event::Value(v) => Event::Value(v.into_owned()),
            Event::Eof => Event::Eof,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeStart<'a> {
    pub name: Cow<'a, str>,
    pub params: Vec<Param>,
}

impl<'a> NodeStart<'a> {
    pub fn new(name: impl Into<Cow<'a, str>>) -> Self {
        Self {
            name: name.into(),
            params: Vec::new(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn params(&self) -> &[Param] {
        &self.params
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|p| p.key == key)
            .map(|p| p.value.as_str())
    }

    pub fn get_value(&self, key: &str) -> Option<&ParamValue> {
        self.params.iter().find(|p| p.key == key).map(|p| &p.value)
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.get_value(key).and_then(ParamValue::as_string)
    }

    pub fn get_enum(&self, key: &str) -> Option<&str> {
        self.get_value(key).and_then(ParamValue::as_enum)
    }

    pub fn into_owned(self) -> NodeStart<'static> {
        NodeStart {
            name: Cow::Owned(self.name.into_owned()),
            params: self.params,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeEnd<'a> {
    pub name: Cow<'a, str>,
}

impl<'a> NodeEnd<'a> {
    pub fn new(name: impl Into<Cow<'a, str>>) -> Self {
        Self { name: name.into() }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn into_owned(self) -> NodeEnd<'static> {
        NodeEnd {
            name: Cow::Owned(self.name.into_owned()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeLeaf<'a> {
    pub name: Cow<'a, str>,
    pub params: Vec<Param>,
    pub is_container: bool,
}

impl<'a> NodeLeaf<'a> {
    pub fn new(name: impl Into<Cow<'a, str>>) -> Self {
        Self {
            name: name.into(),
            params: Vec::new(),
            is_container: false,
        }
    }

    pub fn new_container(name: impl Into<Cow<'a, str>>) -> Self {
        Self {
            name: name.into(),
            params: Vec::new(),
            is_container: true,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn is_container(&self) -> bool {
        self.is_container
    }

    pub fn params(&self) -> &[Param] {
        &self.params
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|p| p.key == key)
            .map(|p| p.value.as_str())
    }

    pub fn get_value(&self, key: &str) -> Option<&ParamValue> {
        self.params.iter().find(|p| p.key == key).map(|p| &p.value)
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.get_value(key).and_then(ParamValue::as_string)
    }

    pub fn get_enum(&self, key: &str) -> Option<&str> {
        self.get_value(key).and_then(ParamValue::as_enum)
    }

    pub fn into_owned(self) -> NodeLeaf<'static> {
        NodeLeaf {
            name: Cow::Owned(self.name.into_owned()),
            params: self.params,
            is_container: self.is_container,
        }
    }

    pub fn to_node(&self) -> Node {
        Node {
            name: self.name.to_string(),
            params: self.params.clone(),
            body: if self.is_container {
                NodeBody::Container(Vec::new())
            } else {
                NodeBody::Empty
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeValue<'a> {
    pub name: Cow<'a, str>,
    pub params: Vec<Param>,
    pub text: Cow<'a, str>,
    pub footer: Option<Cow<'a, str>>,
}

impl<'a> NodeValue<'a> {
    pub fn new(name: impl Into<Cow<'a, str>>, text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            name: name.into(),
            params: Vec::new(),
            text: text.into(),
            footer: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn footer(&self) -> Option<&str> {
        self.footer.as_deref()
    }

    pub fn params(&self) -> &[Param] {
        &self.params
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|p| p.key == key)
            .map(|p| p.value.as_str())
    }

    pub fn get_value(&self, key: &str) -> Option<&ParamValue> {
        self.params.iter().find(|p| p.key == key).map(|p| &p.value)
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.get_value(key).and_then(ParamValue::as_string)
    }

    pub fn get_enum(&self, key: &str) -> Option<&str> {
        self.get_value(key).and_then(ParamValue::as_enum)
    }

    pub fn into_owned(self) -> NodeValue<'static> {
        NodeValue {
            name: Cow::Owned(self.name.into_owned()),
            params: self.params,
            text: Cow::Owned(self.text.into_owned()),
            footer: self.footer.map(|f| Cow::Owned(f.into_owned())),
        }
    }

    pub fn to_node(&self) -> Node {
        Node {
            name: self.name.to_string(),
            params: self.params.clone(),
            body: NodeBody::Value {
                text: self.text.to_string(),
                footer: self.footer.as_ref().map(|f| f.to_string()),
            },
        }
    }
}
