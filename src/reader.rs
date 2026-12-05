use crate::error::{Error, ErrorKind, Result};
use crate::events::{Event, NodeEnd, NodeLeaf, NodeStart, NodeValue};
use crate::model::{Document, Node, NodeBody, Param, ParamValue};
use std::borrow::Cow;
use std::collections::HashSet;
use std::io::Read;

/// Strips ASCII spaces and tabs
/// Non-ASCII whitespace is preserved
pub fn trim_ws(s: &str) -> &str {
    s.trim_matches(|c| c == ' ' || c == '\t')
}

pub fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

pub fn is_ident_continue(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

pub struct Reader<S = String> {
    source: S,
    pos: usize,
    line: usize,
    column: usize,
    header_seen: bool,
    node_seen: bool,
    container_stack: Vec<String>,
    eof_reached: bool,
}

fn check_bare_carriage_returns(input: &str) -> Result<()> {
    let bytes = input.as_bytes();
    let mut line = 1;
    let mut col = 1;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' {
            if i + 1 >= bytes.len() || bytes[i + 1] != b'\n' {
                return Err(Error::new(line, col, ErrorKind::BareCarriageReturn));
            }
            i += 2;
            line += 1;
            col = 1;
            continue;
        } else if bytes[i] == b'\n' {
            line += 1;
            col = 1;
            i += 1;
            continue;
        }
        if (bytes[i] & 0xC0) != 0x80 {
            col += 1;
        }
        i += 1;
    }
    Ok(())
}

impl<'a> Reader<&'a str> {
    /// Creates a streaming reader from a string slice
    pub fn from_str(s: &'a str) -> Result<Self> {
        let input = s.strip_prefix('\u{FEFF}').unwrap_or(s);
        check_bare_carriage_returns(input)?;

        Ok(Self {
            source: input,
            pos: 0,
            line: 1,
            column: 1,
            header_seen: false,
            node_seen: false,
            container_stack: Vec::new(),
            eof_reached: false,
        })
    }

    /// Pull the next [`Event`] from the stream
    pub fn read_event(&mut self) -> Result<Event<'a>> {
        if self.eof_reached {
            return Ok(Event::Eof);
        }

        let ev = next_event(
            &mut self.pos,
            &mut self.line,
            &mut self.column,
            &mut self.header_seen,
            &mut self.node_seen,
            &mut self.container_stack,
            self.source,
        )?;

        if matches!(ev, Event::Eof) {
            self.eof_reached = true;
        }
        Ok(ev)
    }

    /// Read all remaining events into a [`Document`]
    pub fn read_document(&mut self) -> Result<Document> {
        build_document_from_reader(self)
    }
}

impl Reader<String> {
    /// Creates an owned streaming reader from any [`std::io::Read`] source
    pub fn from_reader<R: Read>(mut reader: R) -> Result<Self> {
        let mut s = String::new();
        reader
            .read_to_string(&mut s)
            .map_err(|e| Error::io(e.to_string()))?;

        let stripped = if s.starts_with('\u{FEFF}') {
            s[3..].to_string()
        } else {
            s
        };
        check_bare_carriage_returns(&stripped)?;

        Ok(Self {
            source: stripped,
            pos: 0,
            line: 1,
            column: 1,
            header_seen: false,
            node_seen: false,
            container_stack: Vec::new(),
            eof_reached: false,
        })
    }

    /// Pull the next owned [`Event`] from the stream
    pub fn read_event(&mut self) -> Result<Event<'static>> {
        if self.eof_reached {
            return Ok(Event::Eof);
        }

        let ev = next_event(
            &mut self.pos,
            &mut self.line,
            &mut self.column,
            &mut self.header_seen,
            &mut self.node_seen,
            &mut self.container_stack,
            &self.source,
        )?
        .into_owned();

        if matches!(ev, Event::Eof) {
            self.eof_reached = true;
        }
        Ok(ev)
    }

    /// Read all remaining events into a [`Document`]
    pub fn read_document(&mut self) -> Result<Document> {
        build_document_from_reader(self)
    }
}

