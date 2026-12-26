//! Open-time policy for relationships that point outside the package.
//!
//! ECMA-376 Part 2 §9.3 lets a relationship carry `TargetMode="External"` with an arbitrary URI.
//! Hosts that follow such targets (linked pictures, linked media, OLE links, hyperlinks) can be
//! steered at local files, network shares (credential leaks through UNC/SMB), or script schemes.
//! This module classifies every external target and applies an [`ExternalRelationshipPolicy`]
//! while a package is opened, so a host never sees a risky target unless it explicitly allows it.

use std::fmt;

/// Upper bound on relationships inspected per `.rels` part (fail-closed beyond this).
pub const MAX_RELATIONSHIPS_PER_PART: usize = 65_536;

/// Inert replacement written into quarantined relationship targets.
pub const QUARANTINED_TARGET: &str = "about:blank";

/// What to do with an external relationship whose target is not a web, mail, or fragment URI.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExternalRelationshipPolicy {
    /// Fail the open with [`crate::OpcError::UnsafeExternalRelationship`].
    Reject,
    /// Rewrite the target to [`QUARANTINED_TARGET`] and record it (default).
    #[default]
    Quarantine,
    /// Keep every target untouched (the host takes responsibility for following links).
    Allow,
}

/// Classification of a relationship target URI.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalTargetKind {
    /// `http:` or `https:`.
    Web,
    /// `mailto:`.
    Mail,
    /// Same-document fragment (`#name`) or the inert quarantine marker.
    Inert,
    /// `file:` URI, drive-letter path, absolute path, or a relative path next to the document.
    LocalFile,
    /// `smb:`/`cifs:`/`nfs:` URI, UNC path (`\\host\share`), or network-path reference (`//host`).
    NetworkShare,
    /// `javascript:`, `vbscript:`, `data:`, and similar active-content schemes.
    Script,
    /// Any other URI scheme.
    OtherScheme,
}

impl ExternalTargetKind {
    /// Returns `true` when a host may keep the target under the default policy.
    #[must_use]
    pub const fn is_safe(self) -> bool {
        matches!(self, Self::Web | Self::Mail | Self::Inert)
    }
}

/// One relationship rewritten by [`ExternalRelationshipPolicy::Quarantine`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuarantinedRelationship {
    /// `.rels` part holding the relationship.
    pub rels_part: String,
    /// Relationship `Id`.
    pub id: String,
    /// Relationship `Type` URI.
    pub rel_type: String,
    /// Original (entity-decoded) target that was removed.
    pub original_target: String,
    /// Why the target was considered risky.
    pub kind: ExternalTargetKind,
}

impl fmt::Display for QuarantinedRelationship {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}#{} ({:?}) -> {}",
            self.rels_part, self.id, self.kind, self.original_target
        )
    }
}

/// Classifies a (decoded) relationship target the way URL parsers interpret it: leading and
/// trailing C0/space characters are stripped and embedded tab/CR/LF are ignored.
#[must_use]
pub fn classify_external_target(target: &str) -> ExternalTargetKind {
    let cleaned: String = target
        .trim_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\r' | '\n'))
        .collect();
    if cleaned.eq_ignore_ascii_case(QUARANTINED_TARGET) || cleaned.starts_with('#') {
        return ExternalTargetKind::Inert;
    }
    if cleaned.starts_with("\\\\") || cleaned.starts_with("//") || cleaned.starts_with("/\\") {
        return ExternalTargetKind::NetworkShare;
    }
    if cleaned.is_empty() || cleaned.starts_with('/') || cleaned.starts_with('\\') {
        return ExternalTargetKind::LocalFile;
    }
    let Some(scheme) = uri_scheme(&cleaned) else {
        // No scheme: a path relative to the document location.
        return ExternalTargetKind::LocalFile;
    };
    if scheme.len() == 1 {
        // `C:\...` or `C:/...` drive-letter path.
        return ExternalTargetKind::LocalFile;
    }
    match scheme.as_str() {
        "http" | "https" => ExternalTargetKind::Web,
        "mailto" => ExternalTargetKind::Mail,
        "file" => ExternalTargetKind::LocalFile,
        "smb" | "cifs" | "nfs" | "afp" | "webdav" | "dav" => ExternalTargetKind::NetworkShare,
        "javascript" | "vbscript" | "data" | "jar" => ExternalTargetKind::Script,
        _ if scheme.starts_with("ms-") => ExternalTargetKind::Script,
        _ => ExternalTargetKind::OtherScheme,
    }
}

