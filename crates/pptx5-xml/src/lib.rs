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

mod schema_order;
mod swar_scan;
pub use schema_order::canonicalize_ooxml_element;
pub use swar_scan::{
    byte_offset_to_line_col, decode_xml_entities_fast, parse_hex_rgb24_fast, parse_i64_fast,
    prescan_xml_swar, swar_find_any3, swar_find_byte, swar_find_either2, swar_skip_ws, TagBloom64,
    XmlSwarStats,
};

use std::fmt;
use std::sync::Arc;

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

/// Canonical OOXML and XML 1.0 namespace URI constants.
pub mod ns {
    /// Built-in XML 1.0 namespace (`xml:` prefix).
    pub const XML: &str = "http://www.w3.org/XML/1998/namespace";
    /// PresentationML main namespace (`p:`).
    pub const PML: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
    /// DrawingML main namespace (`a:`).
    pub const DML: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
    /// DrawingML ChartML namespace (`c:`).
    pub const CHART: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
    /// DrawingML ChartEx extended charts namespace (`cx:`).
    pub const CHART_EX: &str = "http://schemas.microsoft.com/office/drawing/2014/chartex";
    /// DrawingML DiagramML namespace (`dgm:`).
    pub const DIAGRAM: &str = "http://schemas.openxmlformats.org/drawingml/2006/diagram";
    /// DiagramML cached drawing namespace (`dsp:`).
    pub const DIAGRAM_DRAWING: &str = "http://schemas.microsoft.com/office/drawing/2008/diagram";
    /// OOXML package relationships namespace (`r:`).
    pub const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    /// OPC relationships part namespace.
    pub const PKG_REL: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
    /// Markup Compatibility namespace (`mc:`).
    pub const MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";
    /// Office MathML namespace (`m:`).
    pub const OMML: &str = "http://schemas.openxmlformats.org/officeDocument/2006/math";
    /// DrawingML 2010 extension namespace (`a14:`).
    pub const A14: &str = "http://schemas.microsoft.com/office/drawing/2010/main";
    /// DrawingML 2014 extension namespace (`a16:`).
    pub const A16: &str = "http://schemas.microsoft.com/office/drawing/2014/main";
    /// ChartML 2007/2010 extension namespace (`c14:`).
    pub const C14: &str = "http://schemas.microsoft.com/office/drawing/2007/8/2/chart";
    /// PresentationML 2010 extension namespace (`p14:`).
    pub const P14: &str = "http://schemas.microsoft.com/office/powerpoint/2010/main";
    /// PresentationML 2012 extension namespace (`p15:`).
    pub const P15: &str = "http://schemas.microsoft.com/office/powerpoint/2012/main";
    /// PresentationML 2015 Morph extension namespace (`p159:`).
    pub const P159: &str = "http://schemas.microsoft.com/office/powerpoint/2015/09/main";

    /// Returns `true` if `uri` is a supported `mc:Choice` capability namespace.
    pub fn is_supported_mc_uri(uri: &str) -> bool {
        matches!(
            uri,
            A14 | A16 | C14 | P14 | P15 | P159 | OMML | CHART_EX | DIAGRAM_DRAWING
        )
    }

    /// Maps a canonical OOXML/XML prefix (`"p"`, `"a"`, `"r"`, `"c"`, `"cx"`, `"dgm"`, `"dsp"`,
    /// `"m"`, `"mc"`, `"p14"`, `"p15"`, `"p159"`, `"a14"`, `"a16"`, `"c14"`, `"xml"`) to its
    /// standard namespace URI.
    pub fn uri_for_canonical_prefix(prefix: &str) -> Option<&'static str> {
        match prefix {
            "xml" => Some(XML),
            "p" => Some(PML),
            "a" => Some(DML),
            "c" => Some(CHART),
            "cx" => Some(CHART_EX),
            "dgm" => Some(DIAGRAM),
            "dsp" => Some(DIAGRAM_DRAWING),
            "r" => Some(REL),
            "mc" => Some(MC),
            "m" => Some(OMML),
            "a14" => Some(A14),
            "a16" => Some(A16),
            "c14" => Some(C14),
            "p14" => Some(P14),
            "p15" => Some(P15),
            "p159" => Some(P159),
            _ => None,
        }
    }
}