fn build_document_from_reader<S>(reader: &mut Reader<S>) -> Result<Document>
where
    Reader<S>: EventReader,
{
    let mut doc = Document::default();
    let mut stack: Vec<(NodeStart<'static>, Vec<Node>)> = Vec::new();

    loop {
        match reader.next_event()? {
            Event::Header(h) => {
                doc.header = Some(h.into_owned());
            }
            Event::Start(start) => {
                stack.push((start.into_owned(), Vec::new()));
            }
            Event::End(end) => {
                let (start, children) = stack
                    .pop()
                    .ok_or_else(|| Error::new(1, 1, ErrorKind::UnmatchedCloseBracket))?;
                if start.name != end.name {
                    return Err(Error::new(
                        1,
                        1,
                        ErrorKind::InvalidContainerSyntax(format!(
                            "mismatched container close: expected '{}', got '{}'",
                            start.name, end.name
                        )),
                    ));
                }
                let node = Node {
                    name: start.name.into_owned(),
                    params: start.params,
                    body: NodeBody::Container(children),
                };
                if let Some((_, parent_children)) = stack.last_mut() {
                    parent_children.push(node);
                } else {
                    doc.nodes.push(node);
                }
            }
            Event::Empty(leaf) => {
                let node = leaf.to_node();
                if let Some((_, parent_children)) = stack.last_mut() {
                    parent_children.push(node);
                } else {
                    doc.nodes.push(node);
                }
            }
            Event::Value(val) => {
                let node = val.to_node();
                if let Some((_, parent_children)) = stack.last_mut() {
                    parent_children.push(node);
                } else {
                    doc.nodes.push(node);
                }
            }
            Event::Eof => break,
        }
    }

    Ok(doc)
}

trait EventReader {
    fn next_event(&mut self) -> Result<Event<'static>>;
}

impl<'a> EventReader for Reader<&'a str> {
    fn next_event(&mut self) -> Result<Event<'static>> {
        self.read_event().map(|e| e.into_owned())
    }
}

impl EventReader for Reader<String> {
    fn next_event(&mut self) -> Result<Event<'static>> {
        self.read_event()
    }
}

