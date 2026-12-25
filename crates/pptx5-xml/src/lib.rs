#![forbid(unsafe_code)]
//! Order-preserving XML DOM with 256-byte bit-classified lookup table (LUT) scanner,
//! fail-closed `<!DOCTYPE` / `<!ENTITY` blocking, XML 1.0 control-character rejection,
//! bounded element depth and node budgets, and iterative heap-stack serialization.
//!
//! ## Example
//!
//! ```
//! use pptx5_xml::{parse_xml, serialize_xml, XmlError};
//!
//! let doc = parse_xml("<p:sld id=\"1\"><a:t>Hello</a:t></p:sld>")?;
//! assert_eq!(doc.root.local_name(), "sld");
//! assert_eq!(doc.root.text_content(), "Hello");
//! let roundtrip = parse_xml(serialize_xml(&doc))?;
//! assert_eq!(doc.root, roundtrip.root);
//!
//! // DTD / XXE constructs are rejected fail-closed.
//! assert!(parse_xml("<!DOCTYPE x><root/>").is_err());
//! # Ok::<(), XmlError>(())
//! ```

/// OOXML schema child-element canonicalizer for ECMA-376 serialization order.
pub mod schema_order;
/// SWAR 64-bit accelerated XML byte scanners, entity decoders, and tag Bloom filters.
pub mod swar_scan;
pub use schema_order::canonicalize_ooxml_element;
pub use swar_scan::{
    byte_offset_to_line_col, decode_xml_entities_fast, parse_hex_rgb24_fast, parse_i64_fast,
    prescan_xml_swar, swar_find_any3, swar_find_byte, swar_find_either2, swar_scan_name_end,
    swar_skip_ws, TagBloom64, XmlSwarStats,
};

use std::fmt;

/// Maximum permitted XML element nesting depth before Fail-Closed rejection.
pub const MAX_XML_DEPTH: usize = 256;
/// Maximum permitted total XML DOM nodes before Fail-Closed rejection.
pub const MAX_XML_NODES: usize = 500_000;

const LUT_WS: u8 = 1 << 0;
const LUT_NAME_STOP: u8 = 1 << 1;

const fn build_char_lut() -> [u8; 256] {
    let mut lut = [0u8; 256];
    let mut i = 0usize;
    while i < 256 {
        let b = i as u8;
        let is_ws = b == b' ' || b == b'\t' || b == b'\n' || b == b'\r';
        let is_stop = is_ws || b == b'=' || b == b'>' || b == b'/' || b == b'<';
        let mut mask = 0u8;
        if is_ws {
            mask |= LUT_WS;
        }
        if is_stop {
            mask |= LUT_NAME_STOP;
        }
        lut[i] = mask;
        i += 1;
    }
    lut
}

static CHAR_LUT: [u8; 256] = build_char_lut();

#[inline(always)]
fn is_xml_ws(b: u8) -> bool {
    (CHAR_LUT[b as usize] & LUT_WS) != 0
}

#[inline(always)]
fn is_name_stop(b: u8) -> bool {
    (CHAR_LUT[b as usize] & LUT_NAME_STOP) != 0
}

/// Returns `true` if Unicode scalar `cp` is legal in XML 1.0 documents.
#[inline(always)]
pub const fn is_valid_xml10_char(cp: u32) -> bool {
    matches!(
        cp,
        0x09 | 0x0A | 0x0D | 0x20..=0xD7FF | 0xE000..=0xFFFD | 0x10000..=0x10FFFF
    )
}

fn validate_xml10_str(s: &str) -> Result<(), XmlError> {
    for ch in s.chars() {
        let cp = ch as u32;
        if !is_valid_xml10_char(cp) {
            return Err(XmlError::ForbiddenControlChar(cp));
        }
    }
    Ok(())
}