/// Lexical XML namespace binding stack supporting default (`xmlns="..."`) and
/// prefixed (`xmlns:p="..."`) declarations per Namespaces in XML 1.0.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NamespaceScope {
    frames: Vec<Vec<(Option<String>, String)>>,
}

impl NamespaceScope {
    /// Creates an empty namespace scope (built-in `xml:` prefix is always implicitly bound).
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a namespace scope initialized with declarations on `el`.
    pub fn from_element(el: &XmlElement) -> Self {
        let mut scope = Self::new();
        scope.push_element(el);
        scope
    }

    /// Pushes any `xmlns` / `xmlns:*` declarations present on `el`.
    pub fn push_element(&mut self, el: &XmlElement) {
        self.push_attrs(&el.attrs);
    }

    fn push_attrs(&mut self, attrs: &[(String, String)]) {
        let mut bindings = Vec::new();
        for (k, v) in attrs {
            if k == "xmlns" {
                bindings.push((None, v.clone()));
            } else if let Some(prefix) = k.strip_prefix("xmlns:") {
                if !prefix.is_empty() {
                    bindings.push((Some(prefix.to_string()), v.clone()));
                }
            }
        }
        self.frames.push(bindings);
    }

    /// Pops the innermost element namespace frame.
    pub fn pop(&mut self) {
        self.frames.pop();
    }

    /// Returns a cloned child scope with `el`'s namespace declarations pushed.
    pub fn child_for(&self, el: &XmlElement) -> Self {
        let mut next = self.clone();
        next.push_element(el);
        next
    }

    /// Resolves `prefix` (`None` for the default namespace) to its bound namespace URI.
    pub fn resolve_prefix(&self, prefix: Option<&str>) -> Option<&str> {
        if prefix == Some("xml") {
            return Some(ns::XML);
        }
        for frame in self.frames.iter().rev() {
            for (p, uri) in frame.iter().rev() {
                if p.as_deref() == prefix {
                    return if uri.is_empty() {
                        None
                    } else {
                        Some(uri.as_str())
                    };
                }
            }
        }
        None
    }

    /// Resolves an element qualified name (`"p:sp"` or `"sp"`) to `(Option<ns_uri>, local_name)`.
    pub fn resolve_element_name<'a>(&'a self, qname: &'a str) -> (Option<&'a str>, &'a str) {
        match split_qname(qname) {
            (Some(prefix), local) => (self.resolve_prefix(Some(prefix)), local),
            (None, local) => (self.resolve_prefix(None), local),
        }
    }

    /// Resolves an attribute qualified name to `(Option<ns_uri>, local_name)`.
    /// Per XML Namespaces 1.0 section 6.2, unprefixed attributes are in no namespace.
    pub fn resolve_attr_name<'a>(&'a self, qname: &'a str) -> (Option<&'a str>, &'a str) {
        match split_qname(qname) {
            (Some(prefix), local) => (self.resolve_prefix(Some(prefix)), local),
            (None, local) => (None, local),
        }
    }

    /// Finds the active prefix bound to `ns_uri` (`Some(Some("r"))` for `xmlns:r`,
    /// `Some(None)` for default `xmlns="..."`, or `None` if unbound).
    pub fn prefix_for_uri(&self, ns_uri: &str) -> Option<Option<&str>> {
        if ns_uri == ns::XML {
            return Some(Some("xml"));
        }
        for frame in self.frames.iter().rev() {
            for (p, uri) in frame.iter().rev() {
                if uri == ns_uri && self.resolve_prefix(p.as_deref()) == Some(ns_uri) {
                    return Some(p.as_deref());
                }
            }
        }
        None
    }

    /// Finds an active non-default prefix (`xmlns:foo="..."`) bound to `ns_uri` for attributes.
    pub fn prefixed_for_uri(&self, ns_uri: &str) -> Option<&str> {
        if ns_uri == ns::XML {
            return Some("xml");
        }
        for frame in self.frames.iter().rev() {
            for (p, uri) in frame.iter().rev() {
                if let Some(ref pref) = p {
                    if uri == ns_uri && self.resolve_prefix(Some(pref.as_str())) == Some(ns_uri) {
                        return Some(pref.as_str());
                    }
                }
            }
        }
        None
    }
}

