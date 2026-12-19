//! A small XML 1.0 parser with namespaces, in place of lxml.
//!
//! It keeps what the sorter needs: elements, attributes, namespace declarations and text.
//! Comments, processing instructions and the document type are read and dropped. Entities that
//! the internal subset declares with a literal value are expanded, as lxml does by default.

use crate::tree::Attribute;
use crate::tree::Element;
use std::fmt;

const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";
/// libxml2's limit without XML_PARSE_HUGE. It also bounds the parser's recursion.
const MAX_DEPTH: usize = 256;
const MAX_ENTITY_DEPTH: usize = 40;
const MAX_EXPANSION: usize = 10_000_000;

/// Why a document could not be read, and where.
#[derive(Debug)]
pub struct ParseError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, line {}, column {}", self.message, self.line, self.column)
    }
}

/// Parse a whole document and return its root element.
pub fn parse(bytes: &[u8]) -> Result<Element, ParseError> {
    let source = decode(bytes)?;
    let mut parser = Parser {
        source: &source,
        bytes: source.as_bytes(),
        position: 0,
        entities: Vec::new(),
        bindings: Vec::new(),
    };
    parser.document()
}

// ---- Decoding

/// The document as text, with every line ending made "\n".
fn decode(bytes: &[u8]) -> Result<String, ParseError> {
    let mut body = bytes;
    if body.starts_with(&[0xEF, 0xBB, 0xBF]) {
        body = &body[3..];
    } else if body.starts_with(&[0xFE, 0xFF])
        || body.starts_with(&[0xFF, 0xFE])
        || body.starts_with(&[0x00, 0x3C])
        || body.starts_with(&[0x3C, 0x00])
    {
        return Err(error_in("", 0, "UTF-16 documents are not supported"));
    }

    let encoding = declared_encoding(body);
    let text = match encoding.as_str() {
        "" | "utf-8" | "utf8" | "us-ascii" | "ascii" => match std::str::from_utf8(body) {
            Ok(text) => text.to_string(),
            Err(error) => {
                let valid = error.valid_up_to();
                let before = std::str::from_utf8(&body[..valid]).unwrap_or("");
                return Err(error_in(
                    before,
                    before.len(),
                    "Input is not proper UTF-8, indicate encoding !",
                ));
            }
        },
        "iso-8859-1" | "iso_8859-1" | "latin1" | "latin-1" | "l1" => {
            let mut text = String::with_capacity(body.len());
            for &byte in body {
                text.push(byte as char);
            }
            text
        }
        other => {
            let message = format!("Unsupported encoding: {other}");
            return Err(error_in("", 0, &message));
        }
    };

    let mut normal = String::with_capacity(text.len());
    let mut after_return = false;
    for c in text.chars() {
        if c == '\r' {
            normal.push('\n');
            after_return = true;
            continue;
        }
        if !(c == '\n' && after_return) {
            if !is_xml_char(c) {
                let message = format!("Char 0x{:X} out of allowed range", c as u32);
                return Err(error_in(&normal, normal.len(), &message));
            }
            normal.push(c);
        }
        after_return = false;
    }
    Ok(normal)
}

/// The encoding named by the XML declaration, in lowercase, or "" if there is none.
fn declared_encoding(body: &[u8]) -> String {
    if !body.starts_with(b"<?xml") {
        return String::new();
    }
    let mut end = 0;
    while end + 1 < body.len() && !(body[end] == b'?' && body[end + 1] == b'>') {
        end += 1;
    }
    let declaration = &body[..end];
    let key = b"encoding";
    let mut i = 0;
    while i + key.len() <= declaration.len() {
        if &declaration[i..i + key.len()] == key {
            let mut j = i + key.len();
            while j < declaration.len() && (declaration[j] == b' ' || declaration[j] == b'=') {
                j += 1;
            }
            if j < declaration.len() && (declaration[j] == b'"' || declaration[j] == b'\'') {
                let quote = declaration[j];
                let start = j + 1;
                let mut stop = start;
                while stop < declaration.len() && declaration[stop] != quote {
                    stop += 1;
                }
                let mut name = String::new();
                for &byte in &declaration[start..stop] {
                    name.push((byte as char).to_ascii_lowercase());
                }
                return name;
            }
        }
        i += 1;
    }
    String::new()
}

