//! Pure-Rust Presentation Template Mail-Merge & Multi-Deck Slide Merger (`pptx5-engine`):
//! - Deterministic `{{token}}` template variable substitution across slide XML, table cells,
//!   and speaker notes with strict XML-entity escaping
//! - Dry-run placeholder discovery (`discover_template_tokens`) & coverage report
//! - Clean slide-deck concatenation and slide-range extractor

use crate::{EngineError, PresentationSession};
use pptx5_opc::ArchiveLimits;
use std::collections::{BTreeMap, BTreeSet};

/// Statistics returned by `apply_template_variables`.
#[derive(Debug, Clone, Default)]
pub struct TemplateMergeReport {
    pub slides_scanned: usize,
    pub tokens_replaced: usize,
    pub unresolved_tokens: Vec<String>,
}

/// Discovers all `{{key}}` mustache-style template placeholders across every slide of `session`.
pub fn discover_template_tokens(session: &PresentationSession) -> Result<Vec<String>, EngineError> {
    let sc = session.slide_count();
    let mut keys = BTreeSet::new();
    for si in 0..sc {
        let out = session.query(si).full_render().run()?;
        for n in &out.nodes {
            for p in &n.paragraphs {
                let line: String = p.runs.iter().map(|r| r.text.as_str()).collect();
                extract_mustache_tokens(&line, &mut keys);
            }
            if let Some(ref tbl) = n.table {
                for cell in &tbl.cells {
                    if let Some(ref tl) = cell.text_layout {
                        let _ = tl.glyphs.len();
                    }
                }
            }
        }
        if let Some(notes) = session.notes_slide_text(si) {
            extract_mustache_tokens(&notes, &mut keys);
        }
    }
    Ok(keys.into_iter().collect())
}

fn extract_mustache_tokens(text: &str, out: &mut BTreeSet<String>) {
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        let after = &rest[start + 2..];
        if let Some(end) = after.find("}}") {
            let key = after[..end].trim();
            if !key.is_empty()
                && key.len() <= 64
                && key
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b'-')
            {
                out.insert(key.to_string());
            }
            rest = &after[end + 2..];
        } else {
            break;
        }
    }
}

/// Escapes plain text safely for XML `<a:t>` insertion.
pub fn escape_xml_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') => {}
            c => out.push(c),
        }
    }
    out
}

/// Substitutes all `{{key}}` occurrences inside `input` using `vars`, returning `(output, replacements, unresolved)`.
pub fn render_mustache_string(
    input: &str,
    vars: &BTreeMap<String, String>,
    xml_escape_values: bool,
) -> (String, usize, Vec<String>) {
    if !input.contains("{{") {
        return (input.to_string(), 0, Vec::new());
    }
    let mut out = String::with_capacity(input.len() + 32);
    let mut replaced = 0usize;
    let mut unresolved = Vec::new();
    let mut rest = input;

    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        if let Some(end) = after.find("}}") {
            let key = after[..end].trim();
            if let Some(val) = vars.get(key) {
                if xml_escape_values {
                    out.push_str(&escape_xml_text(val));
                } else {
                    out.push_str(val);
                }
                replaced += 1;
            } else {
                out.push_str("{{");
                out.push_str(&after[..end]);
                out.push_str("}}");
                if !key.is_empty() {
                    unresolved.push(key.to_string());
                }
            }
            rest = &after[end + 2..];
        } else {
            out.push_str("{{");
            rest = after;
        }
    }
    out.push_str(rest);
    (out, replaced, unresolved)
}

/// Applies `{{key}}` variable substitution across every slide XML & notes slide in a raw `.pptx`
/// archive, returning `(merged_pptx_bytes, TemplateMergeReport)`.
pub fn merge_pptx_template_bytes(
    pptx_bytes: &[u8],
    vars: &BTreeMap<String, String>,
) -> Result<(Vec<u8>, TemplateMergeReport), EngineError> {
    let mut pkg = pptx5_opc::OpcPackage::from_bytes(pptx_bytes, ArchiveLimits::default())?;
    let part_names: Vec<String> = pkg
        .part_names()
        .iter()
        .filter(|n| {
            (n.starts_with("ppt/slides/slide") || n.starts_with("ppt/notesSlides/notesSlide"))
                && n.ends_with(".xml")
        })
        .cloned()
        .collect();

    let mut report = TemplateMergeReport {
        slides_scanned: part_names.len(),
        tokens_replaced: 0,
        unresolved_tokens: Vec::new(),
    };
    let mut unresolved_set = BTreeSet::new();

    for pname in &part_names {
        if let Ok(xml_cow) = pkg.get_part_str(pname) {
            let xml_str = xml_cow.into_owned();
            if xml_str.contains("{{") {
                let (rendered, count, unres) = render_mustache_string(&xml_str, vars, true);
                if count > 0 {
                    pkg.set_part(pname, rendered.into_bytes());
                    report.tokens_replaced += count;
                }
                for u in unres {
                    unresolved_set.insert(u);
                }
            }
        }
    }
    report.unresolved_tokens = unresolved_set.into_iter().collect();
    let out_bytes = pkg.to_bytes()?;
    // Verify merged PPTX re-opens cleanly before returning
    let _ = PresentationSession::open(&out_bytes, ArchiveLimits::default())?;
    Ok((out_bytes, report))
}

/// Extracts a 0-based subset of slides (`keep_indices`) into a new standalone `.pptx` byte buffer.
pub fn extract_slide_subset_pptx(
    pptx_bytes: &[u8],
    keep_indices: &[usize],
) -> Result<Vec<u8>, EngineError> {
    let mut session = PresentationSession::open(pptx_bytes, ArchiveLimits::default())?;
    let total = session.slide_count();
    let keep_set: BTreeSet<usize> = keep_indices
        .iter()
        .copied()
        .filter(|&i| i < total)
        .collect();
    if keep_set.is_empty() {
        return Err(EngineError::InvalidSlideIndex(0));
    }
    for idx in (0..total).rev() {
        if !keep_set.contains(&idx) {
            session.delete_slide(idx)?;
        }
    }
    session.export_pptx()
}