/// Splits a qualified XML name into `(Option<prefix>, local_name)`.
#[inline]
pub fn split_qname(qname: &str) -> (Option<&str>, &str) {
    match qname.as_bytes().iter().position(|&b| b == b':') {
        Some(idx) => (Some(&qname[..idx]), &qname[idx + 1..]),
        None => (None, qname),
    }
}

/// A child node inside an [`XmlElement`] or document prolog/epilog: nested element,
/// character data, raw CDATA section, comment, or processing instruction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XmlNode {
    Element(XmlElement),
    Text(String),
    CData(String),
    Comment(String),
    ProcessingInstruction { target: String, data: String },
}

/// Order-preserving XML element DOM node storing qualified tag name, attributes, children,
/// and lexical XML namespace bindings inherited from its parsed document scope.
#[derive(Debug, Clone, Eq)]
pub struct XmlElement {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<XmlNode>,
    ns_scope: Option<Arc<NamespaceScope>>,
}

impl PartialEq for XmlElement {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.attrs == other.attrs && self.children == other.children
    }
}

/// Parsed XML document consisting of an optional XML declaration, prolog trivia
/// (comments/PIs before the root), root [`XmlElement`], and epilog trivia after the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlDocument {
    pub declaration: Option<String>,
    pub prolog: Vec<XmlNode>,
    pub root: XmlElement,
    pub epilog: Vec<XmlNode>,
}

impl XmlDocument {
    /// Constructs a new [`XmlDocument`] with empty prolog and epilog trivia.
    pub fn new(declaration: Option<String>, root: XmlElement) -> Self {
        Self {
            declaration,
            prolog: Vec::new(),
            root,
            epilog: Vec::new(),
        }
    }

    /// Returns a [`NamespaceScope`] populated with namespace declarations on `self.root`.
    pub fn root_namespace_scope(&self) -> NamespaceScope {
        NamespaceScope::from_element(&self.root)
    }

    /// Searches the document depth-first for the first element matching `(ns_uri, local)`
    /// using lexical namespace scopes inherited from the root.
    pub fn find_descendant_ns(&self, ns_uri: &str, local: &str) -> Option<&XmlElement> {
        let mut scope = NamespaceScope::new();
        find_descendant_ns_rec(&self.root, ns_uri, local, &mut scope, 0)
    }
}