/// An error at byte `position` of `text`, counting lines and columns from 1.
fn error_in(text: &str, position: usize, message: &str) -> ParseError {
    let mut line = 1;
    let mut column = 1;
    for c in text[..position].chars() {
        if c == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    ParseError {
        message: message.to_string(),
        line,
        column,
    }
}

// ---- Characters

fn is_xml_char(c: char) -> bool {
    matches!(c,
        '\t' | '\n' | '\r'
        | '\u{20}'..='\u{D7FF}'
        | '\u{E000}'..='\u{FFFD}'
        | '\u{10000}'..='\u{10FFFF}')
}

fn is_name_start(c: char) -> bool {
    matches!(c,
        ':' | 'A'..='Z' | '_' | 'a'..='z'
        | '\u{C0}'..='\u{D6}'
        | '\u{D8}'..='\u{F6}'
        | '\u{F8}'..='\u{2FF}'
        | '\u{370}'..='\u{37D}'
        | '\u{37F}'..='\u{1FFF}'
        | '\u{200C}'..='\u{200D}'
        | '\u{2070}'..='\u{218F}'
        | '\u{2C00}'..='\u{2FEF}'
        | '\u{3001}'..='\u{D7FF}'
        | '\u{F900}'..='\u{FDCF}'
        | '\u{FDF0}'..='\u{FFFD}'
        | '\u{10000}'..='\u{EFFFF}')
}

fn is_name_char(c: char) -> bool {
    is_name_start(c)
        || matches!(c,
            '-' | '.' | '0'..='9' | '\u{B7}'
            | '\u{300}'..='\u{36F}'
            | '\u{203F}'..='\u{2040}')
}

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r')
}

// ---- References

enum Reference {
    Character(char),
    Entity(String),
}

/// Read the reference that starts with the "&" at `start`. Returns it and where it ends.
fn read_reference(text: &str, start: usize) -> Result<(Reference, usize), (String, usize)> {
    let bytes = text.as_bytes();
    let mut i = start + 1;
    if i < bytes.len() && bytes[i] == b'#' {
        i += 1;
        let hex = i < bytes.len() && bytes[i] == b'x';
        if hex {
            i += 1;
        }
        let digits_start = i;
        let mut code: u32 = 0;
        while i < bytes.len() && bytes[i] != b';' {
            let digit = match (bytes[i] as char).to_digit(if hex { 16 } else { 10 }) {
                Some(digit) => digit,
                None => {
                    return Err(("CharRef: invalid decimal value".to_string(), i));
                }
            };
            code = code.saturating_mul(if hex { 16 } else { 10 }).saturating_add(digit);
            i += 1;
        }
        if i >= bytes.len() || i == digits_start {
            return Err(("CharRef: invalid value".to_string(), i));
        }
        match char::from_u32(code) {
            Some(c) if is_xml_char(c) => Ok((Reference::Character(c), i + 1)),
            _ => Err((
                format!("xmlParseCharRef: invalid xmlChar value {code}"),
                start,
            )),
        }
    } else {
        let name_start = i;
        while let Some(c) = text[i..].chars().next() {
            let fits = if i == name_start { is_name_start(c) } else { is_name_char(c) };
            if !fits {
                break;
            }
            i += c.len_utf8();
        }
        if i == name_start {
            return Err(("xmlParseEntityRef: no name".to_string(), i));
        }
        if i >= bytes.len() || bytes[i] != b';' {
            return Err(("EntityRef: expecting ';'".to_string(), i));
        }
        Ok((Reference::Entity(text[name_start..i].to_string()), i + 1))
    }
}