/// Errors returned by the pure-Rust XML parser and DOM serializer.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XmlError {
    UnexpectedEof(&'static str),
    Syntax(String),
    MismatchedClosingTag { expected: String, found: String },
    ForbiddenConstruct(&'static str),
    ForbiddenControlChar(u32),
    LimitExceeded(&'static str),
}

impl fmt::Display for XmlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof(ctx) => write!(f, "unexpected end of xml in {}", ctx),
            Self::Syntax(msg) => write!(f, "xml syntax error: {}", msg),
            Self::MismatchedClosingTag { expected, found } => {
                write!(
                    f,
                    "mismatched closing tag: expected {}, found {}",
                    expected, found
                )
            }
            Self::ForbiddenConstruct(msg) => write!(f, "forbidden xml construct: {}", msg),
            Self::ForbiddenControlChar(cp) => {
                write!(f, "forbidden XML 1.0 character U+{:04X}", cp)
            }
            Self::LimitExceeded(msg) => write!(f, "xml security limit exceeded: {}", msg),
        }
    }
}

impl std::error::Error for XmlError {}

/// A child node inside an [`XmlElement`]: either a nested element or character data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XmlNode {
    Element(XmlElement),
    Text(String),
}

/// Order-preserving XML element DOM node storing qualified tag name, attributes, and children.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlElement {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<XmlNode>,
}

/// Parsed XML document consisting of an optional XML declaration and root [`XmlElement`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlDocument {
    pub declaration: Option<String>,
    pub root: XmlElement,
}

/// Strips any namespace prefix from a qualified XML name (`"p:sp"` -> `"sp"`).
#[inline]
pub fn local_tag_name(qname: &str) -> &str {
    match qname.as_bytes().iter().rposition(|&b| b == b':') {
        Some(idx) => &qname[idx + 1..],
        None => qname,
    }
}

impl XmlElement {
    /// Creates an empty [`XmlElement`] with qualified tag `name`.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            attrs: Vec::new(),
            children: Vec::new(),
        }
    }

    /// Returns the local tag name without namespace prefix.
    #[inline]
    pub fn local_name(&self) -> &str {
        local_tag_name(&self.name)
    }

    /// Returns `true` if `self` matches `target` (qualified if `target` contains `:`, otherwise local).
    #[inline]
    pub fn matches_tag(&self, target: &str) -> bool {
        if target.as_bytes().contains(&b':') {
            self.name == target
        } else {
            self.local_name() == target
        }
    }

    /// Looks up an attribute value by exact qualified name or local name.
    pub fn attr(&self, key: &str) -> Option<&str> {
        let has_colon = key.as_bytes().contains(&b':');
        for (k, v) in &self.attrs {
            if k == key || (!has_colon && local_tag_name(k) == key) {
                return Some(v.as_str());
            }
        }
        None
    }

    /// Parses attribute `key` as a signed 64-bit integer.
    pub fn attr_i64(&self, key: &str) -> Option<i64> {
        self.attr(key).and_then(|v| v.parse::<i64>().ok())
    }

    /// Parses attribute `key` as a signed 32-bit integer.
    pub fn attr_i32(&self, key: &str) -> Option<i32> {
        self.attr(key).and_then(|v| v.parse::<i32>().ok())
    }

    /// Parses attribute `key` as an unsigned 32-bit integer.
    pub fn attr_u32(&self, key: &str) -> Option<u32> {
        self.attr(key).and_then(|v| v.parse::<u32>().ok())
    }

    /// Parses an OOXML boolean attribute (`"1"`, `"true"`, `"t"` -> `true`).
    pub fn attr_bool(&self, key: &str) -> Option<bool> {
        self.attr(key).map(|v| v == "1" || v == "true" || v == "t")
    }

    /// Sets or updates attribute `key` to `val` while preserving attribute order.
    pub fn set_attr(&mut self, key: &str, val: impl Into<String>) {
        let val_s = val.into();
        for (k, v) in &mut self.attrs {
            if k == key {
                *v = val_s;
                return;
            }
        }
        self.attrs.push((key.to_string(), val_s));
    }

    /// Iterates over all direct child [`XmlElement`] nodes, skipping text nodes.
    pub fn child_elements(&self) -> impl Iterator<Item = &XmlElement> {
        self.children.iter().filter_map(|n| match n {
            XmlNode::Element(el) => Some(el),
            XmlNode::Text(_) => None,
        })
    }

    /// Returns the first direct child element matching `tag`.
    pub fn find_child(&self, tag: &str) -> Option<&XmlElement> {
        self.child_elements().find(|el| el.matches_tag(tag))
    }

    /// Returns a mutable reference to the first direct child element matching `tag`.
    pub fn find_child_mut(&mut self, tag: &str) -> Option<&mut XmlElement> {
        for node in &mut self.children {
            if let XmlNode::Element(el) = node {
                if el.matches_tag(tag) {
                    return Some(el);
                }
            }
        }
        None
    }

    /// Returns a mutable reference to child `qname`, appending a new empty element if absent.
    pub fn ensure_child_mut(&mut self, qname: &str) -> &mut XmlElement {
        let idx = self.children.iter().position(|n| match n {
            XmlNode::Element(el) => el.matches_tag(qname),
            XmlNode::Text(_) => false,
        });
        let target_idx = match idx {
            Some(i) => i,
            None => {
                self.children.push(XmlNode::Element(XmlElement::new(qname)));
                self.children.len() - 1
            }
        };
        match &mut self.children[target_idx] {
            XmlNode::Element(el) => el,
            XmlNode::Text(_) => unreachable!(),
        }
    }

    pub fn text_content(&self) -> String {
        let mut out = String::new();
        let mut stack: Vec<(&[XmlNode], usize)> = vec![(&self.children, 0)];
        while let Some((nodes, idx)) = stack.last_mut() {
            if *idx >= nodes.len() {
                stack.pop();
                continue;
            }
            let node = &nodes[*idx];
            *idx += 1;
            match node {
                XmlNode::Text(t) => out.push_str(t),
                XmlNode::Element(el) => {
                    if stack.len() < MAX_XML_DEPTH * 2 && !el.children.is_empty() {
                        stack.push((&el.children, 0));
                    }
                }
            }
        }
        out
    }

    pub fn effective_children(&self) -> Vec<&XmlElement> {
        let mut result = Vec::with_capacity(self.children.len());
        for child in self.child_elements() {
            if child.local_name() == "AlternateContent" {
                let mut matched_choice = None;
                for branch in child.child_elements() {
                    if branch.local_name() == "Choice" {
                        if let Some(req) = branch.attr("Requires") {
                            let supported = !req.trim().is_empty()
                                && req.split_whitespace().all(|ns| {
                                    matches!(ns, "a14" | "p14" | "c14" | "m" | "p15" | "a16")
                                });
                            if supported {
                                matched_choice = Some(branch);
                                break;
                            }
                        }
                    }
                }
                if let Some(ch_el) = matched_choice.or_else(|| child.find_child("Fallback")) {
                    for inner in ch_el.child_elements() {
                        result.push(inner);
                    }
                }
            } else {
                result.push(child);
            }
        }
        result
    }
}

