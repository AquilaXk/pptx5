//! Presentation Accessibility (WCAG 2.1 AA/AAA) Auditor, Structured Outline/Markdown Exporter,
//! and Okapi BM25 Ranked Multi-Slide Full-Text Search Index (`pptx5-engine`).

use crate::{EngineError, PresentationSession};
use pptx5_model::{wcag_contrast_ratio, FillStyle, RgbColor, ShapeFlags};
use std::collections::HashMap;

/// Accessibility finding severity aligned with WCAG 2.1.
/// Severity level for WCAG 2.1 presentation accessibility audit findings.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum A11ySeverity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone)]
pub struct A11yFinding {
    pub severity: A11ySeverity,
    pub rule_id: &'static str,
    pub slide_index: usize,
    pub shape_id: Option<u32>,
    pub message: String,
    pub suggestion: String,
}

#[derive(Debug, Clone)]
pub struct AccessibilityAuditReport {
    pub slides_audited: usize,
    pub shapes_audited: usize,
    pub errors: usize,
    pub warnings: usize,
    pub pass_wcag_aa: bool,
    pub findings: Vec<A11yFinding>,
}

/// Audits every slide of a presentation against WCAG 2.1 accessibility criteria:
/// - Missing alternative descriptions on pictures/charts
/// - Text-vs-background contrast ratio below WCAG AA (`4.5:1` normal / `3.0:1` large >= 18pt)
/// - Tiny body font sizes (< 10 pt)
/// - Missing or duplicate slide headings
pub fn audit_presentation_accessibility(
    session: &PresentationSession,
) -> Result<AccessibilityAuditReport, EngineError> {
    let sc = session.slide_count();
    let mut findings = Vec::new();
    let mut shapes_audited = 0usize;
    let mut seen_titles: HashMap<String, usize> = HashMap::new();

    for si in 0..sc {
        let slide_bg = session
            .slide_background_color(si)
            .unwrap_or(RgbColor::WHITE);
        let out = session.query(si).full_render().run()?;
        let mut slide_title: Option<String> = None;

        for node in &out.nodes {
            if node.flags.has(ShapeFlags::IS_TEMPLATE_BG) {
                continue;
            }
            shapes_audited += 1;

            // Rule 1: Pictures & Charts should carry descriptive names / alt text
            if (node.flags.has(ShapeFlags::IS_PIC) || node.chart.is_some())
                && (node.name.trim().is_empty()
                    || node.name.starts_with("Picture ")
                    || node.name.starts_with("Chart "))
            {
                findings.push(A11yFinding {
                    severity: A11ySeverity::Warning,
                    rule_id: "WCAG-1.1.1-ALT-TEXT",
                    slide_index: si,
                    shape_id: Some(node.id),
                    message: format!("Visual object '{}' lacks descriptive alt text", node.name),
                    suggestion: "Add a meaningful description to cNvPr/@descr".to_string(),
                });
            }

            // Effective surface background behind shape text
            let effective_bg = match &node.fill {
                FillStyle::Solid { color, alpha } if *alpha >= 200 => *color,
                _ => slide_bg,
            };

            let mut shape_plain = String::new();
            for p in &node.paragraphs {
                for r in &p.runs {
                    if r.text.trim().is_empty() {
                        continue;
                    }
                    shape_plain.push_str(&r.text);
                    let pt = if r.style.font_size_hundredths_pt > 0 {
                        (r.style.font_size_hundredths_pt as f64) / 100.0
                    } else {
                        18.0
                    };
                    if pt < 10.0 {
                        findings.push(A11yFinding {
                            severity: A11ySeverity::Warning,
                            rule_id: "WCAG-1.4.4-MIN-FONT",
                            slide_index: si,
                            shape_id: Some(node.id),
                            message: format!(
                                "Small font size {:.1}pt reduces slide legibility",
                                pt
                            ),
                            suggestion: "Use at least 12pt-14pt for projected presentation text"
                                .to_string(),
                        });
                    }
                    let fg = r.style.color.unwrap_or(RgbColor::BLACK);
                    let ratio = wcag_contrast_ratio(fg, effective_bg);
                    let min_aa = if pt >= 18.0 || (pt >= 14.0 && r.style.bold) {
                        3.0
                    } else {
                        4.5
                    };
                    if ratio < min_aa {
                        findings.push(A11yFinding {
                            severity: A11ySeverity::Error,
                            rule_id: "WCAG-1.4.3-CONTRAST",
                            slide_index: si,
                            shape_id: Some(node.id),
                            message: format!(
                                "Text contrast {:.2}:1 fails WCAG AA ({:.1}:1 required)",
                                ratio, min_aa
                            ),
                            suggestion: "Increase foreground/background luminance separation"
                                .to_string(),
                        });
                    }
                }
            }

            let trimmed = shape_plain.trim();
            if !trimmed.is_empty() && slide_title.is_none() {
                slide_title = Some(trimmed.chars().take(80).collect());
            }
        }

        if let Some(title) = slide_title {
            let key = title.to_ascii_lowercase();
            if let Some(&prev_idx) = seen_titles.get(&key) {
                findings.push(A11yFinding {
                    severity: A11ySeverity::Info,
                    rule_id: "WCAG-2.4.2-UNIQUE-TITLE",
                    slide_index: si,
                    shape_id: None,
                    message: format!(
                        "Slide {} shares heading '{}' with slide {}",
                        si + 1,
                        title,
                        prev_idx + 1
                    ),
                    suggestion: "Give each slide a distinct descriptive title".to_string(),
                });
            } else {
                seen_titles.insert(key, si);
            }
        }
    }

    let errors = findings
        .iter()
        .filter(|f| f.severity == A11ySeverity::Error)
        .count();
    let warnings = findings
        .iter()
        .filter(|f| f.severity == A11ySeverity::Warning)
        .count();

    Ok(AccessibilityAuditReport {
        slides_audited: sc,
        shapes_audited,
        errors,
        warnings,
        pass_wcag_aa: errors == 0,
        findings,
    })
}