fn predefined(name: &str) -> Option<char> {
    match name {
        "lt" => Some('<'),
        "gt" => Some('>'),
        "amp" => Some('&'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => None,
    }
}

/// An entity declared by the internal subset. An external one has no value.
struct Entity {
    name: String,
    value: Option<String>,
}

/// A namespace prefix in scope. The default namespace has the prefix "".
struct Binding {
    prefix: String,
    uri: String,
}

// ---- The parser

struct Parser<'a> {
    source: &'a str,
    bytes: &'a [u8],
    position: usize,
    entities: Vec<Entity>,
    bindings: Vec<Binding>,
}

impl<'a> Parser<'a> {
    fn fail<T>(&self, message: &str) -> Result<T, ParseError> {
        Err(error_in(self.source, self.position, message))
    }

    fn at_end(&self) -> bool {
        self.position >= self.bytes.len()
    }

    fn peek(&self) -> Option<u8> {
        if self.at_end() {
            None
        } else {
            Some(self.bytes[self.position])
        }
    }

    fn looking_at(&self, text: &str) -> bool {
        self.bytes[self.position..].starts_with(text.as_bytes())
    }

    fn expect(&mut self, byte: u8, message: &str) -> Result<(), ParseError> {
        if self.peek() == Some(byte) {
            self.position += 1;
            Ok(())
        } else {
            self.fail(message)
        }
    }

    /// Skip white space, and say whether there was any.
    fn skip_space(&mut self) -> bool {
        let start = self.position;
        while !self.at_end() && is_space(self.bytes[self.position]) {
            self.position += 1;
        }
        self.position > start
    }

    fn require_space(&mut self, message: &str) -> Result<(), ParseError> {
        if self.skip_space() {
            Ok(())
        } else {
            self.fail(message)
        }
    }

    fn current_char(&self) -> Option<char> {
        self.source[self.position..].chars().next()
    }

    fn name(&mut self, message: &str) -> Result<String, ParseError> {
        let start = self.position;
        match self.current_char() {
            Some(c) if is_name_start(c) => self.position += c.len_utf8(),
            _ => return self.fail(message),
        }
        while let Some(c) = self.current_char() {
            if !is_name_char(c) {
                break;
            }
            self.position += c.len_utf8();
        }
        Ok(self.source[start..self.position].to_string())
    }

    /// Skip to just after the next `end`, failing with `message` if there is none.
    fn skip_past(&mut self, end: &str, message: &str) -> Result<usize, ParseError> {
        while !self.at_end() {
            if self.looking_at(end) {
                let found = self.position;
                self.position += end.len();
                return Ok(found);
            }
            self.position += 1;
        }
        self.fail(message)
    }

    // -- The prolog and the end

    fn document(&mut self) -> Result<Element, ParseError> {
        if self.at_end() {
            return self.fail("Document is empty");
        }
        if self.looking_at("<?xml") && self.bytes.len() > 5 && is_space(self.bytes[5]) {
            self.xml_declaration()?;
        }
        self.misc()?;
        if self.looking_at("<!DOCTYPE") {
            self.doctype()?;
            self.misc()?;
        }
        if self.peek() != Some(b'<') || self.looking_at("<!") {
            return self.fail("Start tag expected, '<' not found");
        }
        let root = self.element(0)?;
        self.misc()?;
        if !self.at_end() {
            return self.fail("Extra content at the end of the document");
        }
        Ok(root)
    }