pub fn unescape_xml(raw: &str) -> String {
    match unescape_xml_checked(raw) {
        Ok(s) => s,
        Err(_) => raw.to_string(),
    }
}

pub fn unescape_xml_checked(raw: &str) -> Result<String, XmlError> {
    if !raw.as_bytes().contains(&b'&') {
        return Ok(raw.to_string());
    }
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        if let Some(semi) = after.find(';') {
            let entity = &after[..semi];
            match entity {
                "amp" => out.push('&'),
                "lt" => out.push('<'),
                "gt" => out.push('>'),
                "quot" => out.push('"'),
                "apos" => out.push('\''),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    let code = u32::from_str_radix(&entity[2..], 16).map_err(|_| {
                        XmlError::Syntax("invalid hex character reference".to_string())
                    })?;
                    if !is_valid_xml10_char(code) {
                        return Err(XmlError::ForbiddenControlChar(code));
                    }
                    let ch = char::from_u32(code)
                        .ok_or_else(|| XmlError::Syntax("invalid unicode scalar".to_string()))?;
                    out.push(ch);
                }
                _ if entity.starts_with('#') => {
                    let code = entity[1..].parse::<u32>().map_err(|_| {
                        XmlError::Syntax("invalid decimal character reference".to_string())
                    })?;
                    if !is_valid_xml10_char(code) {
                        return Err(XmlError::ForbiddenControlChar(code));
                    }
                    let ch = char::from_u32(code)
                        .ok_or_else(|| XmlError::Syntax("invalid unicode scalar".to_string()))?;
                    out.push(ch);
                }
                _ => {
                    return Err(XmlError::ForbiddenConstruct(
                        "custom or external XML entities are forbidden",
                    ));
                }
            }
            rest = &after[semi + 1..];
        } else {
            out.push('&');
            rest = after;
        }
    }
    out.push_str(rest);
    Ok(out)
}

