use thiserror::Error;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
#[error("qiml error at line {line}, column {column}: {kind}")]
pub struct Error {
    pub line: usize,
    pub column: usize,
    #[source]
    pub kind: ErrorKind,
}

impl Error {
    pub fn new(line: usize, column: usize, kind: ErrorKind) -> Self {
        Self { line, column, kind }
    }

    pub fn io(err: impl std::fmt::Display) -> Self {
        Self {
            line: 1,
            column: 1,
            kind: ErrorKind::Io(err.to_string()),
        }
    }

    pub fn custom(msg: impl Into<String>) -> Self {
        Self {
            line: 1,
            column: 1,
            kind: ErrorKind::Custom(msg.into()),
        }
    }
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum ErrorKind {
    #[error("bare carriage return '\\r' not followed by '\\n'")]
    BareCarriageReturn,

    #[error("multiple headers")]
    MultipleHeaders,

    #[error("header appears after a node")]
    HeaderAfterNode,

    #[error("invalid header: {0}")]
    InvalidHeader(String),

    #[error("invalid identifier: {0}")]
    InvalidIdentifier(String),

    #[error("duplicate parameter key '{0}'")]
    DuplicateParamKey(String),

    #[error("invalid parameter: {0}")]
    InvalidParam(String),

    #[error("invalid quoted string: {0}")]
    InvalidString(String),

    #[error("unmatched '[' bracket: {0}")]
    UnmatchedOpenBracket(String),

    #[error("unmatched ']' bracket")]
    UnmatchedCloseBracket,

    #[error("invalid container block: {0}")]
    InvalidContainerSyntax(String),

    #[error("invalid value: {0}")]
    InvalidValueSyntax(String),

    #[error("invalid footer: {0}")]
    InvalidFooter(String),

    #[error("unexpected token: {0}")]
    UnexpectedToken(String),

    #[error("unexpected end of file")]
    UnexpectedEof,

    #[error("I/O error: {0}")]
    Io(String),

    #[error("serde deserialization error: {0}")]
    Deserialize(String),

    #[error("serde serialization error: {0}")]
    Serialize(String),

    #[error("{0}")]
    Custom(String),
}

#[cfg(feature = "serde")]
impl serde::de::Error for Error {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Error::new(1, 1, ErrorKind::Deserialize(msg.to_string()))
    }
}

#[cfg(feature = "serde")]
impl serde::ser::Error for Error {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Error::new(1, 1, ErrorKind::Serialize(msg.to_string()))
    }
}