fn next_event<'s>(
    pos: &mut usize,
    line: &mut usize,
    column: &mut usize,
    header_seen: &mut bool,
    node_seen: &mut bool,
    container_stack: &mut Vec<String>,
    input: &'s str,
) -> Result<Event<'s>> {
    let mut c = Cursor {
        input,
        pos: *pos,
        line: *line,
        column: *column,
    };

    c.skip_blank_lines();

    if c.is_eof() {
        if let Some(unclosed) = container_stack.last() {
            return Err(c.error(ErrorKind::UnmatchedOpenBracket(format!(
                "unclosed container '{unclosed}'"
            ))));
        }
        *pos = c.pos;
        *line = c.line;
        *column = c.column;
        return Ok(Event::Eof);
    }

    c.skip_ws();

    match c.peek_char() {
        Some('!') => {
            if *header_seen {
                return Err(c.error(ErrorKind::MultipleHeaders));
            }
            if *node_seen {
                return Err(c.error(ErrorKind::HeaderAfterNode));
            }
            c.advance(); // consume '!'
            let ident = c.parse_ident()?;
            c.skip_ws();
            if !c.is_at_eol() {
                return Err(c.error(ErrorKind::InvalidHeader(
                    "unexpected tokens on header line".to_string(),
                )));
            }
            c.consume_eol()?;
            *header_seen = true;

            *pos = c.pos;
            *line = c.line;
            *column = c.column;
            Ok(Event::Header(Cow::Borrowed(ident)))
        }

        Some(']') => {
            let container_name = container_stack
                .pop()
                .ok_or_else(|| c.error(ErrorKind::UnmatchedCloseBracket))?;
            c.advance(); // consume ']'
            c.skip_ws();
            if !c.is_at_eol() {
                return Err(c.error(ErrorKind::InvalidContainerSyntax(
                    "putting child nodes or extra tokens on same line as ']' is forbidden"
                        .to_string(),
                )));
            }
            c.consume_eol()?;

            *pos = c.pos;
            *line = c.line;
            *column = c.column;
            Ok(Event::End(NodeEnd {
                name: Cow::Owned(container_name),
            }))
        }

        Some('@') => Err(c.error(ErrorKind::InvalidFooter(
            "unexpected '@'; footers are only allowed immediately following a value node"
                .to_string(),
        ))),

        None => {
            *pos = c.pos;
            *line = c.line;
            *column = c.column;
            Ok(Event::Eof)
        }

        _ => {
            *node_seen = true;
            let name = c.parse_ident()?;

            let mut params = Vec::new();
            let mut seen_keys = HashSet::new();

            loop {
                let saved_pos = c.pos;
                let saved_line = c.line;
                let saved_col = c.column;

                let ws_count = c.consume_ws();
                if ws_count == 0 {
                    break;
                }

                match c.peek_char() {
                    Some(next_ch) if is_ident_start(next_ch) => {
                        let key = c.parse_ident()?;
                        if !seen_keys.insert(key.to_string()) {
                            return Err(c.error(ErrorKind::DuplicateParamKey(key.to_string())));
                        }

                        if c.peek_byte() == Some(b'=') {
                            c.advance(); // consume '='
                            match c.peek_char() {
                                Some(' ') | Some('\t') => {
                                    return Err(c.error(ErrorKind::InvalidParam(
                                        "whitespace around '=' is forbidden".to_string(),
                                    )));
                                }
                                Some('"') => {
                                    let val = c.parse_string()?;
                                    params.push(Param {
                                        key: key.to_string(),
                                        value: ParamValue::String(val),
                                    });
                                }
                                Some(ch) if is_ident_start(ch) => {
                                    let val = c.parse_ident()?;
                                    params.push(Param {
                                        key: key.to_string(),
                                        value: ParamValue::Enum(val.to_string()),
                                    });
                                }
                                _ => {
                                    return Err(c.error(ErrorKind::InvalidParam(
                                        "parameter value must be a quoted string or identifier"
                                            .to_string(),
                                    )));
                                }
                            }
                        } else {
                            return Err(c.error(ErrorKind::InvalidParam(format!(
                                "missing '=' after parameter '{key}' (flags are not supported)"
                            ))));
                        }
                    }
                    _ => {
                        // Rewind WS so trailing node_end handling can inspect it
                        c.pos = saved_pos;
                        c.line = saved_line;
                        c.column = saved_col;
                        break;
                    }
                }
            }

            c.skip_ws();

            match c.peek_char() {
                None | Some('\n') | Some('\r') => {
                    c.consume_eol()?;
                    *pos = c.pos;
                    *line = c.line;
                    *column = c.column;
                    Ok(Event::Empty(NodeLeaf {
                        name: Cow::Borrowed(name),
                        params,
                        is_container: false,
                    }))
                }

                Some('[') => {
                    c.advance(); // consume '['
                    c.skip_ws();
                    if c.peek_byte() == Some(b']') {
                        c.advance(); // consume ']'
                        c.skip_ws();
                        if !c.is_at_eol() {
                            return Err(c.error(ErrorKind::InvalidContainerSyntax(
                                "extra tokens after '[]'".to_string(),
                            )));
                        }
                        c.consume_eol()?;
                        *pos = c.pos;
                        *line = c.line;
                        *column = c.column;
                        Ok(Event::Empty(NodeLeaf {
                            name: Cow::Borrowed(name),
                            params,
                            is_container: true,
                        }))
                    } else {
                        if !c.is_at_eol() || c.is_eof() {
                            return Err(c.error(ErrorKind::InvalidContainerSyntax(
                                "putting child nodes on same line as '[' is forbidden".to_string(),
                            )));
                        }
                        c.consume_eol()?;
                        container_stack.push(name.to_string());
                        *pos = c.pos;
                        *line = c.line;
                        *column = c.column;
                        Ok(Event::Start(NodeStart {
                            name: Cow::Borrowed(name),
                            params,
                        }))
                    }
                }

                Some('|') => {
                    c.advance(); // consume '|'
                    let raw_text = c.read_rest_of_line();
                    let text = trim_ws(raw_text);
                    c.consume_eol()?;
                    let footer = c.try_parse_footer()?;
                    *pos = c.pos;
                    *line = c.line;
                    *column = c.column;
                    Ok(Event::Value(NodeValue {
                        name: Cow::Borrowed(name),
                        params,
                        text: Cow::Borrowed(text),
                        footer: footer.map(Cow::Borrowed),
                    }))
                }

                Some(':') => {
                    c.advance(); // consume ':'
                    c.skip_ws();
                    if c.is_eof() {
                        return Err(c.error(ErrorKind::InvalidValueSyntax(
                            "reaching EOF immediately after ':' without following line".to_string(),
                        )));
                    }
                    if !c.is_at_eol() {
                        return Err(c.error(ErrorKind::InvalidValueSyntax(
                            "extra tokens on ':' line".to_string(),
                        )));
                    }
                    c.consume_eol()?;
                    if c.is_eof() {
                        return Err(c.error(ErrorKind::InvalidValueSyntax(
                            "reaching EOF immediately after ':' without following line".to_string(),
                        )));
                    }
                    // Immediately following line
                    let raw_text = c.read_rest_of_line();
                    let text = trim_ws(raw_text);
                    c.consume_eol()?;
                    let footer = c.try_parse_footer()?;
                    *pos = c.pos;
                    *line = c.line;
                    *column = c.column;
                    Ok(Event::Value(NodeValue {
                        name: Cow::Borrowed(name),
                        params,
                        text: Cow::Borrowed(text),
                        footer: footer.map(Cow::Borrowed),
                    }))
                }

                Some(other) => Err(c.error(ErrorKind::UnexpectedToken(format!(
                    "unexpected character '{other}' after node"
                )))),
            }
        }
    }
}