pub fn escape_xml_text(s: &str) -> String {
    if !s.bytes().any(|b| b == b'&' || b == b'<' || b == b'>') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn escape_xml_attr(s: &str) -> String {
    if !s
        .bytes()
        .any(|b| b == b'&' || b == b'<' || b == b'>' || b == b'"')
    {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

struct Parser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    max_depth: usize,
    max_nodes: usize,
    node_count: usize,
}

impl<'a> Parser<'a> {
    fn new(src: &'a str) -> Self {
        let trimmed = src.strip_prefix('\u{feff}').unwrap_or(src);
        Self {
            src: trimmed,
            bytes: trimmed.as_bytes(),
            pos: 0,
            max_depth: MAX_XML_DEPTH,
            max_nodes: MAX_XML_NODES,
            node_count: 0,
        }
    }

    #[inline(always)]
    fn skip_ws(&mut self) {
        let len = self.bytes.len();
        while self.pos < len && is_xml_ws(self.bytes[self.pos]) {
            self.pos += 1;
        }
    }

    #[inline(always)]
    fn starts_with(&self, pat: &[u8]) -> bool {
        self.bytes[self.pos..].starts_with(pat)
    }

    #[inline]
    fn starts_with_ignore_ascii_case(&self, pat: &[u8]) -> bool {
        let rem = &self.bytes[self.pos..];
        rem.len() >= pat.len() && rem[..pat.len()].eq_ignore_ascii_case(pat)
    }

    #[inline]
    fn bump_node_budget(&mut self) -> Result<(), XmlError> {
        self.node_count += 1;
        if self.node_count > self.max_nodes {
            return Err(XmlError::LimitExceeded(
                "xml node count exceeds MAX_XML_NODES",
            ));
        }
        Ok(())
    }

    #[inline]
    fn read_name(&mut self) -> Result<&'a str, XmlError> {
        let start = self.pos;
        let len = self.bytes.len();
        while self.pos < len && !is_name_stop(self.bytes[self.pos]) {
            self.pos += 1;
        }
        if self.pos == start {
            return Err(XmlError::Syntax("expected xml name".to_string()));
        }
        Ok(&self.src[start..self.pos])
    }

    fn parse_document(&mut self) -> Result<XmlDocument, XmlError> {
        validate_xml10_str(self.src)?;
        let mut declaration = None;
        loop {
            self.skip_ws();
            if self.starts_with(b"<?") {
                let end = self.src[self.pos..]
                    .find("?>")
                    .ok_or(XmlError::UnexpectedEof("processing instruction"))?;
                let slice = &self.src[self.pos..self.pos + end + 2];
                if slice.starts_with("<?xml") && declaration.is_none() {
                    declaration = Some(slice.to_string());
                }
                self.pos += end + 2;
            } else if self.starts_with(b"<!--") {
                let end = self.src[self.pos + 4..]
                    .find("-->")
                    .ok_or(XmlError::UnexpectedEof("comment"))?;
                self.pos += 4 + end + 3;
            } else if self.starts_with_ignore_ascii_case(b"<!DOCTYPE")
                || self.starts_with_ignore_ascii_case(b"<!ENTITY")
                || self.starts_with(b"<!")
            {
                return Err(XmlError::ForbiddenConstruct(
                    "DOCTYPE and DTD declarations are forbidden",
                ));
            } else {
                break;
            }
        }
        let root = self.parse_element(0)?;
        Ok(XmlDocument { declaration, root })
    }

    fn parse_element(&mut self, depth: usize) -> Result<XmlElement, XmlError> {
        if depth > self.max_depth {
            return Err(XmlError::LimitExceeded(
                "xml element nesting depth exceeds MAX_XML_DEPTH",
            ));
        }
        self.bump_node_budget()?;

        self.skip_ws();
        if self.pos >= self.bytes.len() || self.bytes[self.pos] != b'<' {
            return Err(XmlError::Syntax(
                "expected '<' starting element".to_string(),
            ));
        }
        self.pos += 1;
        let name = self.read_name()?.to_string();
        let mut attrs = Vec::new();

        loop {
            self.skip_ws();
            if self.pos >= self.bytes.len() {
                return Err(XmlError::UnexpectedEof("element open tag"));
            }
            if self.starts_with(b"/>") {
                self.pos += 2;
                return Ok(XmlElement {
                    name,
                    attrs,
                    children: Vec::new(),
                });
            }
            if self.bytes[self.pos] == b'>' {
                self.pos += 1;
                break;
            }
            let attr_name = self.read_name()?.to_string();
            self.skip_ws();
            if self.pos >= self.bytes.len() || self.bytes[self.pos] != b'=' {
                return Err(XmlError::Syntax(format!(
                    "expected '=' after attribute {}",
                    attr_name
                )));
            }
            self.pos += 1;
            self.skip_ws();
            if self.pos >= self.bytes.len() {
                return Err(XmlError::UnexpectedEof("attribute value"));
            }
            let quote = self.bytes[self.pos];
            if quote != b'"' && quote != b'\'' {
                return Err(XmlError::Syntax(
                    "expected quoted attribute value".to_string(),
                ));
            }
            self.pos += 1;
            let val_start = self.pos;
            while self.pos < self.bytes.len() && self.bytes[self.pos] != quote {
                self.pos += 1;
            }
            if self.pos >= self.bytes.len() {
                return Err(XmlError::UnexpectedEof("attribute closing quote"));
            }
            let raw_val = &self.src[val_start..self.pos];
            self.pos += 1;
            attrs.push((attr_name, unescape_xml_checked(raw_val)?));
        }

        let mut children = Vec::new();
        loop {
            if self.pos >= self.bytes.len() {
                return Err(XmlError::UnexpectedEof("element children"));
            }
            if self.starts_with(b"</") {
                self.pos += 2;
                let close_name = self.read_name()?;
                self.skip_ws();
                if self.pos >= self.bytes.len() || self.bytes[self.pos] != b'>' {
                    return Err(XmlError::Syntax("expected '>' on closing tag".to_string()));
                }
                self.pos += 1;
                if close_name != name {
                    return Err(XmlError::MismatchedClosingTag {
                        expected: name,
                        found: close_name.to_string(),
                    });
                }
                break;
            } else if self.starts_with(b"<!--") {
                let end = self.src[self.pos + 4..]
                    .find("-->")
                    .ok_or(XmlError::UnexpectedEof("comment"))?;
                self.pos += 4 + end + 3;
            } else if self.starts_with(b"<![CDATA[") {
                let end = self.src[self.pos + 9..]
                    .find("]]>")
                    .ok_or(XmlError::UnexpectedEof("cdata"))?;
                let cdata = &self.src[self.pos + 9..self.pos + 9 + end];
                self.bump_node_budget()?;
                children.push(XmlNode::Text(cdata.to_string()));
                self.pos += 9 + end + 3;
            } else if self.starts_with_ignore_ascii_case(b"<!DOCTYPE")
                || self.starts_with_ignore_ascii_case(b"<!ENTITY")
                || self.starts_with(b"<!")
            {
                return Err(XmlError::ForbiddenConstruct(
                    "DOCTYPE and ENTITY declarations are forbidden",
                ));
            } else if self.starts_with(b"<?") {
                let end = self.src[self.pos..]
                    .find("?>")
                    .ok_or(XmlError::UnexpectedEof("pi"))?;
                self.pos += end + 2;
            } else if self.bytes[self.pos] == b'<' {
                let child = self.parse_element(depth + 1)?;
                children.push(XmlNode::Element(child));
            } else {
                let text_start = self.pos;
                while self.pos < self.bytes.len() && self.bytes[self.pos] != b'<' {
                    self.pos += 1;
                }
                let raw_text = &self.src[text_start..self.pos];
                if !raw_text.trim().is_empty() || name.ends_with(":t") || name == "t" {
                    self.bump_node_budget()?;
                    children.push(XmlNode::Text(unescape_xml_checked(raw_text)?));
                }
            }
        }

        Ok(XmlElement {
            name,
            attrs,
            children,
        })
    }
}

pub fn parse_xml<S: AsRef<str>>(src: S) -> Result<XmlDocument, XmlError> {
    Parser::new(src.as_ref()).parse_document()
}

pub fn parse_xml_with_limits<S: AsRef<str>>(
    src: S,
    max_depth: usize,
    max_nodes: usize,
) -> Result<XmlDocument, XmlError> {
    let mut parser = Parser::new(src.as_ref());
    parser.max_depth = max_depth;
    parser.max_nodes = max_nodes;
    parser.parse_document()
}

enum SerializeFrame<'a> {
    Enter(&'a XmlElement, usize),
    Text(&'a str),
    Exit(&'a str),
}

fn write_element_iterative(root: &XmlElement, out: &mut String) {
    let mut stack: Vec<SerializeFrame<'_>> = vec![SerializeFrame::Enter(root, 0)];
    while let Some(frame) = stack.pop() {
        match frame {
            SerializeFrame::Enter(el, depth) => {
                out.push('<');
                out.push_str(&el.name);
                for (k, v) in &el.attrs {
                    out.push(' ');
                    out.push_str(k);
                    out.push_str("=\"");
                    out.push_str(&escape_xml_attr(v));
                    out.push('"');
                }
                if el.children.is_empty() || depth > MAX_XML_DEPTH * 2 {
                    out.push_str("/>");
                    continue;
                }
                out.push('>');
                stack.push(SerializeFrame::Exit(&el.name));
                for child in el.children.iter().rev() {
                    match child {
                        XmlNode::Element(c) => stack.push(SerializeFrame::Enter(c, depth + 1)),
                        XmlNode::Text(t) => stack.push(SerializeFrame::Text(t)),
                    }
                }
            }
            SerializeFrame::Text(t) => {
                out.push_str(&escape_xml_text(t));
            }
            SerializeFrame::Exit(name) => {
                out.push_str("</");
                out.push_str(name);
                out.push('>');
            }
        }
    }
}

pub fn serialize_xml(doc: &XmlDocument) -> String {
    let mut out = String::new();
    match &doc.declaration {
        Some(decl) => out.push_str(decl),
        None => out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>"),
    }
    write_element_iterative(&doc.root, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lut_scanner_preserves_z_order_and_attributes() {
        let xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><p:spTree><p:sp id=\"1\"/><p:pic id=\"2\"/><p:grpSp id=\"3\"><a:t>X &amp; Y</a:t></p:grpSp></p:spTree>";
        let doc = parse_xml(xml).expect("valid xml");
        let ids: Vec<&str> = doc
            .root
            .child_elements()
            .filter_map(|e| e.attr("id"))
            .collect();
        assert_eq!(ids, vec!["1", "2", "3"]);
        assert_eq!(doc.root.text_content(), "X & Y");
        assert_eq!(
            doc,
            parse_xml(serialize_xml(&doc)).expect("roundtrip serialize")
        );
    }

    #[test]
    fn rejects_doctype_entity_control_chars_and_deep_nesting_fail_closed() {
        let xxe =
            "<?xml version=\"1.0\"?><!DOCTYPE lolz [<!ENTITY lol \"boom\">]><root>&lol;</root>";
        assert!(matches!(
            parse_xml(xxe),
            Err(XmlError::ForbiddenConstruct(_))
        ));

        let inner_ent = "<root><!ENTITY bad \"x\"></root>";
        assert!(matches!(
            parse_xml(inner_ent),
            Err(XmlError::ForbiddenConstruct(_))
        ));

        let ctrl_raw = "<root>\u{0000}</root>";
        assert!(matches!(
            parse_xml(ctrl_raw),
            Err(XmlError::ForbiddenControlChar(0))
        ));

        let ctrl_ref = "<root>&#x00;</root>";
        assert!(matches!(
            parse_xml(ctrl_ref),
            Err(XmlError::ForbiddenControlChar(0))
        ));

        let mut deep = String::new();
        for _ in 0..300 {
            deep.push_str("<a>");
        }
        for _ in 0..300 {
            deep.push_str("</a>");
        }
        assert!(matches!(parse_xml(&deep), Err(XmlError::LimitExceeded(_))));
    }
}
