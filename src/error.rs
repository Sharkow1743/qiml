use std::fmt;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub line: usize,
    pub column: usize,
    pub kind: ErrorKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorKind {
    BareCarriageReturn,
    MultipleHeaders,
    HeaderAfterNode,
    InvalidHeader(String),
    InvalidIdentifier(String),
    DuplicateParamKey(String),
    InvalidParam(String),
    InvalidString(String),
    UnmatchedOpenBracket(String),
    UnmatchedCloseBracket,
    InvalidContainerSyntax(String),
    InvalidValueSyntax(String),
    InvalidFooter(String),
    UnexpectedToken(String),
    UnexpectedEof,
    Io(String),
    Custom(String),
}

impl Error {
    pub fn new(line: usize, column: usize, kind: ErrorKind) -> Self {
        Self { line, column, kind }
    }

    pub fn io(msg: impl Into<String>) -> Self {
        Self {
            line: 1,
            column: 1,
            kind: ErrorKind::Io(msg.into()),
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

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "qiml error at line {}, column {}: {}",
            self.line, self.column, self.kind
        )
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorKind::BareCarriageReturn => {
                write!(f, "bare carriage return '\\r' not followed by '\\n'")
            }
            ErrorKind::MultipleHeaders => write!(f, "multiple '!<type>' headers"),
            ErrorKind::HeaderAfterNode => write!(f, "'!<type>' header appearing after a node"),
            ErrorKind::InvalidHeader(msg) => write!(f, "invalid header: {msg}"),
            ErrorKind::InvalidIdentifier(msg) => write!(f, "invalid identifier: {msg}"),
            ErrorKind::DuplicateParamKey(key) => write!(f, "duplicate parameter key '{key}'"),
            ErrorKind::InvalidParam(msg) => write!(f, "invalid parameter syntax: {msg}"),
            ErrorKind::InvalidString(msg) => write!(f, "invalid quoted string: {msg}"),
            ErrorKind::UnmatchedOpenBracket(msg) => write!(f, "unmatched '[' bracket: {msg}"),
            ErrorKind::UnmatchedCloseBracket => write!(f, "unmatched ']' bracket"),
            ErrorKind::InvalidContainerSyntax(msg) => {
                write!(f, "invalid container block syntax: {msg}")
            }
            ErrorKind::InvalidValueSyntax(msg) => write!(f, "invalid value syntax: {msg}"),
            ErrorKind::InvalidFooter(msg) => write!(f, "invalid footer '@': {msg}"),
            ErrorKind::UnexpectedToken(msg) => write!(f, "unexpected token: {msg}"),
            ErrorKind::UnexpectedEof => write!(f, "unexpected end of file"),
            ErrorKind::Io(msg) => write!(f, "I/O error: {msg}"),
            ErrorKind::Custom(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for Error {}