struct Cursor<'a> {
    input: &'a str,
    pos: usize,
    line: usize,
    column: usize,
}

impl<'a> Cursor<'a> {
    fn is_eof(&self) -> bool {
        self.pos >= self.input.len()
    }

    fn peek_char(&self) -> Option<char> {
        self.input[self.pos..].chars().next()
    }

    fn peek_byte(&self) -> Option<u8> {
        self.input.as_bytes().get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.peek_char()?;
        self.pos += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else if ch == '\r' {
            if self.peek_byte() == Some(b'\n') {
                self.pos += 1;
            }
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(ch)
    }

    fn error(&self, kind: ErrorKind) -> Error {
        Error::new(self.line, self.column, kind)
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.peek_byte() {
            if b == b' ' || b == b'\t' {
                self.pos += 1;
                self.column += 1;
            } else {
                break;
            }
        }
    }

    fn consume_ws(&mut self) -> usize {
        let mut count = 0;
        while let Some(b) = self.peek_byte() {
            if b == b' ' || b == b'\t' {
                self.pos += 1;
                self.column += 1;
                count += 1;
            } else {
                break;
            }
        }
        count
    }

    fn is_at_eol(&self) -> bool {
        match self.peek_byte() {
            None | Some(b'\n') | Some(b'\r') => true,
            _ => false,
        }
    }

    fn consume_eol(&mut self) -> Result<bool> {
        match self.peek_byte() {
            None => Ok(false),
            Some(b'\r') => {
                self.pos += 1;
                if self.peek_byte() == Some(b'\n') {
                    self.pos += 1;
                }
                self.line += 1;
                self.column = 1;
                Ok(true)
            }
            Some(b'\n') => {
                self.pos += 1;
                self.line += 1;
                self.column = 1;
                Ok(true)
            }
            Some(_) => Err(self.error(ErrorKind::UnexpectedToken(format!(
                "expected line end, found {:?}",
                self.peek_char().unwrap()
            )))),
        }
    }

    fn skip_blank_lines(&mut self) {
        loop {
            let saved_pos = self.pos;
            let saved_col = self.column;
            self.skip_ws();
            match self.peek_byte() {
                Some(b'\r') | Some(b'\n') => {
                    let _ = self.consume_eol();
                }
                None => {
                    break;
                }
                Some(_) => {
                    self.pos = saved_pos;
                    self.column = saved_col;
                    break;
                }
            }
        }
    }

    fn parse_ident(&mut self) -> Result<&'a str> {
        let start = self.pos;
        match self.peek_char() {
            Some(c) if is_ident_start(c) => {
                self.advance();
            }
            Some(other) => {
                return Err(self.error(ErrorKind::InvalidIdentifier(format!(
                    "expected identifier start [A-Za-z_], found '{other}'"
                ))));
            }
            None => return Err(self.error(ErrorKind::UnexpectedEof)),
        }

        while let Some(c) = self.peek_char() {
            if is_ident_continue(c) {
                self.advance();
            } else {
                break;
            }
        }

        Ok(&self.input[start..self.pos])
    }