fn find_descendant_ns_rec<'a>(
    el: &'a XmlElement,
    ns_uri: &str,
    local: &str,
    scope: &mut NamespaceScope,
    depth: usize,
) -> Option<&'a XmlElement> {
    if depth > MAX_XML_DEPTH {
        return None;
    }
    scope.push_element(el);
    let matched = el.matches_expanded(ns_uri, local, scope);
    if matched {
        scope.pop();
        return Some(el);
    }
    for ch in el.child_elements() {
        if let Some(hit) = find_descendant_ns_rec(ch, ns_uri, local, scope, depth + 1) {
            scope.pop();
            return Some(hit);
        }
    }
    scope.pop();
    None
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
            ns_scope: None,
        }
    }

    /// Creates an [`XmlElement`] from explicit `name`, `attrs`, and `children`.
    pub fn from_parts(
        name: impl Into<String>,
        attrs: Vec<(String, String)>,
        children: Vec<XmlNode>,
    ) -> Self {
        let has_xmlns = attrs
            .iter()
            .any(|(k, _)| k == "xmlns" || k.starts_with("xmlns:"));
        let ns_scope = if has_xmlns {
            let mut sc = NamespaceScope::new();
            sc.push_attrs(&attrs);
            Some(Arc::new(sc))
        } else {
            None
        };
        Self {
            name: name.into(),
            attrs,
            children,
            ns_scope,
        }
    }

    /// Returns the resolved XML namespace URI of `self` from its lexical document scope, if bound.
    #[inline]
    pub fn ns_uri(&self) -> Option<&str> {
        if let Some(ref scope) = self.ns_scope {
            return scope.resolve_element_name(&self.name).0;
        }
        let (pref, _) = split_qname(&self.name);
        if pref == Some("xml") {
            return Some(ns::XML);
        }
        for (k, v) in self.attrs.iter().rev() {
            let matches_pref = match pref {
                None => k == "xmlns",
                Some(p) => k.strip_prefix("xmlns:") == Some(p),
            };
            if matches_pref {
                return if v.is_empty() { None } else { Some(v.as_str()) };
            }
        }
        None
    }

    /// Returns `true` if `self` has local name `local` and its lexical namespace URI equals `ns_uri`.
    #[inline]
    pub fn matches_ns(&self, ns_uri: &str, local: &str) -> bool {
        self.local_name() == local && self.ns_uri() == Some(ns_uri)
    }

    /// Returns the local tag name without namespace prefix.
    #[inline]
    pub fn local_name(&self) -> &str {
        local_tag_name(&self.name)
    }

    /// Returns `true` if `self` matches `target`.
    ///
    /// When `target` carries a canonical OOXML prefix (`"p:sld"`, `"a:xfrm"`, `"c:chart"`, etc.)
    /// and `self` carries lexical namespace bindings, matching resolves by `(namespace_uri, local_name)`
    /// rather than raw prefix string, automatically matching custom prefixes and default `xmlns`.
    #[inline]
    pub fn matches_tag(&self, target: &str) -> bool {
        match split_qname(target) {
            (None, local) => self.local_name() == local,
            (Some(target_pref), target_local) => {
                if self.local_name() != target_local {
                    return false;
                }
                if let Some(expected_uri) = ns::uri_for_canonical_prefix(target_pref) {
                    if let Some(actual_uri) = self.ns_uri() {
                        return actual_uri == expected_uri;
                    }
                }
                self.name == target
            }
        }
    }

    /// Looks up an attribute value by exact qualified name, namespace-URI-resolved canonical prefix
    /// (e.g. `"r:id"` matching `rel:id="..."` when `xmlns:rel` is bound to OOXML relationships),
    /// or local name.
    pub fn attr(&self, key: &str) -> Option<&str> {
        match split_qname(key) {
            (None, local) => {
                for (k, v) in &self.attrs {
                    if k == local || local_tag_name(k) == local {
                        return Some(v.as_str());
                    }
                }
                None
            }
            (Some(target_pref), target_local) => {
                let expected_uri = ns::uri_for_canonical_prefix(target_pref);
                if let (Some(exp_uri), Some(ref scope)) = (expected_uri, &self.ns_scope) {
                    for (k, v) in &self.attrs {
                        if k == "xmlns" || k.starts_with("xmlns:") {
                            continue;
                        }
                        let (uri, loc) = scope.resolve_attr_name(k);
                        if loc == target_local && uri == Some(exp_uri) {
                            return Some(v.as_str());
                        }
                    }
                }
                for (k, v) in &self.attrs {
                    if k == key {
                        if let (Some(exp_uri), Some(ref scope)) = (expected_uri, &self.ns_scope) {
                            if let (Some(actual_uri), _) = scope.resolve_attr_name(k) {
                                if actual_uri != exp_uri {
                                    continue;
                                }
                            }
                        }
                        return Some(v.as_str());
                    }
                }
                None
            }
        }
    }

    /// Looks up an attribute by `(ns_uri, local)` using this element's lexical namespace scope.
    pub fn attr_uri(&self, ns_uri: &str, local: &str) -> Option<&str> {
        if let Some(ref scope) = self.ns_scope {
            for (k, v) in &self.attrs {
                if k == "xmlns" || k.starts_with("xmlns:") {
                    continue;
                }
                let (uri, loc) = scope.resolve_attr_name(k);
                if loc == local && uri == Some(ns_uri) {
                    return Some(v.as_str());
                }
            }
            return None;
        }
        let scope = NamespaceScope::from_element(self);
        self.attr_ns(ns_uri, local, &scope)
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

    /// Returns the namespace prefix before `:`, if any (`"p:sp"` -> `Some("p")`).
    #[inline]
    pub fn prefix(&self) -> Option<&str> {
        split_qname(&self.name).0
    }

    /// Returns all namespace declarations (`xmlns="..."` and `xmlns:prefix="..."`) on `self`.
    pub fn declared_namespaces(&self) -> Vec<(Option<&str>, &str)> {
        let mut out = Vec::new();
        for (k, v) in &self.attrs {
            if k == "xmlns" {
                out.push((None, v.as_str()));
            } else if let Some(p) = k.strip_prefix("xmlns:") {
                if !p.is_empty() {
                    out.push((Some(p), v.as_str()));
                }
            }
        }
        out
    }

    /// Resolves `self`'s element namespace URI under `scope` (including `self`'s own `xmlns` attrs).
    pub fn resolve_ns_uri(&self, parent_scope: &NamespaceScope) -> Option<String> {
        let local_scope = parent_scope.child_for(self);
        local_scope
            .resolve_element_name(&self.name)
            .0
            .map(|s| s.to_string())
    }

    /// Returns `true` if `self` has local name `local` and resolves to namespace URI `ns_uri`
    /// under `scope` (accounting for declarations on `self`).
    pub fn matches_expanded(&self, ns_uri: &str, local: &str, scope: &NamespaceScope) -> bool {
        if self.local_name() != local {
            return false;
        }
        let eff_scope = scope.child_for(self);
        eff_scope.resolve_element_name(&self.name).0 == Some(ns_uri)
    }

    /// Looks up an attribute by `(ns_uri, local)` using lexical namespace declarations on
    /// `scope` plus `self`.
    pub fn attr_ns(&self, ns_uri: &str, local: &str, scope: &NamespaceScope) -> Option<&str> {
        let eff_scope = scope.child_for(self);
        for (k, v) in &self.attrs {
            if k == "xmlns" || k.starts_with("xmlns:") {
                continue;
            }
            let (uri, loc) = eff_scope.resolve_attr_name(k);
            if loc == local && uri == Some(ns_uri) {
                return Some(v.as_str());
            }
        }
        None
    }

    /// Sets or updates an attribute identified by `(ns_uri, local)`.
    /// Reuses an existing prefix bound to `ns_uri` in `scope` or on `self`; otherwise declares
    /// `xmlns:{preferred_prefix}="{ns_uri}"` on `self` before setting `{preferred_prefix}:{local}`.
    pub fn set_attr_ns(
        &mut self,
        ns_uri: &str,
        preferred_prefix: &str,
        local: &str,
        val: impl Into<String>,
        scope: &NamespaceScope,
    ) {
        let eff_scope = scope.child_for(self);
        let val_s = val.into();
        for (k, v) in &mut self.attrs {
            if k == "xmlns" || k.starts_with("xmlns:") {
                continue;
            }
            let (uri, loc) = eff_scope.resolve_attr_name(k);
            if loc == local && uri == Some(ns_uri) {
                *v = val_s;
                return;
            }
        }
        let prefix = if let Some(existing) = eff_scope.prefixed_for_uri(ns_uri) {
            existing.to_string()
        } else {
            let mut candidate = if preferred_prefix.is_empty() {
                "ns0".to_string()
            } else {
                preferred_prefix.to_string()
            };
            let mut suffix = 1usize;
            while eff_scope.resolve_prefix(Some(&candidate)).is_some() {
                candidate = format!("{}{}", preferred_prefix, suffix);
                suffix += 1;
            }
            self.attrs
                .push((format!("xmlns:{}", candidate), ns_uri.to_string()));
            candidate
        };
        self.attrs.push((format!("{}:{}", prefix, local), val_s));
    }

    /// Returns the first direct child element matching `(ns_uri, local)` under `scope`.
    pub fn find_child_ns(
        &self,
        ns_uri: &str,
        local: &str,
        scope: &NamespaceScope,
    ) -> Option<&XmlElement> {
        let eff_scope = scope.child_for(self);
        self.child_elements()
            .find(|el| el.matches_expanded(ns_uri, local, &eff_scope))
    }

    /// Returns a mutable reference to the first direct child element matching `(ns_uri, local)`.
    pub fn find_child_ns_mut(
        &mut self,
        ns_uri: &str,
        local: &str,
        scope: &NamespaceScope,
    ) -> Option<&mut XmlElement> {
        let eff_scope = scope.child_for(self);
        for node in &mut self.children {
            if let XmlNode::Element(el) = node {
                if el.matches_expanded(ns_uri, local, &eff_scope) {
                    return Some(el);
                }
            }
        }
        None
    }

    /// Returns all direct child elements matching `(ns_uri, local)` under `scope`.
    pub fn child_elements_ns(
        &self,
        ns_uri: &str,
        local: &str,
        scope: &NamespaceScope,
    ) -> Vec<&XmlElement> {
        let eff_scope = scope.child_for(self);
        self.child_elements()
            .filter(|el| el.matches_expanded(ns_uri, local, &eff_scope))
            .collect()
    }

    /// Iterates over all direct child [`XmlElement`] nodes, skipping text, CDATA, comments, and PIs.
    pub fn child_elements(&self) -> impl Iterator<Item = &XmlElement> {
        self.children.iter().filter_map(|n| match n {
            XmlNode::Element(el) => Some(el),
            XmlNode::Text(_)
            | XmlNode::CData(_)
            | XmlNode::Comment(_)
            | XmlNode::ProcessingInstruction { .. } => None,
        })
    }

    /// Returns the first direct child element matching `tag` (namespace-URI aware).
    pub fn find_child(&self, tag: &str) -> Option<&XmlElement> {
        self.child_elements().find(|el| el.matches_tag(tag))
    }

    /// Returns all direct child elements matching `tag` (namespace-URI aware).
    pub fn find_children(&self, tag: &str) -> Vec<&XmlElement> {
        self.child_elements()
            .filter(|el| el.matches_tag(tag))
            .collect()
    }

    /// Returns the first direct child element matching `(ns_uri, local)` via its lexical scope.
    pub fn find_child_uri(&self, ns_uri: &str, local: &str) -> Option<&XmlElement> {
        self.child_elements()
            .find(|el| el.matches_ns(ns_uri, local))
    }

    /// Returns all direct child elements matching `(ns_uri, local)` via their lexical scopes.
    pub fn find_children_uri(&self, ns_uri: &str, local: &str) -> Vec<&XmlElement> {
        self.child_elements()
            .filter(|el| el.matches_ns(ns_uri, local))
            .collect()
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
            XmlNode::Text(_)
            | XmlNode::CData(_)
            | XmlNode::Comment(_)
            | XmlNode::ProcessingInstruction { .. } => false,
        });
        let target_idx = match idx {
            Some(i) => i,
            None => {
                let effective_name = match (split_qname(qname), &self.ns_scope) {
                    ((Some(pref), local), Some(scope)) => ns::uri_for_canonical_prefix(pref)
                        .and_then(|uri| scope.prefix_for_uri(uri))
                        .map(|bound| match bound {
                            Some(p) => format!("{}:{}", p, local),
                            None => local.to_string(),
                        })
                        .unwrap_or_else(|| qname.to_string()),
                    _ => qname.to_string(),
                };
                let mut child = XmlElement::new(effective_name);
                child.ns_scope = self.ns_scope.clone();
                self.children.push(XmlNode::Element(child));
                self.children.len() - 1
            }
        };
        match &mut self.children[target_idx] {
            XmlNode::Element(el) => el,
            _ => unreachable!(),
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
                XmlNode::Text(t) | XmlNode::CData(t) => out.push_str(t),
                XmlNode::Element(el) => {
                    if stack.len() < MAX_XML_DEPTH * 2 && !el.children.is_empty() {
                        stack.push((&el.children, 0));
                    }
                }
                XmlNode::Comment(_) | XmlNode::ProcessingInstruction { .. } => {}
            }
        }
        out
    }

    /// Resolves `mc:AlternateContent` branches using a lexical [`NamespaceScope`], matching
    /// `Requires` prefixes against resolved namespace URIs (with legacy prefix fallback when
    /// a fragment lacks `xmlns:` declarations).
    pub fn effective_children_with_scope(&self, scope: &NamespaceScope) -> Vec<&XmlElement> {
        let parent_scope = scope.child_for(self);
        let mut result = Vec::with_capacity(self.children.len());
        for child in self.child_elements() {
            let is_alt = child.matches_expanded(ns::MC, "AlternateContent", &parent_scope)
                || child.local_name() == "AlternateContent";
            if is_alt {
                let alt_scope = parent_scope.child_for(child);
                let mut matched_choice = None;
                for branch in child.child_elements() {
                    if branch.local_name() == "Choice" {
                        let branch_scope = alt_scope.child_for(branch);
                        if let Some(req) = branch.attr("Requires") {
                            let supported = !req.trim().is_empty()
                                && req.split_whitespace().all(|pref| {
                                    if let Some(uri) = branch_scope.resolve_prefix(Some(pref)) {
                                        ns::is_supported_mc_uri(uri)
                                    } else {
                                        matches!(
                                            pref,
                                            "a14" | "p14" | "c14" | "m" | "p15" | "a16" | "cx"
                                        )
                                    }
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

    pub fn effective_children(&self) -> Vec<&XmlElement> {
        if let Some(ref scope) = self.ns_scope {
            self.effective_children_with_scope(scope)
        } else {
            let scope = NamespaceScope::new();
            self.effective_children_with_scope(&scope)
        }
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
    scope_stack: Vec<Arc<NamespaceScope>>,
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
            scope_stack: vec![Arc::new(NamespaceScope::new())],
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

    fn parse_pi_body(raw_inner: &str) -> Result<(String, String), XmlError> {
        let trimmed = raw_inner.trim_start();
        if trimmed.is_empty() {
            return Err(XmlError::Syntax(
                "empty processing instruction target".to_string(),
            ));
        }
        let mut split_idx = trimmed.len();
        for (i, b) in trimmed.as_bytes().iter().enumerate() {
            if is_xml_ws(*b) {
                split_idx = i;
                break;
            }
        }
        let target = trimmed[..split_idx].to_string();
        let data = trimmed[split_idx..].trim_start().to_string();
        Ok((target, data))
    }

    fn parse_document(&mut self) -> Result<XmlDocument, XmlError> {
        validate_xml10_str(self.src)?;
        let mut declaration = None;
        let mut prolog = Vec::new();
        loop {
            self.skip_ws();
            if self.starts_with(b"<?") {
                let end = self.src[self.pos + 2..]
                    .find("?>")
                    .ok_or(XmlError::UnexpectedEof("processing instruction"))?;
                let inner = &self.src[self.pos + 2..self.pos + 2 + end];
                let slice = &self.src[self.pos..self.pos + 2 + end + 2];
                let is_xml_decl = inner.starts_with("xml")
                    && inner.as_bytes().get(3).map_or(true, |&b| is_xml_ws(b));
                if is_xml_decl && declaration.is_none() && prolog.is_empty() {
                    declaration = Some(slice.to_string());
                } else {
                    let (target, data) = Self::parse_pi_body(inner)?;
                    self.bump_node_budget()?;
                    prolog.push(XmlNode::ProcessingInstruction { target, data });
                }
                self.pos += 2 + end + 2;
            } else if self.starts_with(b"<!--") {
                let end = self.src[self.pos + 4..]
                    .find("-->")
                    .ok_or(XmlError::UnexpectedEof("comment"))?;
                let comment = &self.src[self.pos + 4..self.pos + 4 + end];
                self.bump_node_budget()?;
                prolog.push(XmlNode::Comment(comment.to_string()));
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
        let mut epilog = Vec::new();
        loop {
            self.skip_ws();
            if self.pos >= self.bytes.len() {
                break;
            }
            if self.starts_with(b"<!--") {
                let end = self.src[self.pos + 4..]
                    .find("-->")
                    .ok_or(XmlError::UnexpectedEof("epilog comment"))?;
                let comment = &self.src[self.pos + 4..self.pos + 4 + end];
                self.bump_node_budget()?;
                epilog.push(XmlNode::Comment(comment.to_string()));
                self.pos += 4 + end + 3;
            } else if self.starts_with(b"<?") {
                let end = self.src[self.pos + 2..]
                    .find("?>")
                    .ok_or(XmlError::UnexpectedEof("epilog processing instruction"))?;
                let inner = &self.src[self.pos + 2..self.pos + 2 + end];
                let (target, data) = Self::parse_pi_body(inner)?;
                self.bump_node_budget()?;
                epilog.push(XmlNode::ProcessingInstruction { target, data });
                self.pos += 2 + end + 2;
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
        Ok(XmlDocument {
            declaration,
            prolog,
            root,
            epilog,
        })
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
        let mut is_self_closing = false;

        loop {
            self.skip_ws();
            if self.pos >= self.bytes.len() {
                return Err(XmlError::UnexpectedEof("element open tag"));
            }
            if self.starts_with(b"/>") {
                self.pos += 2;
                is_self_closing = true;
                break;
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

        let has_xmlns = attrs
            .iter()
            .any(|(k, _)| k == "xmlns" || k.starts_with("xmlns:"));
        let (elem_scope, pushed_scope) = if has_xmlns {
            let mut next = self
                .scope_stack
                .last()
                .map(|s| (**s).clone())
                .unwrap_or_default();
            next.push_attrs(&attrs);
            let arc = Arc::new(next);
            if !is_self_closing {
                self.scope_stack.push(Arc::clone(&arc));
            }
            (arc, !is_self_closing)
        } else {
            let arc = self
                .scope_stack
                .last()
                .map(Arc::clone)
                .unwrap_or_else(|| Arc::new(NamespaceScope::new()));
            (arc, false)
        };

        if is_self_closing {
            return Ok(XmlElement {
                name,
                attrs,
                children: Vec::new(),
                ns_scope: Some(elem_scope),
            });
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
                let comment = &self.src[self.pos + 4..self.pos + 4 + end];
                self.bump_node_budget()?;
                children.push(XmlNode::Comment(comment.to_string()));
                self.pos += 4 + end + 3;
            } else if self.starts_with(b"<![CDATA[") {
                let end = self.src[self.pos + 9..]
                    .find("]]>")
                    .ok_or(XmlError::UnexpectedEof("cdata"))?;
                let cdata = &self.src[self.pos + 9..self.pos + 9 + end];
                self.bump_node_budget()?;
                children.push(XmlNode::CData(cdata.to_string()));
                self.pos += 9 + end + 3;
            } else if self.starts_with_ignore_ascii_case(b"<!DOCTYPE")
                || self.starts_with_ignore_ascii_case(b"<!ENTITY")
                || self.starts_with(b"<!")
            {
                return Err(XmlError::ForbiddenConstruct(
                    "DOCTYPE and ENTITY declarations are forbidden",
                ));
            } else if self.starts_with(b"<?") {
                let end = self.src[self.pos + 2..]
                    .find("?>")
                    .ok_or(XmlError::UnexpectedEof("pi"))?;
                let inner = &self.src[self.pos + 2..self.pos + 2 + end];
                let (target, data) = Self::parse_pi_body(inner)?;
                self.bump_node_budget()?;
                children.push(XmlNode::ProcessingInstruction { target, data });
                self.pos += 2 + end + 2;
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

        if pushed_scope {
            self.scope_stack.pop();
        }

        Ok(XmlElement {
            name,
            attrs,
            children,
            ns_scope: Some(elem_scope),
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
    CData(&'a str),
    Comment(&'a str),
    Pi(&'a str, &'a str),
    Exit(&'a str),
}

fn write_cdata_safe(data: &str, out: &mut String) {
    out.push_str("<![CDATA[");
    let mut rest = data;
    while let Some(pos) = rest.find("]]>") {
        out.push_str(&rest[..pos]);
        out.push_str("]]]]><![CDATA[>");
        rest = &rest[pos + 3..];
    }
    out.push_str(rest);
    out.push_str("]]>");
}

fn write_trivia_node(node: &XmlNode, out: &mut String) {
    match node {
        XmlNode::Comment(c) => {
            out.push_str("<!--");
            out.push_str(c);
            out.push_str("-->");
        }
        XmlNode::ProcessingInstruction { target, data } => {
            out.push_str("<?");
            out.push_str(target);
            if !data.is_empty() {
                out.push(' ');
                out.push_str(data);
            }
            out.push_str("?>");
        }
        XmlNode::CData(c) => write_cdata_safe(c, out),
        XmlNode::Text(t) => out.push_str(&escape_xml_text(t)),
        XmlNode::Element(el) => write_element_iterative(el, out),
    }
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
                        XmlNode::CData(c) => stack.push(SerializeFrame::CData(c)),
                        XmlNode::Comment(c) => stack.push(SerializeFrame::Comment(c)),
                        XmlNode::ProcessingInstruction { target, data } => {
                            stack.push(SerializeFrame::Pi(target, data))
                        }
                    }
                }
            }
            SerializeFrame::Text(t) => {
                out.push_str(&escape_xml_text(t));
            }
            SerializeFrame::CData(c) => {
                write_cdata_safe(c, out);
            }
            SerializeFrame::Comment(c) => {
                out.push_str("<!--");
                out.push_str(c);
                out.push_str("-->");
            }
            SerializeFrame::Pi(target, data) => {
                out.push_str("<?");
                out.push_str(target);
                if !data.is_empty() {
                    out.push(' ');
                    out.push_str(data);
                }
                out.push_str("?>");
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
    for node in &doc.prolog {
        write_trivia_node(node, &mut out);
    }
    write_element_iterative(&doc.root, &mut out);
    for node in &doc.epilog {
        write_trivia_node(node, &mut out);
    }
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