    fn xml_declaration(&mut self) -> Result<(), ParseError> {
        self.position += 5;
        let mut has_version = false;
        loop {
            let spaced = self.skip_space();
            if self.looking_at("?>") {
                self.position += 2;
                break;
            }
            if !spaced {
                return self.fail("Blank needed here");
            }
            let name = self.name("parsing XML declaration: '?>' expected")?;
            self.skip_space();
            self.expect(b'=', "parsing XML declaration: '=' expected")?;
            self.skip_space();
            self.quoted("String not started expecting ' or \"")?;
            match name.as_str() {
                "version" => has_version = true,
                "encoding" | "standalone" => {}
                _ => return self.fail("parsing XML declaration: '?>' expected"),
            }
        }
        if !has_version {
            return self.fail("Malformed declaration expecting version");
        }
        Ok(())
    }

    /// Comments, processing instructions and space outside the root.
    fn misc(&mut self) -> Result<(), ParseError> {
        loop {
            self.skip_space();
            if self.looking_at("<!--") {
                self.comment()?;
            } else if self.looking_at("<?") {
                self.processing_instruction()?;
            } else {
                return Ok(());
            }
        }
    }

    fn comment(&mut self) -> Result<(), ParseError> {
        self.position += 4;
        loop {
            if self.at_end() {
                return self.fail("Comment not terminated");
            }
            if self.looking_at("--") {
                if self.looking_at("-->") {
                    self.position += 3;
                    return Ok(());
                }
                return self.fail("Double hyphen within comment");
            }
            self.position += 1;
        }
    }

    fn processing_instruction(&mut self) -> Result<(), ParseError> {
        self.position += 2;
        let target = self.name("xmlParsePI : no target name")?;
        if target.eq_ignore_ascii_case("xml") {
            return self.fail("XML declaration allowed only at the start of the document");
        }
        if self.looking_at("?>") {
            self.position += 2;
            return Ok(());
        }
        self.require_space("ParsePI: PI target space expected")?;
        self.skip_past("?>", "ParsePI: PI target never end")?;
        Ok(())
    }

    /// Read a quoted string with no references in it, and return its text.
    fn quoted(&mut self, message: &str) -> Result<String, ParseError> {
        let quote = match self.peek() {
            Some(b'"') => "\"",
            Some(b'\'') => "'",
            _ => return self.fail(message),
        };
        self.position += 1;
        let start = self.position;
        let end = self.skip_past(quote, "Unfinished quoted string")?;
        Ok(self.source[start..end].to_string())
    }

    // -- The document type

    fn doctype(&mut self) -> Result<(), ParseError> {
        self.position += 9;
        self.require_space("Space required after '<!DOCTYPE'")?;
        self.name("xmlParseDocTypeDecl : no DOCTYPE name !")?;
        self.skip_space();
        self.external_id()?;
        self.skip_space();
        if self.peek() == Some(b'[') {
            self.position += 1;
            self.internal_subset()?;
            self.skip_space();
        }
        self.expect(b'>', "DOCTYPE improperly terminated")
    }