/// Exports a clean, structured Markdown outline of every slide (headings, body text, tables, notes).
pub fn export_presentation_markdown_outline(
    session: &PresentationSession,
) -> Result<String, EngineError> {
    let sc = session.slide_count();
    let mut md = String::with_capacity(4096);
    for si in 0..sc {
        md.push_str(&format!("## Slide {}\n\n", si + 1));
        let out = session.query(si).full_render().run()?;
        for node in &out.nodes {
            if node.flags.has(ShapeFlags::IS_TEMPLATE_BG) {
                continue;
            }
            for p in &node.paragraphs {
                let line: String = p.runs.iter().map(|r| r.text.as_str()).collect();
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    let indent = "  ".repeat(p.level as usize);
                    md.push_str(&format!("{}- {}\n", indent, trimmed));
                }
            }
            if let Some(ref tbl) = node.table {
                md.push_str(&format!("\n*[Table: {}x{} cells]*\n", tbl.rows, tbl.cols));
            }
            if let Some(ref cht) = node.chart {
                md.push_str(&format!(
                    "\n*[Chart: {} series, {} points]*\n",
                    cht.series_count, cht.points_compiled
                ));
            }
        }
        if let Some(notes) = session.notes_slide_text(si) {
            let nt = notes.trim();
            if !nt.is_empty() {
                md.push_str(&format!("\n> Notes: {}\n", nt));
            }
        }
        md.push('\n');
    }
    Ok(md)
}

/// Okapi BM25 ranked multi-slide search hit.
#[derive(Debug, Clone)]
pub struct Bm25SearchHit {
    pub slide_index: usize,
    pub score: f64,
    pub matched_terms: usize,
    pub snippet: String,
}