/// Lower-cased RFC 3986 scheme (`ALPHA *( ALPHA / DIGIT / "+" / "-" / "." )`) if present.
fn uri_scheme(uri: &str) -> Option<String> {
    let colon = uri.find(':')?;
    let scheme = &uri[..colon];
    let mut chars = scheme.chars();
    let first = chars.next()?;
    if !first.is_ascii_alphabetic() {
        return None;
    }
    if chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')) {
        Some(scheme.to_ascii_lowercase())
    } else {
        None
    }
}

/// Attribute value span inside a `.rels` document (byte offsets of the raw, still-escaped value).
#[derive(Debug, Clone, Copy)]
struct ValueSpan {
    start: usize,
    end: usize,
}

/// A `<Relationship>` element located by [`scan_relationships`].
#[derive(Debug, Clone)]
pub(crate) struct ScannedRelationship {
    pub id: String,
    pub rel_type: String,
    pub target: String,
    pub external: bool,
    target_span: Option<ValueSpan>,
}

/// Scans `<Relationship>` start tags of a `.rels` part. Comments, processing instructions, and
/// CDATA are skipped so that hidden markup cannot desynchronize the scan.
pub(crate) fn scan_relationships(xml: &str) -> Result<Vec<ScannedRelationship>, &'static str> {
    let bytes = xml.as_bytes();
    let mut out = Vec::new();
    let mut pos = 0usize;
    while let Some(rel) = bytes[pos..].iter().position(|&b| b == b'<') {
        let lt = pos + rel;
        let rest = &xml[lt..];
        if let Some(body) = rest.strip_prefix("<!--") {
            pos = lt + 4 + find_or_eof(body, "-->")? + 3;
            continue;
        }
        if let Some(body) = rest.strip_prefix("<![CDATA[") {
            pos = lt + 9 + find_or_eof(body, "]]>")? + 3;
            continue;
        }
        if rest.starts_with("<?") || rest.starts_with("<!") || rest.starts_with("</") {
            pos = lt + find_or_eof(rest, ">")? + 1;
            continue;
        }
        let name_start = lt + 1;
        let name_end = name_start
            + bytes[name_start..]
                .iter()
                .position(|&b| b.is_ascii_whitespace() || b == b'>' || b == b'/')
                .unwrap_or(bytes.len() - name_start);
        let name = &xml[name_start..name_end];
        let local = name.rsplit(':').next().unwrap_or(name);
        let (attrs, tag_end) = parse_attributes(xml, name_end)?;
        pos = tag_end;
        if local != "Relationship" {
            continue;
        }
        if out.len() >= MAX_RELATIONSHIPS_PER_PART {
            return Err("relationship count exceeds per-part limit");
        }
        let mut rel = ScannedRelationship {
            id: String::new(),
            rel_type: String::new(),
            target: String::new(),
            external: false,
            target_span: None,
        };
        for (key, span) in attrs {
            let value = decode_xml_entities(&xml[span.start..span.end])?;
            match key {
                "Id" => rel.id = value,
                "Type" => rel.rel_type = value,
                "Target" => {
                    rel.target = value;
                    rel.target_span = Some(span);
                }
                "TargetMode" => rel.external = value.trim() == "External",
                _ => {}
            }
        }
        out.push(rel);
    }
    Ok(out)
}

fn find_or_eof(hay: &str, needle: &str) -> Result<usize, &'static str> {
    hay.find(needle)
        .ok_or("unterminated markup in relationships part")
}

/// Attributes of one start tag plus the byte offset just past its closing `>`.
type ParsedTag<'a> = (Vec<(&'a str, ValueSpan)>, usize);

/// Parses attributes from `pos` (just after the element name) up to the closing `>`.
fn parse_attributes(xml: &str, mut pos: usize) -> Result<ParsedTag<'_>, &'static str> {
    let bytes = xml.as_bytes();
    let mut attrs = Vec::new();
    loop {
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        match bytes.get(pos) {
            None => return Err("unterminated relationship start tag"),
            Some(b'>') => return Ok((attrs, pos + 1)),
            Some(b'/') => {
                if bytes.get(pos + 1) == Some(&b'>') {
                    return Ok((attrs, pos + 2));
                }
                return Err("stray '/' inside relationship start tag");
            }
            Some(_) => {}
        }
        let key_start = pos;
        while pos < bytes.len()
            && !bytes[pos].is_ascii_whitespace()
            && !matches!(bytes[pos], b'=' | b'>' | b'/')
        {
            pos += 1;
        }
        let key = &xml[key_start..pos];
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if bytes.get(pos) != Some(&b'=') || key.is_empty() {
            return Err("malformed attribute in relationships part");
        }
        pos += 1;
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        let quote = match bytes.get(pos) {
            Some(&q @ (b'"' | b'\'')) => q,
            _ => return Err("unquoted attribute value in relationships part"),
        };
        let start = pos + 1;
        let len = bytes[start..]
            .iter()
            .position(|&b| b == quote)
            .ok_or("unterminated attribute value in relationships part")?;
        let end = start + len;
        if bytes[start..end].contains(&b'<') {
            return Err("'<' inside attribute value in relationships part");
        }
        attrs.push((key, ValueSpan { start, end }));
        pos = end + 1;
    }
}