    /// Skip a SYSTEM or PUBLIC identifier, and say whether there was one.
    fn external_id(&mut self) -> Result<bool, ParseError> {
        if self.looking_at("SYSTEM") {
            self.position += 6;
            self.require_space("Space required after 'SYSTEM'")?;
            self.quoted("SystemLiteral \" or ' expected")?;
            Ok(true)
        } else if self.looking_at("PUBLIC") {
            self.position += 6;
            self.require_space("Space required after 'PUBLIC'")?;
            self.quoted("PubidLiteral \" or ' expected")?;
            self.require_space("Space required after the Public Identifier")?;
            self.quoted("SystemLiteral \" or ' expected")?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn internal_subset(&mut self) -> Result<(), ParseError> {
        loop {
            self.skip_space();
            if self.at_end() {
                return self.fail("xmlParseInternalSubset: error detected in Markup declaration");
            }
            if self.peek() == Some(b']') {
                self.position += 1;
                return Ok(());
            }
            if self.looking_at("<!--") {
                self.comment()?;
            } else if self.looking_at("<?") {
                self.processing_instruction()?;
            } else if self.looking_at("<!ENTITY") {
                self.entity_declaration()?;
            } else if self.looking_at("<!") {
                self.skip_declaration()?;
            } else if self.peek() == Some(b'%') {
                self.position += 1;
                self.name("PEReference: no name")?;
                self.expect(b';', "PEReference: expecting ';'")?;
            } else {
                return self.fail("xmlParseInternalSubset: error detected in Markup declaration");
            }
        }
    }

    /// Skip a markup declaration that is not an entity's, such as <!ELEMENT ..>.
    fn skip_declaration(&mut self) -> Result<(), ParseError> {
        while let Some(byte) = self.peek() {
            match byte {
                b'>' => {
                    self.position += 1;
                    return Ok(());
                }
                b'"' | b'\'' => {
                    self.quoted("")?;
                }
                _ => self.position += 1,
            }
        }
        self.fail("markup declaration not terminated")
    }

    fn entity_declaration(&mut self) -> Result<(), ParseError> {
        self.position += 8;
        self.require_space("Space required after '<!ENTITY'")?;
        if self.peek() == Some(b'%') {
            // A parameter entity, which only the document type could use.
            return self.skip_declaration();
        }
        let name = self.name("xmlParseEntityDecl: no name")?;
        self.require_space("Space required after the entity name")?;
        let value = if matches!(self.peek(), Some(b'"') | Some(b'\'')) {
            Some(self.quoted("EntityValue: \" or ' expected")?)
        } else if self.external_id()? {
            None
        } else {
            return self.fail("Entity value required");
        };
        self.skip_declaration()?;
        // The first declaration of a name is the one that counts.
        if !self.entities.iter().any(|entity| entity.name == name) {
            self.entities.push(Entity { name, value });
        }
        Ok(())
    }

    // -- Elements

    fn element(&mut self, depth: usize) -> Result<Element, ParseError> {
        if depth >= MAX_DEPTH {
            return self.fail("Excessive depth in document: 256 use XML_PARSE_HUGE option");
        }
        self.position += 1;
        let name = self.name("StartTag: invalid element name")?;

        let mut written: Vec<(String, String)> = Vec::new();
        let empty;
        loop {
            let spaced = self.skip_space();
            match self.peek() {
                Some(b'>') => {
                    self.position += 1;
                    empty = false;
                    break;
                }
                Some(b'/') => {
                    if !self.looking_at("/>") {
                        return self.fail(&format!("Couldn't find end of Start Tag {name}"));
                    }
                    self.position += 2;
                    empty = true;
                    break;
                }
                None => return self.fail(&format!("Couldn't find end of Start Tag {name}")),
                _ => {}
            }
            if !spaced {
                return self.fail("attributes construct error");
            }
            let attribute = self.name("attributes construct error")?;
            self.skip_space();
            let message = format!("Specification mandates value for attribute {attribute}");
            self.expect(b'=', &message)?;
            self.skip_space();
            let value = self.attribute_value()?;
            if written.iter().any(|(other, _)| *other == attribute) {
                return self.fail(&format!("Attribute {attribute} redefined"));
            }
            written.push((attribute, value));
        }

        let scope = self.bindings.len();
        let mut element = Element::new(&name);
        let mut plain: Vec<(String, String)> = Vec::new();
        for (attribute, value) in written {
            if attribute == "xmlns" {
                self.declare("", value, &mut element)?;
            } else if let Some(prefix) = attribute.strip_prefix("xmlns:") {
                let prefix = prefix.to_string();
                self.declare(&prefix, value, &mut element)?;
            } else {
                plain.push((attribute, value));
            }
        }

        element.key = self.expand(&name, true)?;
        for (attribute, value) in plain {
            let key = self.expand(&attribute, false)?;
            if element.get(&key).is_some() {
                return self.fail(&format!("Namespaced Attribute {attribute} redefined"));
            }
            element.attributes.push(Attribute {
                name: attribute,
                key,
                value,
            });
        }

        if !empty {
            self.content(&mut element, depth)?;
        }
        self.bindings.truncate(scope);
        Ok(element)
    }

    fn lookup(&self, prefix: &str) -> Option<&str> {
        if prefix == "xml" {
            return Some(XML_NAMESPACE);
        }
        for binding in self.bindings.iter().rev() {
            if binding.prefix == prefix {
                return Some(&binding.uri);
            }
        }
        None
    }

    /// Bring a namespace into scope. The element keeps the declaration unless its parent
    /// already had the same one in scope, which lxml would drop.
    fn declare(&mut self, prefix: &str, uri: String, element: &mut Element) -> Result<(), ParseError> {
        if !prefix.is_empty() {
            if prefix == "xmlns" || prefix.contains(':') {
                return self.fail(&format!("xmlns:{prefix}: reserved or invalid prefix"));
            }
            if uri.is_empty() {
                return self.fail(&format!("xmlns:{prefix}: Empty XML namespace is not allowed"));
            }
            if (prefix == "xml") != (uri == XML_NAMESPACE) {
                return self.fail(&format!("xmlns:{prefix}: the xml namespace is reserved"));
            }
            if prefix == "xml" {
                return Ok(());
            }
        }
        let redundant = match self.lookup(prefix) {
            Some(known) => known == uri,
            None => uri.is_empty(),
        };
        if !redundant {
            element.namespaces.push((prefix.to_string(), uri.clone()));
        }
        self.bindings.push(Binding {
            prefix: prefix.to_string(),
            uri,
        });
        Ok(())
    }

    /// The name with its namespace, as lxml writes it: "{uri}local", or the name as it is.
    fn expand(&self, name: &str, is_element: bool) -> Result<String, ParseError> {
        let colon = match name.find(':') {
            Some(colon) => colon,
            None => {
                if is_element {
                    if let Some(uri) = self.lookup("") {
                        if !uri.is_empty() {
                            return Ok(format!("{{{uri}}}{name}"));
                        }
                    }
                }
                return Ok(name.to_string());
            }
        };
        let prefix = &name[..colon];
        let local = &name[colon + 1..];
        if prefix.is_empty() || local.is_empty() || local.contains(':') {
            // libxml2 only warns about such a name, and keeps it whole.
            return Ok(name.to_string());
        }
        match self.lookup(prefix) {
            Some(uri) => Ok(format!("{{{uri}}}{local}")),
            None => self.fail(&format!("Namespace prefix {prefix} on {local} is not defined")),
        }
    }

    fn attribute_value(&mut self) -> Result<String, ParseError> {
        let quote = match self.peek() {
            Some(byte) if byte == b'"' || byte == b'\'' => byte,
            _ => return self.fail("AttValue: \" or ' expected"),
        };
        self.position += 1;
        let mut value = String::new();
        loop {
            let start = self.position;
            while !self.at_end()
                && !matches!(self.bytes[self.position], b'<' | b'&' | b'\t' | b'\n' | b'\r')
                && self.bytes[self.position] != quote
            {
                self.position += 1;
            }
            value.push_str(&self.source[start..self.position]);
            match self.peek() {
                None => return self.fail("AttValue: ' expected"),
                Some(b'<') => return self.fail("Unescaped '<' not allowed in attributes values"),
                Some(b'&') => self.reference(&mut value, true)?,
                Some(byte) if byte == quote => {
                    self.position += 1;
                    return Ok(value);
                }
                Some(_) => {
                    // Attribute-value normalization turns literal white space into spaces.
                    value.push(' ');
                    self.position += 1;
                }
            }
        }
    }

    /// Read the reference at the current "&" and add what it stands for to `out`.
    fn reference(&mut self, out: &mut String, in_attribute: bool) -> Result<(), ParseError> {
        match read_reference(self.source, self.position) {
            Ok((reference, end)) => {
                let start = self.position;
                match reference {
                    Reference::Character(c) => out.push(c),
                    Reference::Entity(name) => {
                        if let Err(message) = self.expand_entity(&name, out, in_attribute, 0) {
                            self.position = start;
                            return self.fail(&message);
                        }
                    }
                }
                self.position = end;
                Ok(())
            }
            Err((message, at)) => {
                self.position = at;
                self.fail(&message)
            }
        }
    }

    fn expand_entity(
        &self,
        name: &str,
        out: &mut String,
        in_attribute: bool,
        depth: usize,
    ) -> Result<(), String> {
        if let Some(c) = predefined(name) {
            out.push(c);
            return Ok(());
        }
        if depth > MAX_ENTITY_DEPTH {
            return Err("Detected an entity reference loop".to_string());
        }
        let value = match self.entities.iter().find(|entity| entity.name == name) {
            None => return Err(format!("Entity '{name}' not defined")),
            Some(Entity { value: None, .. }) => {
                return Err(format!("External entity '{name}' is not supported"));
            }
            Some(Entity {
                value: Some(value), ..
            }) => value,
        };
        let bytes = value.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if out.len() > MAX_EXPANSION {
                return Err("Maximum entity amplification factor exceeded".to_string());
            }
            match bytes[i] {
                b'&' => {
                    let (reference, end) = read_reference(value, i).map_err(|(message, _)| message)?;
                    match reference {
                        Reference::Character(c) => out.push(c),
                        Reference::Entity(inner) => {
                            self.expand_entity(&inner, out, in_attribute, depth + 1)?;
                        }
                    }
                    i = end;
                }
                b'<' => {
                    return Err(format!("Markup in entity '{name}' is not supported"));
                }
                b'\t' | b'\n' | b'\r' if in_attribute => {
                    out.push(' ');
                    i += 1;
                }
                _ => {
                    let start = i;
                    while i < bytes.len() && !matches!(bytes[i], b'&' | b'<' | b'\t' | b'\n' | b'\r') {
                        i += 1;
                    }
                    if i == start {
                        // White space outside an attribute.
                        i += 1;
                    }
                    out.push_str(&value[start..i]);
                }
            }
        }
        Ok(())
    }

    /// Read an element's content up to and including its end tag.
    fn content(&mut self, element: &mut Element, depth: usize) -> Result<(), ParseError> {
        loop {
            if self.at_end() {
                return self.fail(&format!("Premature end of data in tag {}", element.name));
            }
            match self.bytes[self.position] {
                b'<' => {
                    if self.looking_at("</") {
                        self.position += 2;
                        let name = self.name("xmlParseEndTag: '</' not found")?;
                        self.skip_space();
                        self.expect(b'>', "expected '>'")?;
                        if name != element.name {
                            let message = format!(
                                "Opening and ending tag mismatch: {} and {name}",
                                element.name
                            );
                            return self.fail(&message);
                        }
                        return Ok(());
                    } else if self.looking_at("<!--") {
                        self.comment()?;
                    } else if self.looking_at("<![CDATA[") {
                        self.position += 9;
                        let start = self.position;
                        let end = self.skip_past("]]>", "CData section not finished")?;
                        element.text.push_str(&self.source[start..end]);
                    } else if self.looking_at("<?") {
                        self.processing_instruction()?;
                    } else if self.looking_at("<!") {
                        return self.fail("StartTag: invalid element name");
                    } else {
                        let child = self.element(depth + 1)?;
                        element.children.push(child);
                    }
                }
                b'&' => self.reference(&mut element.text, false)?,
                _ => {
                    let start = self.position;
                    while !self.at_end() && !matches!(self.bytes[self.position], b'<' | b'&') {
                        if self.looking_at("]]>") {
                            return self.fail("Sequence ']]>' not allowed in content");
                        }
                        self.position += 1;
                    }
                    element.text.push_str(&self.source[start..self.position]);
                }
            }
        }
    }
}