    fn parse_string(&mut self) -> Result<String> {
        let quote_line = self.line;
        let quote_col = self.column;
        self.advance(); // consume opening '"'
        let mut s = String::new();

        loop {
            match self.peek_byte() {
                None => {
                    return Err(Error::new(
                        quote_line,
                        quote_col,
                        ErrorKind::InvalidString("unclosed string quote".to_string()),
                    ));
                }
                Some(b'\r') | Some(b'\n') => {
                    return Err(self.error(ErrorKind::InvalidString(
                        "raw newlines inside quotes are forbidden".to_string(),
                    )));
                }
                Some(b'"') => {
                    self.advance(); // consume closing '"'
                    break;
                }
                Some(b'\\') => {
                    self.advance(); // consume '\\'
                    match self.peek_byte() {
                        Some(b'"') => {
                            self.advance();
                            s.push('"');
                        }
                        Some(b'\\') => {
                            self.advance();
                            s.push('\\');
                        }
                        Some(b'n') => {
                            self.advance();
                            s.push('\n');
                        }
                        Some(b'r') => {
                            self.advance();
                            s.push('\r');
                        }
                        Some(b't') => {
                            self.advance();
                            s.push('\t');
                        }
                        Some(other) => {
                            return Err(self.error(ErrorKind::InvalidString(format!(
                                "invalid escape sequence '\\{}'",
                                other as char
                            ))));
                        }
                        None => {
                            return Err(self.error(ErrorKind::InvalidString(
                                "unclosed string escape at EOF".to_string(),
                            )));
                        }
                    }
                }
                Some(_) => {
                    let ch = self.advance().unwrap();
                    s.push(ch);
                }
            }
        }
        Ok(s)
    }

    fn read_rest_of_line(&mut self) -> &'a str {
        let start = self.pos;
        while let Some(b) = self.peek_byte() {
            if b == b'\r' || b == b'\n' {
                break;
            }
            self.advance();
        }
        &self.input[start..self.pos]
    }

    fn try_parse_footer(&mut self) -> Result<Option<&'a str>> {
        let saved_pos = self.pos;
        let saved_line = self.line;
        let saved_col = self.column;

        self.skip_ws();
        if self.peek_byte() == Some(b'@') {
            self.advance(); // consume '@'
            let ws_count = self.consume_ws();
            if ws_count == 0 {
                return Err(self.error(ErrorKind::InvalidFooter(
                    "expected whitespace after '@'".to_string(),
                )));
            }
            let raw_content = self.read_rest_of_line();
            let content = trim_ws(raw_content);
            if content.is_empty() {
                return Err(self.error(ErrorKind::InvalidFooter(
                    "footer content cannot be empty".to_string(),
                )));
            }
            self.consume_eol()?;

            let peek_pos = self.pos;
            let peek_line = self.line;
            let peek_col = self.column;
            self.skip_ws();
            if self.peek_byte() == Some(b'@') {
                return Err(self.error(ErrorKind::InvalidFooter(
                    "second consecutive '@' line is a syntax error".to_string(),
                )));
            }
            self.pos = peek_pos;
            self.line = peek_line;
            self.column = peek_col;

            Ok(Some(content))
        } else {
            self.pos = saved_pos;
            self.line = saved_line;
            self.column = saved_col;
            Ok(None)
        }
    }
}
