//! Presentation Storyboard, Timing Budget Estimator & Link/Media Asset Auditor (`pptx5-engine`):
//! - Per-slide speaking duration estimator (slide text + notes WPM + transition/animation time)
//! - Hyperlink safety & reachability inventory (categorizes external HTTPS, internal jumps, blocked schemes)
//! - Structured JSON presenter telemetry serializer (zero external serde dependency)

use crate::{EngineError, PresentationSession};
use pptx5_layout::sanitize_hyperlink_url;
use pptx5_model::ShapeFlags;

/// Per-slide storyboard summary entry.
#[derive(Debug, Clone)]
pub struct SlideStoryboardEntry {
    pub slide_index: usize,
    pub word_count: usize,
    pub notes_word_count: usize,
    pub shape_count: usize,
    pub has_table: bool,
    pub has_chart: bool,
    pub has_picture: bool,
    pub estimated_duration_sec: f64,
    pub heading_preview: String,
}

/// Complete presentation storyboard and timing budget report.
#[derive(Debug, Clone)]
pub struct PresentationStoryboard {
    pub slide_count: usize,
    pub total_words: usize,
    pub total_notes_words: usize,
    pub total_estimated_sec: f64,
    pub speaking_wpm: f64,
    pub slides: Vec<SlideStoryboardEntry>,
}

impl PresentationStoryboard {
    /// Serializes the storyboard into deterministic JSON without external serialization crates.
    pub fn to_json(&self) -> String {
        let mut s = format!(
            "{{\"slide_count\":{},\"total_words\":{},\"total_notes_words\":{},\"total_estimated_sec\":{:.1},\"speaking_wpm\":{:.1},\"slides\":[",
            self.slide_count,
            self.total_words,
            self.total_notes_words,
            self.total_estimated_sec,
            self.speaking_wpm
        );
        for (i, sl) in self.slides.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"slide_index\":{},\"words\":{},\"notes_words\":{},\"shapes\":{},\"has_table\":{},\"has_chart\":{},\"has_picture\":{},\"estimated_sec\":{:.1},\"heading\":\"{}\"}}",
                sl.slide_index,
                sl.word_count,
                sl.notes_word_count,
                sl.shape_count,
                sl.has_table,
                sl.has_chart,
                sl.has_picture,
                sl.estimated_duration_sec,
                escape_json_str(&sl.heading_preview)
            ));
        }
        s.push_str("]}");
        s
    }
}

/// Computes a full storyboard and timing budget estimate across all slides at `speaking_wpm`.
pub fn build_presentation_storyboard(
    session: &PresentationSession,
    speaking_wpm: f64,
) -> Result<PresentationStoryboard, EngineError> {
    let wpm = speaking_wpm.clamp(60.0, 260.0);
    let sc = session.slide_count();
    let mut slides = Vec::with_capacity(sc);
    let mut total_words = 0usize;
    let mut total_notes = 0usize;
    let mut total_sec = 0.0f64;

    for si in 0..sc {
        let out = session.query(si).full_render().run()?;
        let mut words = 0usize;
        let mut has_table = false;
        let mut has_chart = false;
        let mut has_picture = false;
        let mut heading = String::new();

        for n in &out.nodes {
            if n.flags.has(ShapeFlags::IS_TEMPLATE_BG) {
                continue;
            }
            if n.table.is_some() {
                has_table = true;
            }
            if n.chart.is_some() {
                has_chart = true;
            }
            if n.flags.has(ShapeFlags::IS_PIC) {
                has_picture = true;
            }
            for p in &n.paragraphs {
                let line: String = p.runs.iter().map(|r| r.text.as_str()).collect();
                let wc = line.split_whitespace().count();
                words += wc;
                if heading.is_empty() && wc > 0 {
                    heading = line.trim().chars().take(64).collect();
                }
            }
        }

        let notes_wc = session
            .notes_slide_text(si)
            .map(|t| t.split_whitespace().count())
            .unwrap_or(0);
        let spoken_words = if notes_wc > 0 { notes_wc } else { words };
        // Base reading time + visual comprehension allowance for charts/tables
        let mut sec = ((spoken_words as f64) / wpm) * 60.0 + 4.0;
        if has_chart {
            sec += 12.0;
        }
        if has_table {
            sec += 10.0;
        }

        total_words += words;
        total_notes += notes_wc;
        total_sec += sec;
        slides.push(SlideStoryboardEntry {
            slide_index: si,
            word_count: words,
            notes_word_count: notes_wc,
            shape_count: out.nodes.len(),
            has_table,
            has_chart,
            has_picture,
            estimated_duration_sec: sec,
            heading_preview: heading,
        });
    }

    Ok(PresentationStoryboard {
        slide_count: sc,
        total_words,
        total_notes_words: total_notes,
        total_estimated_sec: total_sec,
        speaking_wpm: wpm,
        slides,
    })
}

/// Categorized hyperlink record produced by `audit_presentation_hyperlinks`.
#[derive(Debug, Clone)]
pub struct HyperlinkAuditRecord {
    pub slide_index: usize,
    pub shape_id: u32,
    pub raw_target: String,
    pub sanitized_url: Option<String>,
    pub blocked_as_unsafe: bool,
}

/// Extracts and validates every hyperlink across all slides using fail-closed XSS/scheme sanitization.
pub fn audit_presentation_hyperlinks(
    session: &PresentationSession,
) -> Result<Vec<HyperlinkAuditRecord>, EngineError> {
    let sc = session.slide_count();
    let mut records = Vec::new();
    for si in 0..sc {
        let out = session.query(si).full_render().run()?;
        for n in &out.nodes {
            for p in &n.paragraphs {
                for r in &p.runs {
                    if let Some(ref raw_url) = r.style.hyperlink_rel_id {
                        let san = sanitize_hyperlink_url(raw_url);
                        let blocked = san.is_none() && raw_url.contains(':');
                        records.push(HyperlinkAuditRecord {
                            slide_index: si,
                            shape_id: n.id,
                            raw_target: raw_url.clone(),
                            sanitized_url: san.map(|s| s.to_string()),
                            blocked_as_unsafe: blocked,
                        });
                    }
                }
            }
        }
    }
    Ok(records)
}

fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}
