use crate::error::Result;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Document {
    pub header: Option<String>,
    pub nodes: Vec<Node>,
}

impl Document {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_header(header: impl Into<String>) -> Self {
        Self {
            header: Some(header.into()),
            nodes: Vec::new(),
        }
    }

    pub fn parse(s: &str) -> Result<Self> {
        crate::from_str(s)
    }

    pub fn to_string(&self) -> Result<String> {
        crate::to_string(self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub name: String,
    pub params: Vec<Param>,
    pub body: NodeBody,
}

impl Node {
    pub fn new(name: impl Into<String>, body: NodeBody) -> Self {
        Self {
            name: name.into(),
            params: Vec::new(),
            body,
        }
    }

    pub fn leaf(name: impl Into<String>) -> Self {
        Self::new(name, NodeBody::Empty)
    }

    pub fn empty_container(name: impl Into<String>) -> Self {
        Self::new(name, NodeBody::Container(Vec::new()))
    }

    pub fn container(name: impl Into<String>, children: Vec<Node>) -> Self {
        Self::new(name, NodeBody::Container(children))
    }

    pub fn value(name: impl Into<String>, text: impl Into<String>) -> Self {
        Self::new(
            name,
            NodeBody::Value {
                text: text.into(),
                footer: None,
            },
        )
    }

    pub fn value_with_footer(
        name: impl Into<String>,
        text: impl Into<String>,
        footer: impl Into<String>,
    ) -> Self {
        Self::new(
            name,
            NodeBody::Value {
                text: text.into(),
                footer: Some(footer.into()),
            },
        )
    }

    pub fn with_param(mut self, param: Param) -> Self {
        self.params.push(param);
        self
    }

    pub fn with_flag(mut self, key: impl Into<String>) -> Self {
        self.params.push(Param::flag(key));
        self
    }

    pub fn with_key_value(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.params.push(Param::key_value(key, value));
        self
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
            .and_then(|p| p.value.as_deref())
    }

    pub fn get_param(&self, key: &str) -> Option<&Param> {
        self.params.iter().find(|p| p.key == key)
    }

    pub fn has_flag(&self, key: &str) -> bool {
        self.params
            .iter()
            .any(|p| p.key == key && p.value.is_none())
    }

    pub fn body(&self) -> &NodeBody {
        &self.body
    }

    pub fn body_mut(&mut self) -> &mut NodeBody {
        &mut self.body
    }
}

/// A node parameter. Value is `None` for a flag, and `Some` for `key="value"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Param {
    pub key: String,
    pub value: Option<String>,
}

impl Param {
    pub fn flag(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: None,
        }
    }

    pub fn key_value(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: Some(value.into()),
        }
    }

    pub fn is_flag(&self) -> bool {
        self.value.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeBody {
    Empty,
    Container(Vec<Node>),
    Value {
        text: String,
        footer: Option<String>,
    },
}

impl NodeBody {
    pub fn is_empty(&self) -> bool {
        matches!(self, NodeBody::Empty)
    }

    pub fn is_container(&self) -> bool {
        matches!(self, NodeBody::Container(_))
    }

    pub fn is_value(&self) -> bool {
        matches!(self, NodeBody::Value { .. })
    }

    pub fn children(&self) -> Option<&[Node]> {
        match self {
            NodeBody::Container(c) => Some(c),
            _ => None,
        }
    }

    pub fn children_mut(&mut self) -> Option<&mut Vec<Node>> {
        match self {
            NodeBody::Container(c) => Some(c),
            _ => None,
        }
    }

    pub fn value_text(&self) -> Option<&str> {
        match self {
            NodeBody::Value { text, .. } => Some(text),
            _ => None,
        }
    }

    pub fn footer(&self) -> Option<&str> {
        match self {
            NodeBody::Value { footer, .. } => footer.as_deref(),
            _ => None,
        }
    }
}