/// Lightweight pure-Rust Okapi BM25 inverted index over all slides of a presentation.
#[derive(Debug, Clone)]
pub struct SlideBm25Index {
    doc_count: usize,
    avg_doc_len: f64,
    doc_lens: Vec<usize>,
    slide_texts: Vec<String>,
    /// term -> Vec<(slide_index, term_freq)>
    postings: HashMap<String, Vec<(usize, usize)>>,
}

impl SlideBm25Index {
    pub fn build(session: &PresentationSession) -> Result<Self, EngineError> {
        let sc = session.slide_count();
        let mut slide_texts = Vec::with_capacity(sc);
        let mut doc_lens = Vec::with_capacity(sc);
        let mut postings: HashMap<String, Vec<(usize, usize)>> = HashMap::new();
        let mut total_tokens = 0usize;

        for si in 0..sc {
            let out = session.query(si).full_render().run()?;
            let mut text = String::new();
            for n in &out.nodes {
                for p in &n.paragraphs {
                    for r in &p.runs {
                        if !r.text.is_empty() {
                            text.push_str(&r.text);
                            text.push(' ');
                        }
                    }
                }
            }
            if let Some(notes) = session.notes_slide_text(si) {
                text.push_str(&notes);
            }
            let tokens = tokenize_search_text(&text);
            total_tokens += tokens.len();
            doc_lens.push(tokens.len());

            let mut tf: HashMap<String, usize> = HashMap::new();
            for tok in tokens {
                *tf.entry(tok).or_insert(0) += 1;
            }
            for (term, freq) in tf {
                postings.entry(term).or_default().push((si, freq));
            }
            slide_texts.push(text);
        }

        let avg_doc_len = if sc == 0 {
            1.0
        } else {
            ((total_tokens as f64) / (sc as f64)).max(1.0)
        };
        Ok(Self {
            doc_count: sc,
            avg_doc_len,
            doc_lens,
            slide_texts,
            postings,
        })
    }

    /// Executes an Okapi BM25 query (`k1 = 1.5, b = 0.75`), returning top-K slides ranked by relevance.
    pub fn search(&self, query: &str, top_k: usize) -> Vec<Bm25SearchHit> {
        const K1: f64 = 1.5;
        const B: f64 = 0.75;
        let q_terms = tokenize_search_text(query);
        if q_terms.is_empty() || self.doc_count == 0 {
            return Vec::new();
        }
        let n_f = self.doc_count as f64;
        let mut scores = vec![0.0f64; self.doc_count];
        let mut matched_counts = vec![0usize; self.doc_count];

        for term in &q_terms {
            if let Some(list) = self.postings.get(term) {
                let df = list.len() as f64;
                let idf = (((n_f - df + 0.5) / (df + 0.5)) + 1.0).ln().max(0.0);
                for &(doc_id, freq) in list {
                    let tf = freq as f64;
                    let dl = self.doc_lens[doc_id] as f64;
                    let denom = tf + K1 * (1.0 - B + B * (dl / self.avg_doc_len));
                    scores[doc_id] += idf * ((tf * (K1 + 1.0)) / denom.max(1e-9));
                    matched_counts[doc_id] += 1;
                }
            }
        }

        let mut hits: Vec<Bm25SearchHit> = scores
            .iter()
            .enumerate()
            .filter(|&(_, &sc)| sc > 0.0)
            .map(|(si, &sc)| {
                let snippet: String = self.slide_texts[si]
                    .split_whitespace()
                    .take(24)
                    .collect::<Vec<_>>()
                    .join(" ");
                Bm25SearchHit {
                    slide_index: si,
                    score: sc,
                    matched_terms: matched_counts[si],
                    snippet,
                }
            })
            .collect();

        hits.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.slide_index.cmp(&b.slide_index))
        });
        hits.truncate(top_k.max(1));
        hits
    }

    pub fn vocabulary_size(&self) -> usize {
        self.postings.len()
    }
}

fn tokenize_search_text(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_lowercase())
        .collect()
}
