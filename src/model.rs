use crate::error::Result;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Document {
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "Option::is_none", default)
    )]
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
        crate::reader::Reader::from_str(s)?.read_document()
    }

    pub fn to_string(&self) -> Result<String> {
        let mut w = crate::writer::Writer::new(Vec::new());
        w.write_document(self)?;
        String::from_utf8(w.into_inner()).map_err(|e| crate::error::Error::custom(e.to_string()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Node {
    pub name: String,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "Vec::is_empty", default)
    )]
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

    pub fn with_key_value(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.params.push(Param::key_value(key, value));
        self
    }

    pub fn with_enum(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.params.push(Param::enum_value(key, value));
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

    pub fn body(&self) -> &NodeBody {
        &self.body
    }

    pub fn body_mut(&mut self) -> &mut NodeBody {
        &mut self.body
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ParamValue {
    String(String),
    Enum(String),
}

impl ParamValue {
    pub fn as_str(&self) -> &str {
        match self {
            Self::String(s) | Self::Enum(s) => s,
        }
    }

    pub fn as_string(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            Self::Enum(_) => None,
        }
    }

    pub fn as_enum(&self) -> Option<&str> {
        match self {
            Self::Enum(e) => Some(e),
            Self::String(_) => None,
        }
    }

    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_enum(&self) -> bool {
        matches!(self, Self::Enum(_))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Param {
    pub key: String,
    pub value: ParamValue,
}

impl Param {
    pub fn key_value(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: ParamValue::String(value.into()),
        }
    }

    pub fn string(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self::key_value(key, value)
    }

    pub fn enum_value(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: ParamValue::Enum(value.into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NodeBody {
    Empty,
    Container(Vec<Node>),
    Value {
        text: String,
        #[cfg_attr(
            feature = "serde",
            serde(skip_serializing_if = "Option::is_none", default)
        )]
        footer: Option<String>,
    },
}

impl NodeBody {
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