/// Decodes the five predefined XML entities and numeric character references.
fn decode_xml_entities(raw: &str) -> Result<String, &'static str> {
    if !raw.contains('&') {
        return Ok(raw.to_string());
    }
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let tail = &rest[amp + 1..];
        let semi = tail.find(';').ok_or("unterminated entity reference")?;
        let entity = &tail[..semi];
        let ch = match entity {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => {
                let code = if let Some(hex) = entity
                    .strip_prefix("#x")
                    .or_else(|| entity.strip_prefix("#X"))
                {
                    u32::from_str_radix(hex, 16).map_err(|_| "bad hex character reference")?
                } else if let Some(dec) = entity.strip_prefix('#') {
                    dec.parse::<u32>()
                        .map_err(|_| "bad decimal character reference")?
                } else {
                    return Err("undefined entity in relationships part");
                };
                char::from_u32(code).ok_or("invalid character reference")?
            }
        };
        out.push(ch);
        rest = &tail[semi + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Outcome of applying the policy to one `.rels` part.
pub(crate) struct RelsPolicyOutcome {
    /// Rewritten XML when at least one target was quarantined.
    pub rewritten: Option<String>,
    pub quarantined: Vec<QuarantinedRelationship>,
}

/// Returns `true` when a relationship must be checked: it is external, or its target is an
/// absolute URI / network path that some consumers would follow regardless of `TargetMode`.
fn needs_check(rel: &ScannedRelationship) -> bool {
    if rel.external {
        return true;
    }
    let t = rel.target.trim_start();
    t.starts_with("\\\\") || t.starts_with("//") || uri_scheme(t).is_some_and(|s| s.len() > 1)
}

/// Applies `policy` to the relationships of `rels_part`.
pub(crate) fn apply_policy_to_rels(
    rels_part: &str,
    xml: &str,
    policy: ExternalRelationshipPolicy,
) -> Result<RelsPolicyOutcome, crate::OpcError> {
    let mut outcome = RelsPolicyOutcome {
        rewritten: None,
        quarantined: Vec::new(),
    };
    if policy == ExternalRelationshipPolicy::Allow {
        return Ok(outcome);
    }
    let rels = scan_relationships(xml).map_err(crate::OpcError::MalformedZip)?;
    let mut spans: Vec<ValueSpan> = Vec::new();
    for rel in rels {
        if !needs_check(&rel) {
            continue;
        }
        let kind = classify_external_target(&rel.target);
        if kind.is_safe() {
            continue;
        }
        if policy == ExternalRelationshipPolicy::Reject {
            return Err(crate::OpcError::UnsafeExternalRelationship(format!(
                "{}#{}",
                rels_part, rel.id
            )));
        }
        if let Some(span) = rel.target_span {
            spans.push(span);
        }
        outcome.quarantined.push(QuarantinedRelationship {
            rels_part: rels_part.to_string(),
            id: rel.id,
            rel_type: rel.rel_type,
            original_target: rel.target,
            kind,
        });
    }
    if !spans.is_empty() {
        let mut rewritten = String::with_capacity(xml.len());
        let mut cursor = 0usize;
        for span in spans {
            rewritten.push_str(&xml[cursor..span.start]);
            rewritten.push_str(QUARANTINED_TARGET);
            cursor = span.end;
        }
        rewritten.push_str(&xml[cursor..]);
        outcome.rewritten = Some(rewritten);
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_schemes_and_paths() {
        use ExternalTargetKind as K;
        let cases = [
            ("https://example.com/a.png", K::Web),
            ("HTTP://example.com", K::Web),
            ("mailto:a@example.com", K::Mail),
            ("#slide3", K::Inert),
            ("about:blank", K::Inert),
            ("file:///etc/passwd", K::LocalFile),
            ("FILE://host/share/x", K::LocalFile),
            ("C:\\Users\\x\\a.png", K::LocalFile),
            ("c:/x.png", K::LocalFile),
            ("../movie.mp4", K::LocalFile),
            ("movie.mp4", K::LocalFile),
            ("/etc/hosts", K::LocalFile),
            ("\\\\attacker\\share\\a.png", K::NetworkShare),
            ("//attacker/share", K::NetworkShare),
            ("smb://attacker/share", K::NetworkShare),
            ("javascript:alert(1)", K::Script),
            ("data:text/html,x", K::Script),
            ("ms-msdt:/id", K::Script),
            ("ftp://example.com/x", K::OtherScheme),
            ("  \tfi\nle:///x", K::LocalFile),
            ("", K::LocalFile),
        ];
        for (target, want) in cases {
            assert_eq!(classify_external_target(target), want, "{target:?}");
        }
    }

    #[test]
    fn scanner_handles_quotes_entities_and_comments() {
        let xml = "<?xml version='1.0'?><Relationships xmlns='x'>\
            <!-- <Relationship Id='c' Target='https://ok' TargetMode='External'/> -->\
            <Relationship Id = 'rId1' Type='t/image' Target='fil&#101;:///x' TargetMode='External'/>\
            <pr:Relationship Id=\"rId2\" Type=\"t\" Target=\"&#x5C;&#x5C;h\\s\" TargetMode=\"External\"></pr:Relationship>\
            </Relationships>";
        let rels = scan_relationships(xml).expect("scan");
        assert_eq!(rels.len(), 2);
        assert_eq!(rels[0].target, "file:///x");
        assert!(rels[0].external);
        assert_eq!(rels[1].target, "\\\\h\\s");
    }

    #[test]
    fn quarantine_rewrites_only_unsafe_targets() {
        let xml = "<Relationships>\
            <Relationship Id=\"rId1\" Type=\"t/hyperlink\" Target=\"https://example.com\" TargetMode=\"External\"/>\
            <Relationship Id=\"rId2\" Type=\"t/image\" Target=\"\\\\evil\\x.png\" TargetMode=\"External\"/>\
            <Relationship Id=\"rId3\" Type=\"t/slide\" Target=\"slides/slide1.xml\"/>\
            </Relationships>";
        let out = apply_policy_to_rels("ppt/_rels/presentation.xml.rels", xml, Default::default())
            .expect("apply");
        assert_eq!(out.quarantined.len(), 1);
        assert_eq!(out.quarantined[0].id, "rId2");
        assert_eq!(out.quarantined[0].kind, ExternalTargetKind::NetworkShare);
        let rewritten = out.rewritten.expect("rewritten");
        assert!(rewritten.contains("Target=\"about:blank\""));
        assert!(rewritten.contains("Target=\"https://example.com\""));
        assert!(rewritten.contains("Target=\"slides/slide1.xml\""));
        // Idempotent: a second pass finds nothing to do.
        let again = apply_policy_to_rels("p", &rewritten, Default::default()).expect("again");
        assert!(again.quarantined.is_empty() && again.rewritten.is_none());
    }

    #[test]
    fn reject_policy_fails_closed_and_allow_keeps_everything() {
        let xml = "<Relationships><Relationship Id=\"r\" Type=\"t\" Target=\"smb://h/s\" TargetMode=\"External\"/></Relationships>";
        assert!(matches!(
            apply_policy_to_rels("p", xml, ExternalRelationshipPolicy::Reject),
            Err(crate::OpcError::UnsafeExternalRelationship(_))
        ));
        let allowed =
            apply_policy_to_rels("p", xml, ExternalRelationshipPolicy::Allow).expect("allow");
        assert!(allowed.quarantined.is_empty() && allowed.rewritten.is_none());
    }

    #[test]
    fn internal_relationship_with_absolute_uri_is_checked() {
        let xml = "<Relationships><Relationship Id=\"r\" Type=\"t\" Target=\"file:///etc/passwd\"/></Relationships>";
        let out = apply_policy_to_rels("p", xml, Default::default()).expect("apply");
        assert_eq!(out.quarantined.len(), 1);
    }

    #[test]
    fn malformed_rels_fail_closed() {
        for bad in [
            "<Relationships><Relationship Id=\"r\" Target=\"x",
            "<Relationships><Relationship Id=r Target=\"x\"/>",
            "<Relationships><Relationship Target=\"&bogus;\"/>",
            "<Relationships><!-- never closed",
        ] {
            assert!(scan_relationships(bad).is_err(), "{bad:?}");
        }
    }
}
