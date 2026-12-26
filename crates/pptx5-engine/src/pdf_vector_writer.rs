#![forbid(unsafe_code)]
//! Unified Pure-Rust ISO 32000-1 (`%PDF-1.7`) Vector & Searchable-Text PDF Writer (`pptx5-engine`).
//!
//! Consolidates all PDF export paths into a single deterministic emitter supporting:
//! - Direct `PathArena` cubic/quadratic Bezier vector paths (`m`, `l`, `c`, `h`, `f`, `S`, `B`)
//!   with 3D `SubpathShade` lighting and ECMA-376 dashed strokes (`[] 0 d`)
//! - Deduplicated `/ExtGState` alpha opacity slots (`/ca`, `/CA`)
//! - `FlateDecode` RGB `/XObject /Image` + alpha `/SMask` streams for pictures, backgrounds,
//!   table cell fills, and picture bullets
//! - Full tables (`CompiledTable`), charts (`CompiledChart`), and vector glyph outlines
//! - Real searchable & selectable Unicode text layer (`3 Tr` invisible text overlay aligned to
//!   each `SvgTextSpan` baseline) backed by a `/Type0` `Identity-H` CIDFont and chunked
//!   `/ToUnicode` CMap (`beginbfchar` UTF-16BE mappings) for ASCII, CJK, Arabic, Indic, and symbols.

use crate::ttf_subset::{build_truetype_subset, SubsetTtfResult};
use pptx5_geom::{ArenaPathRef, CmdOpcode, PathArena, SubpathShade, SubpathSpan};
use pptx5_layout::{CompiledTextLayout, DecorationKind, FontRegistry};
use pptx5_model::{Affine2D, DashPreset, Emu, FillStyle, PackedRgba, RgbColor, StrokeStyle};
use pptx5_opc::{zlib_compress, zlib_decompress};
use pptx5_query::{ChartPrimitive, CompiledChart, CompiledSceneNode, CompiledTable};
use pptx5_raster::DecodedImage;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

const EMU_PER_PT_F64: f64 = 12_700.0;
const LETTER_W_PT: f64 = 612.0;
const LETTER_H_PT: f64 = 792.0;

#[inline]
fn emu_to_pt(v: f64) -> f64 {
    v / EMU_PER_PT_F64
}

/// Color rendering mode for PDF export.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PdfColorMode {
    /// Full RGB color (default).
    #[default]
    Color,
    /// ITU-R BT.601 luminance grayscale for all vectors, text, and images.
    Grayscale,
    /// High-contrast pure black-and-white thresholding for all vectors, text, and images.
    PureBlackAndWhite,
}

impl PdfColorMode {
    #[inline]
    pub(crate) fn map_rgb_u8(self, r: u8, g: u8, b: u8) -> (u8, u8, u8) {
        match self {
            Self::Color => (r, g, b),
            Self::Grayscale => {
                let l = (((r as u32) * 77 + (g as u32) * 150 + (b as u32) * 29) >> 8) as u8;
                (l, l, l)
            }
            Self::PureBlackAndWhite => {
                let l = ((r as u32) * 77 + (g as u32) * 150 + (b as u32) * 29) >> 8;
                if l >= 160 {
                    (255, 255, 255)
                } else {
                    (0, 0, 0)
                }
            }
        }
    }

    #[inline]
    pub(crate) fn map_rgb_color(self, c: RgbColor) -> (f64, f64, f64) {
        let (r, g, b) = self.map_rgb_u8(c.r, c.g, c.b);
        ((r as f64) / 255.0, (g as f64) / 255.0, (b as f64) / 255.0)
    }

    #[inline]
    pub(crate) fn map_rgb_f64(self, rgb: (f64, f64, f64)) -> (f64, f64, f64) {
        if self == Self::Color {
            return rgb;
        }
        let r = (rgb.0.clamp(0.0, 1.0) * 255.0).round() as u8;
        let g = (rgb.1.clamp(0.0, 1.0) * 255.0).round() as u8;
        let b = (rgb.2.clamp(0.0, 1.0) * 255.0).round() as u8;
        let (mr, mg, mb) = self.map_rgb_u8(r, g, b);
        (
            (mr as f64) / 255.0,
            (mg as f64) / 255.0,
            (mb as f64) / 255.0,
        )
    }
}

/// Supported slide counts per portrait page for handout PDF export.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PdfHandoutCount {
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
    #[default]
    Six = 6,
    Nine = 9,
}

impl PdfHandoutCount {
    /// Converts a raw slide-per-page integer (`1`, `2`, `3`, `4`, `6`, or `9`) into a handout count.
    #[must_use]
    pub const fn from_u8(n: u8) -> Option<Self> {
        match n {
            1 => Some(Self::One),
            2 => Some(Self::Two),
            3 => Some(Self::Three),
            4 => Some(Self::Four),
            6 => Some(Self::Six),
            9 => Some(Self::Nine),
            _ => None,
        }
    }

    /// Returns the numeric slide count per handout page.
    #[must_use]
    pub const fn as_u8(self) -> u8 {
        self as u8
    }
}

/// Page layout mode for PDF export.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PdfLayoutMode {
    /// One full-bleed slide per PDF page (default).
    #[default]
    Slides,
    /// Portrait notes pages with a scaled slide preview above wrapped speaker notes.
    NotesPages,
    /// Portrait handout grid placing 1, 2, 3 (with ruled note lines), 4, 6, or 9 slides per page.
    Handouts {
        slides_per_page: PdfHandoutCount,
        frame_slides: bool,
    },
}

/// Glyph emission strategy for PDF text.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PdfFontEmbeddingMode {
    /// Emit vector Bezier glyph outlines plus a `3 Tr` searchable Unicode text overlay (default).
    #[default]
    OutlinedPaths,
    /// Embed TrueType font subsets (`/FontFile2` + `/CIDFontType2` + `/ToUnicode`) for visible
    /// selectable text, falling back to vector outlines only for non-TrueType or missing faces.
    TrueTypeSubset,
}

/// Options for pure-Rust PDF 1.7 vector slide export.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct PdfVectorExportOptions {
    pub title: String,
    pub author: String,
    pub compress_streams: bool,
    pub color_mode: PdfColorMode,
    pub layout_mode: PdfLayoutMode,
    pub font_embedding: PdfFontEmbeddingMode,
}

impl Default for PdfVectorExportOptions {
    fn default() -> Self {
        Self {
            title: "pptx5 Presentation".to_string(),
            author: "pptx5".to_string(),
            compress_streams: true,
            color_mode: PdfColorMode::Color,
            layout_mode: PdfLayoutMode::Slides,
            font_embedding: PdfFontEmbeddingMode::OutlinedPaths,
        }
    }
}

impl PdfVectorExportOptions {
    /// Sets the PDF document title metadata string.
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// Sets the PDF document author metadata string.
    pub fn with_author(mut self, author: impl Into<String>) -> Self {
        self.author = author.into();
        self
    }

    /// Controls whether page content streams are compressed with FlateDecode.
    pub fn with_compress_streams(mut self, yes: bool) -> Self {
        self.compress_streams = yes;
        self
    }

    /// Sets the PDF color rendering mode (color, grayscale, or pure black-and-white).
    pub fn with_color_mode(mut self, mode: PdfColorMode) -> Self {
        self.color_mode = mode;
        self
    }

    /// Sets the PDF page layout mode (slides, notes pages, or N-up handouts).
    pub fn with_layout_mode(mut self, mode: PdfLayoutMode) -> Self {
        self.layout_mode = mode;
        self
    }

    /// Sets the glyph emission strategy (vector outlines vs embedded TrueType subsets).
    pub fn with_font_embedding(mut self, mode: PdfFontEmbeddingMode) -> Self {
        self.font_embedding = mode;
        self
    }
}

/// Internal per-slide payload consumed by the unified PDF writer.
pub(crate) struct PdfSlidePayload<'a> {
    pub bg_color: RgbColor,
    pub bg_fill: FillStyle,
    pub nodes: &'a [CompiledSceneNode],
    pub arena: &'a PathArena,
    pub media: &'a HashMap<String, DecodedImage>,
    pub notes: Option<&'a str>,
}

/// Manages deduplicated `/ExtGState` alpha opacity slots for a PDF page stream.
#[derive(Debug, Default)]
struct PdfAlphaRegistry {
    slots: BTreeMap<u8, String>,
}

impl PdfAlphaRegistry {
    fn ensure_alpha(&mut self, alpha: u8) -> &str {
        let next_idx = self.slots.len() + 1;
        self.slots
            .entry(alpha)
            .or_insert_with(|| format!("GS{}", next_idx))
    }
}

/// Deduplicated FlateDecode RGB + optional SMask image resource table.
struct PdfImageResource {
    pdf_name: String,
    width: u32,
    height: u32,
    rgb_deflated: Vec<u8>,
    alpha_deflated: Option<Vec<u8>>,
}

/// Deterministic Unicode-to-CID registry backing the `/Type0` `Identity-H` `/ToUnicode` CMap.
#[derive(Debug, Default)]
struct PdfUnicodeRegistry {
    char_to_cid: BTreeMap<char, u16>,
    cid_to_char: Vec<char>,
}

impl PdfUnicodeRegistry {
    fn encode_hex_string(&mut self, text: &str) -> String {
        let mut hex = String::with_capacity(text.len() * 4);
        for ch in text.chars() {
            if ch == '\r' || ch == '\n' {
                continue;
            }
            let cid = match self.char_to_cid.get(&ch) {
                Some(&c) => c,
                None => {
                    if self.cid_to_char.len() >= 65_530 {
                        continue;
                    }
                    let next = (self.cid_to_char.len() as u16) + 1;
                    self.char_to_cid.insert(ch, next);
                    self.cid_to_char.push(ch);
                    next
                }
            };
            let _ = write!(hex, "{:04X}", cid);
        }
        hex
    }

    fn is_empty(&self) -> bool {
        self.cid_to_char.is_empty()
    }

    /// Generates an ISO 32000-1 compliant `/ToUnicode` CMap stream mapping every emitted
    /// 16-bit CID to its exact UTF-16BE Unicode scalar sequence (supporting BMP & astral planes).
    fn build_tounicode_cmap(&self) -> Vec<u8> {
        let mut s = String::with_capacity(512 + self.cid_to_char.len() * 24);
        s.push_str("/CIDInit /ProcSet findresource begin\n");
        s.push_str("12 dict begin\n");
        s.push_str("begincmap\n");
        s.push_str("/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n");
        s.push_str("/CMapName /Adobe-Identity-UCS def\n");
        s.push_str("/CMapType 2 def\n");
        s.push_str("1 begincodespacerange\n");
        s.push_str("<0000> <FFFF>\n");
        s.push_str("endcodespacerange\n");

        // Adobe CMap specification restricts each beginbfchar block to at most 100 entries.
        let total = self.cid_to_char.len();
        let mut offset = 0usize;
        while offset < total {
            let chunk_end = (offset + 100).min(total);
            let _ = writeln!(s, "{} beginbfchar", chunk_end - offset);
            for (i, &ch) in self.cid_to_char[offset..chunk_end].iter().enumerate() {
                let cid = (offset + i + 1) as u16;
                let mut u16_buf = [0u16; 2];
                let units = ch.encode_utf16(&mut u16_buf);
                let _ = write!(s, "<{:04X}> <", cid);
                for &u in units.iter() {
                    let _ = write!(s, "{:04X}", u);
                }
                s.push_str(">\n");
            }
            s.push_str("endbfchar\n");
            offset = chunk_end;
        }

        s.push_str("endcmap\n");
        s.push_str("CMapName currentdict /CMap defineresource pop\n");
        s.push_str("end\n");
        s.push_str("end\n");
        s.into_bytes()
    }

    /// Generates a compact `/W` CID advance-width array (proportional ASCII / full-width CJK)
    /// so PDF text selection highlights accurately align with glyphs.
    fn build_cid_widths_array(&self) -> String {
        if self.cid_to_char.is_empty() {
            return String::new();
        }
        let mut out = String::from("[ 1 [");
        for &ch in &self.cid_to_char {
            let w: u16 = match ch {
                ' ' => 280,
                'i' | 'l' | 'I' | '.' | ',' | ':' | ';' | '!' | '|' | '\'' => 280,
                'm' | 'w' | 'M' | 'W' => 820,
                c if (c as u32) >= 0x2E80 => 1000,
                c if c.is_ascii_uppercase() => 670,
                c if c.is_ascii_digit() => 560,
                _ => 530,
            };
            let _ = write!(out, " {}", w);
        }
        out.push_str(" ] ]");
        out
    }
}

#[inline]
fn shaded_rgb_f64(c: RgbColor, alpha: u8, shade: SubpathShade) -> (f64, f64, f64) {
    let p = PackedRgba::from_rgb(c, alpha).apply_subpath_shade(shade);
    (
        (p.r() as f64) / 255.0,
        (p.g() as f64) / 255.0,
        (p.b() as f64) / 255.0,
    )
}

fn fill_representative_rgba(fill: &FillStyle, shade: SubpathShade) -> Option<(f64, f64, f64, u8)> {
    match fill {
        FillStyle::None | FillStyle::GroupInherited | FillStyle::Blip(_) => None,
        FillStyle::Solid { color, alpha } => (*alpha > 0).then(|| {
            let (r, g, b) = shaded_rgb_f64(*color, *alpha, shade);
            (r, g, b, *alpha)
        }),
        FillStyle::Gradient { stops, .. } => stops.get(stops.len() / 2).map(|s| {
            let (r, g, b) = shaded_rgb_f64(s.color, s.alpha, shade);
            (r, g, b, s.alpha)
        }),
        FillStyle::Pattern { fg, bg, .. } => {
            let mixed = RgbColor {
                r: (((fg.r as u16) + (bg.r as u16)) / 2) as u8,
                g: (((fg.g as u16) + (bg.g as u16)) / 2) as u8,
                b: (((fg.b as u16) + (bg.b as u16)) / 2) as u8,
            };
            let (r, g, b) = shaded_rgb_f64(mixed, 255, shade);
            Some((r, g, b, 255))
        }
    }
}

fn register_pdf_image(
    key: &str,
    media: &HashMap<String, DecodedImage>,
    reg: &mut HashMap<String, usize>,
    images: &mut Vec<PdfImageResource>,
    color_mode: PdfColorMode,
) -> Option<String> {
    if let Some(&idx) = reg.get(key) {
        return Some(images[idx].pdf_name.clone());
    }
    let img = media.get(key)?;
    if img.width == 0 || img.height == 0 {
        return None;
    }
    let npx = (img.width as usize).saturating_mul(img.height as usize);
    if img.pixels.len() < npx {
        return None;
    }
    let mut rgb = Vec::with_capacity(npx * 3);
    let mut alpha = Vec::with_capacity(npx);
    let mut has_non_opaque = false;
    for p in &img.pixels[..npx] {
        let (r, g, b) = color_mode.map_rgb_u8(p.r(), p.g(), p.b());
        rgb.push(r);
        rgb.push(g);
        rgb.push(b);
        let a = p.a();
        if a < 255 {
            has_non_opaque = true;
        }
        alpha.push(a);
    }
    let rgb_deflated = zlib_compress(&rgb).ok()?;
    let alpha_deflated = if has_non_opaque {
        zlib_compress(&alpha).ok()
    } else {
        None
    };
    let idx = images.len();
    let pdf_name = format!("Im{}", idx + 1);
    images.push(PdfImageResource {
        pdf_name: pdf_name.clone(),
        width: img.width,
        height: img.height,
        rgb_deflated,
        alpha_deflated,
    });
    reg.insert(key.to_string(), idx);
    Some(pdf_name)
}

fn emit_pdf_dash(out: &mut String, dash: DashPreset, width_pt: f64) {
    let w = width_pt.max(0.5);
    match dash {
        DashPreset::Solid | DashPreset::Compound(_) => {
            let _ = writeln!(out, "[] 0 d");
        }
        DashPreset::Dot | DashPreset::SysDot => {
            let _ = writeln!(out, "[{:.2} {:.2}] 0 d", w, w * 2.0);
        }
        DashPreset::Dash | DashPreset::SysDash => {
            let _ = writeln!(out, "[{:.2} {:.2}] 0 d", w * 4.0, w * 3.0);
        }
        DashPreset::LgDash => {
            let _ = writeln!(out, "[{:.2} {:.2}] 0 d", w * 8.0, w * 3.0);
        }
        DashPreset::DashDot | DashPreset::SysDashDot => {
            let _ = writeln!(
                out,
                "[{:.2} {:.2} {:.2} {:.2}] 0 d",
                w * 4.0,
                w * 2.5,
                w,
                w * 2.5
            );
        }
        DashPreset::LgDashDot => {
            let _ = writeln!(
                out,
                "[{:.2} {:.2} {:.2} {:.2}] 0 d",
                w * 8.0,
                w * 2.5,
                w,
                w * 2.5
            );
        }
        DashPreset::LgDashDotDot | DashPreset::SysDashDotDot => {
            let _ = writeln!(
                out,
                "[{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}] 0 d",
                w * 8.0,
                w * 2.5,
                w,
                w * 2.0,
                w,
                w * 2.5
            );
        }
        DashPreset::Custom(segs, cnt) => {
            let n = (cnt as usize).min(segs.len());
            if n == 0 {
                let _ = writeln!(out, "[] 0 d");
            } else {
                let mut arr = String::from("[");
                for (i, &(d_pct, sp_pct)) in segs[..n].iter().enumerate() {
                    if i > 0 {
                        arr.push(' ');
                    }
                    let d_len = (w * (d_pct as f64) / 100.0).max(0.25);
                    let sp_len = (w * (sp_pct as f64) / 100.0).max(0.25);
                    let _ = write!(arr, "{:.2} {:.2}", d_len, sp_len);
                }
                arr.push_str("] 0 d");
                let _ = writeln!(out, "{}", arr);
            }
        }
    }
}

fn emit_subpath_bezier_commands(
    out: &mut String,
    arena: &PathArena,
    span: SubpathSpan,
    xf: &Affine2D,
    page_h_pt: f64,
) -> bool {
    let to_pdf = |lx: f64, ly: f64| -> (f64, f64) {
        let (wx, wy) = xf.apply(lx, ly);
        (emu_to_pt(wx), page_h_pt - emu_to_pt(wy))
    };

    let mut cur = (0.0f64, 0.0f64);
    let mut emitted = false;
    for cmd in arena.cmds_of(span) {
        match cmd.opcode {
            CmdOpcode::MoveTo => {
                let c = arena.coords_at(cmd.coord_offset, 2);
                let p = to_pdf(c[0], c[1]);
                cur = p;
                let _ = writeln!(out, "{:.3} {:.3} m", p.0, p.1);
                emitted = true;
            }
            CmdOpcode::LineTo => {
                let c = arena.coords_at(cmd.coord_offset, 2);
                let p = to_pdf(c[0], c[1]);
                cur = p;
                let _ = writeln!(out, "{:.3} {:.3} l", p.0, p.1);
                emitted = true;
            }
            CmdOpcode::QuadTo => {
                let c = arena.coords_at(cmd.coord_offset, 4);
                let q1 = to_pdf(c[0], c[1]);
                let q2 = to_pdf(c[2], c[3]);
                let c1 = (
                    cur.0 + (2.0 / 3.0) * (q1.0 - cur.0),
                    cur.1 + (2.0 / 3.0) * (q1.1 - cur.1),
                );
                let c2 = (
                    q2.0 + (2.0 / 3.0) * (q1.0 - q2.0),
                    q2.1 + (2.0 / 3.0) * (q1.1 - q2.1),
                );
                let _ = writeln!(
                    out,
                    "{:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c",
                    c1.0, c1.1, c2.0, c2.1, q2.0, q2.1
                );
                cur = q2;
                emitted = true;
            }
            CmdOpcode::CubicTo => {
                let c = arena.coords_at(cmd.coord_offset, 6);
                let p1 = to_pdf(c[0], c[1]);
                let p2 = to_pdf(c[2], c[3]);
                let p3 = to_pdf(c[4], c[5]);
                let _ = writeln!(
                    out,
                    "{:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c",
                    p1.0, p1.1, p2.0, p2.1, p3.0, p3.1
                );
                cur = p3;
                emitted = true;
            }
            CmdOpcode::DmlArcTo => {
                let c = arena.coords_at(cmd.coord_offset, 8);
                let (rx, ry, st_deg, sw_deg, cx, cy) = (c[0], c[1], c[2], c[3], c[4], c[5]);
                let steps = ((sw_deg.abs() / 15.0).ceil() as usize).clamp(2, 24);
                for i in 1..=steps {
                    let ang = (st_deg + sw_deg * ((i as f64) / (steps as f64))).to_radians();
                    let p = to_pdf(cx + rx * ang.cos(), cy + ry * ang.sin());
                    let _ = writeln!(out, "{:.3} {:.3} l", p.0, p.1);
                    cur = p;
                }
                emitted = true;
            }
            CmdOpcode::Close => {
                let _ = writeln!(out, "h");
            }
        }
    }
    emitted
}

struct EmbeddedSubsetFont {
    pdf_name: String,
    base_font_name: String,
    subset: SubsetTtfResult,
}

struct PdfSubsetCatalog {
    /// `FontRegistry` font_id -> index into `fonts`.
    font_id_to_slot: BTreeMap<u16, usize>,
    fonts: Vec<EmbeddedSubsetFont>,
    /// Pre-resolved `(family, bold, italic)` -> `font_id` so emission is read-only.
    span_font_lookup: BTreeMap<(String, bool, bool), u16>,
    /// Pre-resolved `(font_id, ch)` -> `subset_gid`.
    char_to_subset_gid: BTreeMap<(u16, char), u16>,
}

fn sanitize_pdf_font_name(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch);
        }
    }
    if out.is_empty() {
        "EmbeddedTTF".to_string()
    } else {
        out
    }
}

fn collect_text_layouts_from_nodes<'a>(
    nodes: &'a [CompiledSceneNode],
    out: &mut Vec<&'a CompiledTextLayout>,
) {
    for node in nodes {
        if let Some(ref tl) = node.text_layout {
            out.push(tl);
        }
        if let Some(ref tbl) = node.table {
            for cell in &tbl.cells {
                if let Some(ref tl) = cell.text_layout {
                    out.push(tl);
                }
            }
        }
        if let Some(ref ch) = node.chart {
            for prim in &ch.primitives {
                if let ChartPrimitive::Text { ref layout, .. } = prim {
                    out.push(layout);
                }
            }
        }
    }
}

fn build_pdf_subset_catalog(
    slides: &[PdfSlidePayload<'_>],
    opts: &PdfVectorExportOptions,
    fonts: &mut FontRegistry,
) -> PdfSubsetCatalog {
    let mut used_by_font: BTreeMap<u16, BTreeMap<u16, char>> = BTreeMap::new();
    let mut span_font_lookup: BTreeMap<(String, bool, bool), u16> = BTreeMap::new();

    let mut register_text = |family: &str, bold: bool, italic: bool, text: &str| {
        for ch in text.chars() {
            if ch == '\r' || ch == '\n' {
                continue;
            }
            let m = fonts.resolve_char(ch, family, None, None, bold, italic);
            if let Some(fid) = m.font_id {
                if fonts.font_by_id(fid).is_some_and(|f| f.is_truetype()) {
                    used_by_font.entry(fid).or_default().insert(m.glyph_id, ch);
                    span_font_lookup
                        .entry((family.to_string(), bold, italic))
                        .or_insert(fid);
                }
            }
        }
    };

    for slide in slides {
        let mut layouts = Vec::new();
        collect_text_layouts_from_nodes(slide.nodes, &mut layouts);
        for tl in layouts {
            for sp in &tl.svg_spans {
                if !sp.text.is_empty() {
                    register_text(&sp.font_family, sp.bold, sp.italic, &sp.text);
                }
            }
        }
        if opts.layout_mode == PdfLayoutMode::NotesPages {
            register_text("Calibri", true, false, "Slide 0123456789");
            if let Some(notes) = slide.notes {
                register_text("Calibri", false, false, notes);
            }
        }
    }

    let mut catalog = PdfSubsetCatalog {
        font_id_to_slot: BTreeMap::new(),
        fonts: Vec::new(),
        span_font_lookup,
        char_to_subset_gid: BTreeMap::new(),
    };

    for (fid, orig_map) in used_by_font {
        let Some(sfnt) = fonts.font_by_id(fid) else {
            continue;
        };
        if !sfnt.is_truetype() {
            continue;
        }
        let hint = fonts.font_family_hint(fid).unwrap_or("Font").to_string();
        let Some(subset) =
            build_truetype_subset(sfnt.raw_data(), sfnt.face_index(), &hint, &orig_map)
        else {
            continue;
        };
        for (&orig_gid, &ch) in &orig_map {
            if let Some(&sub_gid) = subset.orig_to_subset_gid.get(&orig_gid) {
                catalog.char_to_subset_gid.insert((fid, ch), sub_gid);
            }
        }
        let slot = catalog.fonts.len();
        let pdf_name = format!("FT{}", slot + 1);
        let base_font_name = format!("{}+{}", subset.subset_tag, sanitize_pdf_font_name(&hint));
        catalog.font_id_to_slot.insert(fid, slot);
        catalog.fonts.push(EmbeddedSubsetFont {
            pdf_name,
            base_font_name,
            subset,
        });
    }

    catalog
}

struct PageEmitContext<'a> {
    out: &'a mut String,
    page_h_pt: f64,
    color_mode: PdfColorMode,
    media: &'a HashMap<String, DecodedImage>,
    img_reg: &'a mut HashMap<String, usize>,
    images: &'a mut Vec<PdfImageResource>,
    alpha_reg: &'a mut PdfAlphaRegistry,
    unicode_reg: &'a mut PdfUnicodeRegistry,
    subset_catalog: Option<&'a PdfSubsetCatalog>,
}

#[allow(clippy::too_many_arguments)]
fn emit_path_ref_vector(
    ctx: &mut PageEmitContext<'_>,
    arena: &PathArena,
    pref: ArenaPathRef,
    xf: &Affine2D,
    fill: &FillStyle,
    stroke: Option<StrokeStyle>,
    local_size_emu: (i64, i64),
) {
    if let FillStyle::Blip(ref b) = fill {
        let key = if !b.rel_id.is_empty() {
            b.rel_id.as_str()
        } else if let Some(ref sr) = b.svg_rel_id {
            sr.as_str()
        } else {
            ""
        };
        if let Some(im_name) =
            register_pdf_image(key, ctx.media, ctx.img_reg, ctx.images, ctx.color_mode)
        {
            let (x0, y0) = xf.apply(0.0, 0.0);
            let (x1, y1) = xf.apply(local_size_emu.0 as f64, 0.0);
            let (x3, y3) = xf.apply(0.0, local_size_emu.1 as f64);
            let p0 = (emu_to_pt(x0), ctx.page_h_pt - emu_to_pt(y0));
            let p1 = (emu_to_pt(x1), ctx.page_h_pt - emu_to_pt(y1));
            let p3 = (emu_to_pt(x3), ctx.page_h_pt - emu_to_pt(y3));
            let _ = writeln!(ctx.out, "q");
            let mut has_clip = false;
            for &span in arena.subpaths_of(pref) {
                if span.flags.shade() != SubpathShade::None
                    && emit_subpath_bezier_commands(ctx.out, arena, span, xf, ctx.page_h_pt)
                {
                    has_clip = true;
                }
            }
            if has_clip {
                let _ = writeln!(ctx.out, "W n");
            }
            let _ = writeln!(
                ctx.out,
                "{:.4} {:.4} {:.4} {:.4} {:.4} {:.4} cm /{} Do Q",
                p1.0 - p0.0,
                p1.1 - p0.1,
                p0.0 - p3.0,
                p0.1 - p3.1,
                p3.0,
                p3.1,
                im_name
            );
        }
    }

    for &span in arena.subpaths_of(pref) {
        let shade = span.flags.shade();
        let want_fill = if shade != SubpathShade::None {
            fill_representative_rgba(fill, shade)
        } else {
            None
        };
        let want_stroke = if span.flags.is_stroked() {
            stroke
        } else {
            None
        };
        if want_fill.is_none() && want_stroke.is_none() {
            continue;
        }
        let _ = writeln!(ctx.out, "q");
        if let Some((r0, g0, b0, a)) = want_fill {
            let (r, g, b) = ctx.color_mode.map_rgb_f64((r0, g0, b0));
            if a < 255 {
                let gs = ctx.alpha_reg.ensure_alpha(a);
                let _ = writeln!(ctx.out, "/{} gs", gs);
            }
            let _ = writeln!(ctx.out, "{:.4} {:.4} {:.4} rg", r, g, b);
        }
        if let Some(st) = want_stroke {
            if st.alpha < 255 && want_fill.is_none() {
                let gs = ctx.alpha_reg.ensure_alpha(st.alpha);
                let _ = writeln!(ctx.out, "/{} gs", gs);
            }
            let w_pt = emu_to_pt(st.width.0 as f64).max(0.25);
            let (sr, sg, sb) = ctx.color_mode.map_rgb_color(st.color);
            let _ = writeln!(ctx.out, "{:.4} {:.4} {:.4} RG {:.3} w", sr, sg, sb, w_pt);
            emit_pdf_dash(ctx.out, st.dash, w_pt);
        }
        if emit_subpath_bezier_commands(ctx.out, arena, span, xf, ctx.page_h_pt) {
            match (want_fill.is_some(), want_stroke.is_some()) {
                (true, true) => {
                    let _ = writeln!(ctx.out, "B");
                }
                (true, false) => {
                    let _ = writeln!(ctx.out, "f");
                }
                (false, true) => {
                    let _ = writeln!(ctx.out, "S");
                }
                (false, false) => {}
            }
        }
        let _ = writeln!(ctx.out, "Q");
    }
}

/// Emits an invisible (`3 Tr`) searchable PDF text overlay for every span in `tl`,
/// plus visible highlight/decoration quads, picture bullets, and exact vector glyph outlines.
fn emit_text_layout_vector(
    ctx: &mut PageEmitContext<'_>,
    tl: &CompiledTextLayout,
    arena: &PathArena,
    parent_xf: &Affine2D,
) {
    // 1. Highlight quads beneath glyphs
    for q in &tl.quads {
        if q.kind == DecorationKind::Highlight {
            let (x0, y0) = parent_xf.apply(q.x_emu, q.y_emu);
            let (x1, y1) = parent_xf.apply(q.x_emu + q.w_emu, q.y_emu);
            let (x2, y2) = parent_xf.apply(q.x_emu + q.w_emu, q.y_emu + q.h_emu);
            let (x3, y3) = parent_xf.apply(q.x_emu, q.y_emu + q.h_emu);
            let (qr, qg, qb) = ctx.color_mode.map_rgb_color(q.color);
            let _ = writeln!(
                ctx.out,
                "q {:.4} {:.4} {:.4} rg {:.3} {:.3} m {:.3} {:.3} l {:.3} {:.3} l {:.3} {:.3} l h f Q",
                qr,
                qg,
                qb,
                emu_to_pt(x0),
                ctx.page_h_pt - emu_to_pt(y0),
                emu_to_pt(x1),
                ctx.page_h_pt - emu_to_pt(y1),
                emu_to_pt(x2),
                ctx.page_h_pt - emu_to_pt(y2),
                emu_to_pt(x3),
                ctx.page_h_pt - emu_to_pt(y3),
            );
        }
    }

    // 2. Picture bullets
    for pb in &tl.pic_bullets {
        if let Some(im_name) = register_pdf_image(
            &pb.rel_id,
            ctx.media,
            ctx.img_reg,
            ctx.images,
            ctx.color_mode,
        ) {
            let (wx0, wy0) = parent_xf.apply(pb.x_emu, pb.y_emu);
            let (wx1, wy1) = parent_xf.apply(pb.x_emu + pb.w_emu, pb.y_emu);
            let (wx3, wy3) = parent_xf.apply(pb.x_emu, pb.y_emu + pb.h_emu);
            let p0 = (emu_to_pt(wx0), ctx.page_h_pt - emu_to_pt(wy0));
            let p1 = (emu_to_pt(wx1), ctx.page_h_pt - emu_to_pt(wy1));
            let p3 = (emu_to_pt(wx3), ctx.page_h_pt - emu_to_pt(wy3));
            let _ = writeln!(
                ctx.out,
                "q {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} cm /{} Do Q",
                p1.0 - p0.0,
                p1.1 - p0.1,
                p0.0 - p3.0,
                p0.1 - p3.1,
                p3.0,
                p3.1,
                im_name
            );
        }
    }

    // 3. TrueTypeSubset fast path: emit visible selectable text directly via embedded /FontFile2
    //    subsets when every span resolves to a TrueType subset font (and no math vector paths).
    let mut emitted_via_subset = false;
    if let Some(cat) = ctx.subset_catalog {
        if !tl.svg_spans.is_empty() && tl.svg_math_paths.is_empty() {
            let mut prepared_spans: Vec<(&str, f64, f64, f64, f64, RgbColor, String)> =
                Vec::with_capacity(tl.svg_spans.len());
            let mut all_covered = true;
            for sp in &tl.svg_spans {
                if sp.text.is_empty() {
                    continue;
                }
                let Some(&fid) =
                    cat.span_font_lookup
                        .get(&(sp.font_family.clone(), sp.bold, sp.italic))
                else {
                    all_covered = false;
                    break;
                };
                let Some(&slot) = cat.font_id_to_slot.get(&fid) else {
                    all_covered = false;
                    break;
                };
                let mut hex = String::with_capacity(sp.text.len() * 4);
                for ch in sp.text.chars() {
                    if ch == '\r' || ch == '\n' {
                        continue;
                    }
                    let Some(&sgid) = cat.char_to_subset_gid.get(&(fid, ch)) else {
                        all_covered = false;
                        break;
                    };
                    let _ = write!(hex, "{:04X}", sgid);
                }
                if !all_covered {
                    break;
                }
                if !hex.is_empty() {
                    let (wx, wy) = parent_xf.apply(sp.x_emu, sp.y_emu);
                    prepared_spans.push((
                        cat.fonts[slot].pdf_name.as_str(),
                        emu_to_pt(wx),
                        ctx.page_h_pt - emu_to_pt(wy),
                        emu_to_pt(sp.font_size_emu).clamp(2.0, 288.0),
                        sp.rotate_deg,
                        sp.color,
                        hex,
                    ));
                }
            }
            if all_covered {
                for (pdf_name, x_pt, y_pt, sz_pt, rot_deg, color, hex) in prepared_spans {
                    let (r, g, b) = ctx.color_mode.map_rgb_color(color);
                    let rad = (-rot_deg).to_radians();
                    let (sin_a, cos_a) = rad.sin_cos();
                    let _ = writeln!(
                        ctx.out,
                        "q {:.4} {:.4} {:.4} rg BT /{} {:.2} Tf 0 Tr {:.4} {:.4} {:.4} {:.4} {:.3} {:.3} Tm <{}> Tj ET Q",
                        r, g, b, pdf_name, sz_pt, cos_a, sin_a, -sin_a, cos_a, x_pt, y_pt, hex
                    );
                }
                emitted_via_subset = true;
            }
        }
    }

    if !emitted_via_subset {
        // 3b. Searchable / selectable Unicode text layer (3 Tr = invisible text positioned on baseline)
        for sp in &tl.svg_spans {
            if sp.text.trim().is_empty() {
                continue;
            }
            let hex_cids = ctx.unicode_reg.encode_hex_string(&sp.text);
            if hex_cids.is_empty() {
                continue;
            }
            let (wx, wy) = parent_xf.apply(sp.x_emu, sp.y_emu);
            let x_pt = emu_to_pt(wx);
            let y_pt = ctx.page_h_pt - emu_to_pt(wy);
            let sz_pt = emu_to_pt(sp.font_size_emu).clamp(2.0, 288.0);
            let rad = (-sp.rotate_deg).to_radians();
            let (sin_a, cos_a) = rad.sin_cos();
            let _ = writeln!(
                ctx.out,
                "q BT /F0 {:.2} Tf 3 Tr {:.4} {:.4} {:.4} {:.4} {:.3} {:.3} Tm <{}> Tj ET Q",
                sz_pt, cos_a, sin_a, -sin_a, cos_a, x_pt, y_pt, hex_cids
            );
        }

        // 4. Visible vector glyph outlines
        for g in &tl.glyphs {
            let full_xf = parent_xf.compose(&g.local_affine_emu);
            let (gr, gg, gb) = ctx.color_mode.map_rgb_color(g.color);
            let _ = writeln!(ctx.out, "q {:.4} {:.4} {:.4} rg", gr, gg, gb);
            let mut any = false;
            for &span in arena.subpaths_of(g.path_ref) {
                if emit_subpath_bezier_commands(ctx.out, arena, span, &full_xf, ctx.page_h_pt) {
                    any = true;
                }
            }
            if any {
                if g.faux_bold_stroke_emu > 0.0 {
                    let sw = emu_to_pt(g.faux_bold_stroke_emu).max(0.2);
                    let _ = writeln!(ctx.out, "{:.4} {:.4} {:.4} RG {:.3} w B", gr, gg, gb, sw);
                } else {
                    let _ = writeln!(ctx.out, "f");
                }
            }
            let _ = writeln!(ctx.out, "Q");
        }
    }

    // 5. Underline & strikethrough quads
    for q in &tl.quads {
        if q.kind != DecorationKind::Highlight {
            let (x0, y0) = parent_xf.apply(q.x_emu, q.y_emu);
            let (x1, y1) = parent_xf.apply(q.x_emu + q.w_emu, q.y_emu);
            let (x2, y2) = parent_xf.apply(q.x_emu + q.w_emu, q.y_emu + q.h_emu);
            let (x3, y3) = parent_xf.apply(q.x_emu, q.y_emu + q.h_emu);
            let (qr, qg, qb) = ctx.color_mode.map_rgb_color(q.color);
            let _ = writeln!(
                ctx.out,
                "q {:.4} {:.4} {:.4} rg {:.3} {:.3} m {:.3} {:.3} l {:.3} {:.3} l {:.3} {:.3} l h f Q",
                qr,
                qg,
                qb,
                emu_to_pt(x0),
                ctx.page_h_pt - emu_to_pt(y0),
                emu_to_pt(x1),
                ctx.page_h_pt - emu_to_pt(y1),
                emu_to_pt(x2),
                ctx.page_h_pt - emu_to_pt(y2),
                emu_to_pt(x3),
                ctx.page_h_pt - emu_to_pt(y3),
            );
        }
    }
}

fn emit_table_vector(
    ctx: &mut PageEmitContext<'_>,
    node: &CompiledSceneNode,
    tbl: &CompiledTable,
    arena: &PathArena,
) {
    let xf = &node.world_affine;
    if let Some((r0, g0, b0, _)) = fill_representative_rgba(&tbl.table_bg, SubpathShade::Norm) {
        let (r, g, b) = ctx.color_mode.map_rgb_f64((r0, g0, b0));
        let (x0, y0) = xf.apply(0.0, 0.0);
        let (x1, y1) = xf.apply(tbl.total_w_emu as f64, 0.0);
        let (x2, y2) = xf.apply(tbl.total_w_emu as f64, tbl.total_h_emu as f64);
        let (x3, y3) = xf.apply(0.0, tbl.total_h_emu as f64);
        let _ = writeln!(
            ctx.out,
            "q {:.4} {:.4} {:.4} rg {:.3} {:.3} m {:.3} {:.3} l {:.3} {:.3} l {:.3} {:.3} l h f Q",
            r,
            g,
            b,
            emu_to_pt(x0),
            ctx.page_h_pt - emu_to_pt(y0),
            emu_to_pt(x1),
            ctx.page_h_pt - emu_to_pt(y1),
            emu_to_pt(x2),
            ctx.page_h_pt - emu_to_pt(y2),
            emu_to_pt(x3),
            ctx.page_h_pt - emu_to_pt(y3),
        );
    }

    for cell in &tbl.cells {
        let cx0 = cell.x_emu as f64;
        let cy0 = cell.y_emu as f64;
        let cw = cell.w_emu as f64;
        let ch = cell.h_emu as f64;
        if let FillStyle::Blip(ref b) = cell.fill {
            let key = if !b.rel_id.is_empty() {
                b.rel_id.as_str()
            } else if let Some(ref sr) = b.svg_rel_id {
                sr.as_str()
            } else {
                ""
            };
            if let Some(im_name) =
                register_pdf_image(key, ctx.media, ctx.img_reg, ctx.images, ctx.color_mode)
            {
                let (wx0, wy0) = xf.apply(cx0, cy0);
                let (wx1, wy1) = xf.apply(cx0 + cw, cy0);
                let (wx3, wy3) = xf.apply(cx0, cy0 + ch);
                let p0 = (emu_to_pt(wx0), ctx.page_h_pt - emu_to_pt(wy0));
                let p1 = (emu_to_pt(wx1), ctx.page_h_pt - emu_to_pt(wy1));
                let p3 = (emu_to_pt(wx3), ctx.page_h_pt - emu_to_pt(wy3));
                let _ = writeln!(
                    ctx.out,
                    "q {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} cm /{} Do Q",
                    p1.0 - p0.0,
                    p1.1 - p0.1,
                    p0.0 - p3.0,
                    p0.1 - p3.1,
                    p3.0,
                    p3.1,
                    im_name
                );
            }
        } else if let Some((r0, g0, b0, _)) =
            fill_representative_rgba(&cell.fill, SubpathShade::Norm)
        {
            let (r, g, b) = ctx.color_mode.map_rgb_f64((r0, g0, b0));
            let (x0, y0) = xf.apply(cx0, cy0);
            let (x1, y1) = xf.apply(cx0 + cw, cy0);
            let (x2, y2) = xf.apply(cx0 + cw, cy0 + ch);
            let (x3, y3) = xf.apply(cx0, cy0 + ch);
            let _ = writeln!(
                ctx.out,
                "q {:.4} {:.4} {:.4} rg {:.3} {:.3} m {:.3} {:.3} l {:.3} {:.3} l {:.3} {:.3} l h f Q",
                r,
                g,
                b,
                emu_to_pt(x0),
                ctx.page_h_pt - emu_to_pt(y0),
                emu_to_pt(x1),
                ctx.page_h_pt - emu_to_pt(y1),
                emu_to_pt(x2),
                ctx.page_h_pt - emu_to_pt(y2),
                emu_to_pt(x3),
                ctx.page_h_pt - emu_to_pt(y3),
            );
        }
        if let Some(ref tl) = cell.text_layout {
            let cell_xf = xf.compose(&Affine2D::translation(cx0, cy0));
            emit_text_layout_vector(ctx, tl, arena, &cell_xf);
        }
    }

    for seg in &tbl.border_segments {
        let (x0, y0) = xf.apply(seg.x0_emu as f64, seg.y0_emu as f64);
        let (x1, y1) = xf.apply(seg.x1_emu as f64, seg.y1_emu as f64);
        let w_pt = emu_to_pt(seg.stroke.width.0 as f64).max(0.25);
        let (sr, sg, sb) = ctx.color_mode.map_rgb_color(seg.stroke.color);
        let _ = writeln!(ctx.out, "q {:.4} {:.4} {:.4} RG {:.3} w", sr, sg, sb, w_pt);
        emit_pdf_dash(ctx.out, seg.stroke.dash, w_pt);
        let _ = writeln!(
            ctx.out,
            "{:.3} {:.3} m {:.3} {:.3} l S Q",
            emu_to_pt(x0),
            ctx.page_h_pt - emu_to_pt(y0),
            emu_to_pt(x1),
            ctx.page_h_pt - emu_to_pt(y1)
        );
    }
}

fn emit_chart_vector(
    ctx: &mut PageEmitContext<'_>,
    node: &CompiledSceneNode,
    chart: &CompiledChart,
    arena: &PathArena,
) {
    let xf = &node.world_affine;
    for prim in &chart.primitives {
        match prim {
            ChartPrimitive::Path {
                path_ref,
                fill,
                stroke,
            } => {
                emit_path_ref_vector(
                    ctx,
                    arena,
                    *path_ref,
                    xf,
                    fill,
                    *stroke,
                    (chart.total_w_emu, chart.total_h_emu),
                );
            }
            ChartPrimitive::Text {
                x_emu,
                y_emu,
                layout,
            } => {
                let t_xf = xf.compose(&Affine2D::translation(*x_emu as f64, *y_emu as f64));
                emit_text_layout_vector(ctx, layout, arena, &t_xf);
            }
        }
    }
}

fn emit_slide_background(
    ctx: &mut PageEmitContext<'_>,
    page_w_pt: f64,
    page_h_pt: f64,
    bg_color: RgbColor,
    bg_fill: &FillStyle,
) {
    match bg_fill {
        FillStyle::Gradient { ref stops, .. } if !stops.is_empty() => {
            let bands = 32usize;
            for bi in 0..bands {
                let t_100k = ((bi * 100_000) / (bands - 1).max(1)) as i32;
                let mut c = stops[0].color;
                for w in stops.windows(2) {
                    if t_100k >= w[0].pos_100k && t_100k <= w[1].pos_100k {
                        let span = (w[1].pos_100k - w[0].pos_100k).max(1) as f64;
                        let f = ((t_100k - w[0].pos_100k) as f64 / span).clamp(0.0, 1.0);
                        c = RgbColor {
                            r: ((w[0].color.r as f64)
                                + ((w[1].color.r as f64) - (w[0].color.r as f64)) * f)
                                .round() as u8,
                            g: ((w[0].color.g as f64)
                                + ((w[1].color.g as f64) - (w[0].color.g as f64)) * f)
                                .round() as u8,
                            b: ((w[0].color.b as f64)
                                + ((w[1].color.b as f64) - (w[0].color.b as f64)) * f)
                                .round() as u8,
                        };
                        break;
                    } else if t_100k > w[1].pos_100k {
                        c = w[1].color;
                    }
                }
                let bh = page_h_pt / (bands as f64);
                let y_bot = page_h_pt - ((bi + 1) as f64) * bh;
                let (cr, cg, cb) = ctx.color_mode.map_rgb_color(c);
                let _ = writeln!(
                    ctx.out,
                    "{:.4} {:.4} {:.4} rg 0 {:.3} {:.3} {:.3} re f",
                    cr,
                    cg,
                    cb,
                    y_bot,
                    page_w_pt,
                    bh + 0.5
                );
            }
        }
        FillStyle::Blip(ref b) => {
            let key = if !b.rel_id.is_empty() {
                b.rel_id.as_str()
            } else if let Some(ref sr) = b.svg_rel_id {
                sr.as_str()
            } else {
                ""
            };
            if let Some(im_name) =
                register_pdf_image(key, ctx.media, ctx.img_reg, ctx.images, ctx.color_mode)
            {
                let _ = writeln!(
                    ctx.out,
                    "q {:.3} 0 0 {:.3} 0 0 cm /{} Do Q",
                    page_w_pt, page_h_pt, im_name
                );
            } else {
                let (br, bg, bb) = ctx.color_mode.map_rgb_color(bg_color);
                let _ = writeln!(
                    ctx.out,
                    "{:.4} {:.4} {:.4} rg 0 0 {:.3} {:.3} re f",
                    br, bg, bb, page_w_pt, page_h_pt
                );
            }
        }
        _ => {
            let (br, bg, bb) = ctx.color_mode.map_rgb_color(bg_color);
            let _ = writeln!(
                ctx.out,
                "q {:.4} {:.4} {:.4} rg 0 0 {:.3} {:.3} re f Q",
                br, bg, bb, page_w_pt, page_h_pt
            );
        }
    }
}

fn wrap_notes_lines(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for para in text.lines() {
        let trimmed = para.trim();
        if trimmed.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut cur = String::new();
        for word in trimmed.split_whitespace() {
            if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > max_chars {
                lines.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
    }
    lines
}

#[allow(clippy::too_many_arguments)]
fn emit_pdf_text_line(
    out: &mut String,
    text: &str,
    x_pt: f64,
    y_pt: f64,
    sz_pt: f64,
    bold: bool,
    color_mode: PdfColorMode,
    unicode_reg: &mut PdfUnicodeRegistry,
    subset_catalog: Option<&PdfSubsetCatalog>,
) {
    if text.trim().is_empty() {
        return;
    }
    let (r, g, b) = color_mode.map_rgb_color(RgbColor {
        r: 24,
        g: 24,
        b: 27,
    });
    if let Some(cat) = subset_catalog {
        if let Some(&fid) = cat
            .span_font_lookup
            .get(&("Calibri".to_string(), bold, false))
        {
            if let Some(&slot) = cat.font_id_to_slot.get(&fid) {
                let mut hex = String::with_capacity(text.len() * 4);
                let mut ok = true;
                for ch in text.chars() {
                    if let Some(&sgid) = cat.char_to_subset_gid.get(&(fid, ch)) {
                        let _ = write!(hex, "{:04X}", sgid);
                    } else {
                        ok = false;
                        break;
                    }
                }
                if ok && !hex.is_empty() {
                    let _ = writeln!(
                        out,
                        "q {:.4} {:.4} {:.4} rg BT /{} {:.2} Tf 0 Tr 1 0 0 1 {:.3} {:.3} Tm <{}> Tj ET Q",
                        r, g, b, cat.fonts[slot].pdf_name, sz_pt, x_pt, y_pt, hex
                    );
                    return;
                }
            }
        }
    }
    let hex_cids = unicode_reg.encode_hex_string(text);
    if !hex_cids.is_empty() {
        let _ = writeln!(
            out,
            "q {:.4} {:.4} {:.4} rg BT /F0 {:.2} Tf 0 Tr 1 0 0 1 {:.3} {:.3} Tm <{}> Tj ET Q",
            r, g, b, sz_pt, x_pt, y_pt, hex_cids
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_scaled_slide_into_box(
    out: &mut String,
    slide_stream: &str,
    slide_w: f64,
    slide_h: f64,
    box_x: f64,
    box_y: f64,
    box_w: f64,
    box_h: f64,
    frame: bool,
    color_mode: PdfColorMode,
) {
    let scale = (box_w / slide_w.max(1.0)).min(box_h / slide_h.max(1.0));
    let draw_w = slide_w * scale;
    let draw_h = slide_h * scale;
    let tx = box_x + (box_w - draw_w) * 0.5;
    let ty = box_y + (box_h - draw_h) * 0.5;
    let _ = writeln!(
        out,
        "q {:.3} {:.3} {:.3} {:.3} re W n {:.5} 0 0 {:.5} {:.3} {:.3} cm",
        tx, ty, draw_w, draw_h, scale, scale, tx, ty
    );
    out.push_str(slide_stream);
    let _ = writeln!(out, "Q");
    if frame {
        let (r, g, b) = color_mode.map_rgb_color(RgbColor {
            r: 148,
            g: 163,
            b: 184,
        });
        let _ = writeln!(
            out,
            "q {:.4} {:.4} {:.4} RG 0.500 w {:.3} {:.3} {:.3} {:.3} re S Q",
            r, g, b, tx, ty, draw_w, draw_h
        );
    }
}

struct BuiltPdfPage {
    width_pt: f64,
    height_pt: f64,
    stream: String,
    used_imgs: Vec<usize>,
    alpha_reg: PdfAlphaRegistry,
}

/// Core unified PDF 1.7 document assembler shared by both `PresentationSession::export_vector_pdf`
/// and standalone `write_vector_pdf_document`.
pub(crate) fn write_unified_pdf_document(
    slide_size: (Emu, Emu),
    slides: &[PdfSlidePayload<'_>],
    opts: &PdfVectorExportOptions,
    fonts: Option<&mut FontRegistry>,
) -> Vec<u8> {
    let w_pt = (emu_to_pt(slide_size.0 .0.max(12_700) as f64)).clamp(72.0, 14_400.0);
    let h_pt = (emu_to_pt(slide_size.1 .0.max(12_700) as f64)).clamp(72.0, 14_400.0);

    let subset_catalog = match (opts.font_embedding, fonts) {
        (PdfFontEmbeddingMode::TrueTypeSubset, Some(font_reg)) => {
            let cat = build_pdf_subset_catalog(slides, opts, font_reg);
            if cat.fonts.is_empty() {
                None
            } else {
                Some(cat)
            }
        }
        _ => None,
    };

    let mut images: Vec<PdfImageResource> = Vec::new();
    let mut unicode_reg = PdfUnicodeRegistry::default();

    // First emit each slide's vector content stream in slide coordinates `[0..w_pt, 0..h_pt]`.
    let mut slide_streams: Vec<(String, Vec<usize>, PdfAlphaRegistry, Option<&str>)> =
        Vec::with_capacity(slides.len());
    for slide in slides {
        let mut img_reg: HashMap<String, usize> = HashMap::new();
        let mut alpha_reg = PdfAlphaRegistry::default();
        let mut stream = String::with_capacity(16_384);
        {
            let mut ctx = PageEmitContext {
                out: &mut stream,
                page_h_pt: h_pt,
                color_mode: opts.color_mode,
                media: slide.media,
                img_reg: &mut img_reg,
                images: &mut images,
                alpha_reg: &mut alpha_reg,
                unicode_reg: &mut unicode_reg,
                subset_catalog: subset_catalog.as_ref(),
            };
            emit_slide_background(&mut ctx, w_pt, h_pt, slide.bg_color, &slide.bg_fill);
            for node in slide.nodes {
                if let Some(ref tbl) = node.table {
                    emit_table_vector(&mut ctx, node, tbl, slide.arena);
                    continue;
                }
                if let Some(ref chart) = node.chart {
                    emit_chart_vector(&mut ctx, node, chart, slide.arena);
                    continue;
                }
                if let Some(pref) = node.path_ref {
                    emit_path_ref_vector(
                        &mut ctx,
                        slide.arena,
                        pref,
                        &node.world_affine,
                        &node.fill,
                        node.stroke,
                        (node.local_size.0 .0, node.local_size.1 .0),
                    );
                }
                if let Some(ref tl) = node.text_layout {
                    emit_text_layout_vector(&mut ctx, tl, slide.arena, &node.world_affine);
                }
            }
        }
        let mut used_imgs: Vec<usize> = img_reg.values().copied().collect();
        used_imgs.sort_unstable();
        used_imgs.dedup();
        slide_streams.push((stream, used_imgs, alpha_reg, slide.notes));
    }

    // Compose final PDF pages according to `opts.layout_mode`.
    let mut built_pages: Vec<BuiltPdfPage> = Vec::new();
    match opts.layout_mode {
        PdfLayoutMode::Slides => {
            for (stream, used_imgs, alpha_reg, _) in slide_streams {
                built_pages.push(BuiltPdfPage {
                    width_pt: w_pt,
                    height_pt: h_pt,
                    stream,
                    used_imgs,
                    alpha_reg,
                });
            }
        }
        PdfLayoutMode::NotesPages => {
            for (idx, (slide_stream, used_imgs, alpha_reg, notes)) in
                slide_streams.into_iter().enumerate()
            {
                let mut page_stream = String::with_capacity(slide_stream.len() + 2048);
                let _ = writeln!(
                    page_stream,
                    "q 1.0000 1.0000 1.0000 rg 0 0 {:.3} {:.3} re f Q",
                    LETTER_W_PT, LETTER_H_PT
                );
                emit_scaled_slide_into_box(
                    &mut page_stream,
                    &slide_stream,
                    w_pt,
                    h_pt,
                    36.0,
                    420.0,
                    LETTER_W_PT - 72.0,
                    336.0,
                    true,
                    opts.color_mode,
                );
                let header = format!("Slide {}", idx + 1);
                emit_pdf_text_line(
                    &mut page_stream,
                    &header,
                    48.0,
                    392.0,
                    12.0,
                    true,
                    opts.color_mode,
                    &mut unicode_reg,
                    subset_catalog.as_ref(),
                );
                if let Some(note_txt) = notes {
                    let mut y = 370.0;
                    for line in wrap_notes_lines(note_txt, 82) {
                        if y < 48.0 {
                            break;
                        }
                        if !line.is_empty() {
                            emit_pdf_text_line(
                                &mut page_stream,
                                &line,
                                48.0,
                                y,
                                10.5,
                                false,
                                opts.color_mode,
                                &mut unicode_reg,
                                subset_catalog.as_ref(),
                            );
                        }
                        y -= 15.0;
                    }
                }
                built_pages.push(BuiltPdfPage {
                    width_pt: LETTER_W_PT,
                    height_pt: LETTER_H_PT,
                    stream: page_stream,
                    used_imgs,
                    alpha_reg,
                });
            }
        }
        PdfLayoutMode::Handouts {
            slides_per_page,
            frame_slides,
        } => {
            let per_page = slides_per_page.as_u8() as usize;
            let (cols, rows): (usize, usize) = match slides_per_page {
                PdfHandoutCount::One => (1, 1),
                PdfHandoutCount::Two => (1, 2),
                PdfHandoutCount::Three => (1, 3),
                PdfHandoutCount::Four => (2, 2),
                PdfHandoutCount::Six => (2, 3),
                PdfHandoutCount::Nine => (3, 3),
            };
            let margin = 36.0;
            let gap = 16.0;
            let avail_w = LETTER_W_PT - margin * 2.0;
            let avail_h = LETTER_H_PT - margin * 2.0;
            let cell_w = (avail_w - gap * ((cols - 1) as f64)) / (cols as f64);
            let cell_h = (avail_h - gap * ((rows - 1) as f64)) / (rows as f64);

            for chunk in slide_streams.chunks(per_page) {
                let mut page_stream = String::with_capacity(8192);
                let _ = writeln!(
                    page_stream,
                    "q 1.0000 1.0000 1.0000 rg 0 0 {:.3} {:.3} re f Q",
                    LETTER_W_PT, LETTER_H_PT
                );
                let mut combined_imgs: Vec<usize> = Vec::new();
                let mut combined_alpha = PdfAlphaRegistry::default();
                for (slot_i, (s_stream, s_imgs, s_alpha, _)) in chunk.iter().enumerate() {
                    combined_imgs.extend_from_slice(s_imgs);
                    for (&a, name) in &s_alpha.slots {
                        combined_alpha
                            .slots
                            .entry(a)
                            .or_insert_with(|| name.clone());
                    }
                    let row = slot_i / cols;
                    let col = slot_i % cols;
                    let cx = margin + (col as f64) * (cell_w + gap);
                    let cy =
                        LETTER_H_PT - margin - ((row + 1) as f64) * cell_h - (row as f64) * gap;
                    if slides_per_page == PdfHandoutCount::Three {
                        let slide_box_w = cell_w * 0.52;
                        emit_scaled_slide_into_box(
                            &mut page_stream,
                            s_stream,
                            w_pt,
                            h_pt,
                            cx,
                            cy,
                            slide_box_w,
                            cell_h,
                            frame_slides,
                            opts.color_mode,
                        );
                        // Emit 5 ruled horizontal writing lines to the right of the slide.
                        let lx0 = cx + slide_box_w + 18.0;
                        let lx1 = cx + cell_w;
                        let (lr, lg, lb) = opts.color_mode.map_rgb_color(RgbColor {
                            r: 180,
                            g: 185,
                            b: 195,
                        });
                        for li in 0..5 {
                            let ly = cy + cell_h - 24.0 - (li as f64) * ((cell_h - 36.0) / 4.0);
                            let _ = writeln!(
                                page_stream,
                                "q {:.4} {:.4} {:.4} RG 0.500 w {:.3} {:.3} m {:.3} {:.3} l S Q",
                                lr, lg, lb, lx0, ly, lx1, ly
                            );
                        }
                    } else {
                        emit_scaled_slide_into_box(
                            &mut page_stream,
                            s_stream,
                            w_pt,
                            h_pt,
                            cx,
                            cy,
                            cell_w,
                            cell_h,
                            frame_slides,
                            opts.color_mode,
                        );
                    }
                }
                combined_imgs.sort_unstable();
                combined_imgs.dedup();
                built_pages.push(BuiltPdfPage {
                    width_pt: LETTER_W_PT,
                    height_pt: LETTER_H_PT,
                    stream: page_stream,
                    used_imgs: combined_imgs,
                    alpha_reg: combined_alpha,
                });
            }
        }
    }

    // Assemble indirect objects deterministically:
    // 1 = Catalog, 2 = Pages, 3 = Info, then optional Type0 Searchable Font + ToUnicode CMap,
    // then embedded TrueType subset Type0 fonts (/FT1..), then Image/SMask XObjects,
    // then per-page Content + ExtGState + Page dicts.
    let mut bodies: Vec<Vec<u8>> = Vec::new();
    bodies.push(Vec::new()); // 1: Catalog
    bodies.push(Vec::new()); // 2: Pages
    bodies.push(
        format!(
            "<< /Title ({}) /Author ({}) /Producer (pptx5 pure-Rust PDF 1.7) >>",
            escape_pdf_str(&opts.title),
            escape_pdf_str(&opts.author)
        )
        .into_bytes(),
    ); // 3: Info

    let font_f0_obj_id = if !unicode_reg.is_empty() {
        let cmap_bytes = unicode_reg.build_tounicode_cmap();
        let cmap_obj_id = bodies.len() + 1;
        let mut cmap_body = format!("<< /Length {} >>\nstream\n", cmap_bytes.len()).into_bytes();
        cmap_body.extend_from_slice(&cmap_bytes);
        cmap_body.extend_from_slice(b"\nendstream");
        bodies.push(cmap_body);

        let fd_obj_id = bodies.len() + 1;
        bodies.push(
            b"<< /Type /FontDescriptor /FontName /Helvetica /Flags 32 /FontBBox [-166 -225 1000 931] /ItalicAngle 0 /Ascent 718 /Descent -207 /CapHeight 718 /StemV 88 >>".to_vec(),
        );

        let widths_arr = unicode_reg.build_cid_widths_array();
        let cid_obj_id = bodies.len() + 1;
        bodies.push(
            format!(
                "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /Helvetica /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor {} 0 R /DW 600 /W {} >>",
                fd_obj_id, widths_arr
            )
            .into_bytes(),
        );

        let type0_obj_id = bodies.len() + 1;
        bodies.push(
            format!(
                "<< /Type /Font /Subtype /Type0 /BaseFont /Helvetica /Encoding /Identity-H /DescendantFonts [{} 0 R] /ToUnicode {} 0 R >>",
                cid_obj_id, cmap_obj_id
            )
            .into_bytes(),
        );
        Some(type0_obj_id)
    } else {
        None
    };

    // Emit embedded TrueType subset fonts (`/FontFile2` + `/ToUnicode` + `/FontDescriptor` + `/CIDFontType2` + `/Type0`).
    let mut subset_font_obj_ids: Vec<(String, usize)> = Vec::new();
    if let Some(ref cat) = subset_catalog {
        for ef in &cat.fonts {
            let ttf_raw_len = ef.subset.ttf_bytes.len();
            let font_file_obj_id = bodies.len() + 1;
            match zlib_compress(&ef.subset.ttf_bytes) {
                Ok(compressed) => {
                    let mut ff = format!(
                        "<< /Length {} /Length1 {} /Filter /FlateDecode >>\nstream\n",
                        compressed.len(),
                        ttf_raw_len
                    )
                    .into_bytes();
                    ff.extend_from_slice(&compressed);
                    ff.extend_from_slice(b"\nendstream");
                    bodies.push(ff);
                }
                Err(_) => {
                    let mut ff = format!(
                        "<< /Length {} /Length1 {} >>\nstream\n",
                        ttf_raw_len, ttf_raw_len
                    )
                    .into_bytes();
                    ff.extend_from_slice(&ef.subset.ttf_bytes);
                    ff.extend_from_slice(b"\nendstream");
                    bodies.push(ff);
                }
            }

            let cmap_obj_id = bodies.len() + 1;
            let cmap_bytes = &ef.subset.tounicode_cmap;
            let mut cmap_body =
                format!("<< /Length {} >>\nstream\n", cmap_bytes.len()).into_bytes();
            cmap_body.extend_from_slice(cmap_bytes);
            cmap_body.extend_from_slice(b"\nendstream");
            bodies.push(cmap_body);

            let bb = ef.subset.bbox_1000;
            let fd_obj_id = bodies.len() + 1;
            bodies.push(
                format!(
                    "<< /Type /FontDescriptor /FontName /{} /Flags 32 /FontBBox [{} {} {} {}] /ItalicAngle 0 /Ascent {} /Descent {} /CapHeight {} /StemV 80 /FontFile2 {} 0 R >>",
                    ef.base_font_name,
                    bb[0],
                    bb[1],
                    bb[2],
                    bb[3],
                    ef.subset.ascent_1000,
                    ef.subset.descent_1000,
                    ef.subset.ascent_1000,
                    font_file_obj_id
                )
                .into_bytes(),
            );

            let mut w_arr = String::from("[ 0 [");
            for &w in &ef.subset.subset_widths_1000 {
                let _ = write!(w_arr, " {}", w);
            }
            w_arr.push_str(" ] ]");

            let cid_obj_id = bodies.len() + 1;
            bodies.push(
                format!(
                    "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /{} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor {} 0 R /CIDToGIDMap /Identity /DW 1000 /W {} >>",
                    ef.base_font_name, fd_obj_id, w_arr
                )
                .into_bytes(),
            );

            let type0_obj_id = bodies.len() + 1;
            bodies.push(
                format!(
                    "<< /Type /Font /Subtype /Type0 /BaseFont /{} /Encoding /Identity-H /DescendantFonts [{} 0 R] /ToUnicode {} 0 R >>",
                    ef.base_font_name, cid_obj_id, cmap_obj_id
                )
                .into_bytes(),
            );
            subset_font_obj_ids.push((ef.pdf_name.clone(), type0_obj_id));
        }
    }

    let mut img_obj_ids = Vec::with_capacity(images.len());
    for img in &images {
        let smask_obj_id = if let Some(ref alpha_z) = img.alpha_deflated {
            let sid = bodies.len() + 1;
            let mut sm = format!(
                "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
                img.width,
                img.height,
                alpha_z.len()
            )
            .into_bytes();
            sm.extend_from_slice(alpha_z);
            sm.extend_from_slice(b"\nendstream");
            bodies.push(sm);
            Some(sid)
        } else {
            None
        };

        let iid = bodies.len() + 1;
        let smask_entry =
            smask_obj_id.map_or_else(String::new, |sid| format!(" /SMask {} 0 R", sid));
        let mut im_obj = format!(
            "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8{} /Filter /FlateDecode /Length {} >>\nstream\n",
            img.width,
            img.height,
            smask_entry,
            img.rgb_deflated.len()
        )
        .into_bytes();
        im_obj.extend_from_slice(&img.rgb_deflated);
        im_obj.extend_from_slice(b"\nendstream");
        bodies.push(im_obj);
        img_obj_ids.push(iid);
    }

    let mut page_ids = Vec::with_capacity(built_pages.len());
    let mut deferred_pages: Vec<(usize, String)> = Vec::new();
    for page in &built_pages {
        let stream_txt = &page.stream;
        let stream_obj_id = bodies.len() + 1;
        if opts.compress_streams {
            match zlib_compress(stream_txt.as_bytes()) {
                Ok(compressed) => {
                    let mut body = format!(
                        "<< /Length {} /Filter /FlateDecode >>\nstream\n",
                        compressed.len()
                    )
                    .into_bytes();
                    body.extend_from_slice(&compressed);
                    body.extend_from_slice(b"\nendstream");
                    bodies.push(body);
                }
                Err(_) => {
                    let mut body =
                        format!("<< /Length {} >>\nstream\n", stream_txt.len()).into_bytes();
                    body.extend_from_slice(stream_txt.as_bytes());
                    body.extend_from_slice(b"\nendstream");
                    bodies.push(body);
                }
            }
        } else {
            let mut body = format!("<< /Length {} >>\nstream\n", stream_txt.len()).into_bytes();
            body.extend_from_slice(stream_txt.as_bytes());
            body.extend_from_slice(b"\nendstream");
            bodies.push(body);
        }

        let mut res_parts = String::new();
        if font_f0_obj_id.is_some() || !subset_font_obj_ids.is_empty() {
            res_parts.push_str(" /Font <<");
            if let Some(fid) = font_f0_obj_id {
                let _ = write!(res_parts, " /F0 {} 0 R", fid);
            }
            for (fname, fobj) in &subset_font_obj_ids {
                let _ = write!(res_parts, " /{} {} 0 R", fname, fobj);
            }
            res_parts.push_str(" >>");
        }
        if !page.alpha_reg.slots.is_empty() {
            res_parts.push_str(" /ExtGState <<");
            for (alpha_u8, name) in &page.alpha_reg.slots {
                let af = (*alpha_u8 as f64) / 255.0;
                let gs_id = bodies.len() + 1;
                bodies.push(
                    format!("<< /Type /ExtGState /ca {:.4} /CA {:.4} >>", af, af).into_bytes(),
                );
                let _ = write!(res_parts, " /{} {} 0 R", name, gs_id);
            }
            res_parts.push_str(" >>");
        }
        if !page.used_imgs.is_empty() {
            res_parts.push_str(" /XObject <<");
            for &idx in &page.used_imgs {
                let _ = write!(
                    res_parts,
                    " /{} {} 0 R",
                    images[idx].pdf_name, img_obj_ids[idx]
                );
            }
            res_parts.push_str(" >>");
        }

        let page_id = bodies.len() + 1;
        page_ids.push(page_id);
        let page_dict = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.3} {:.3}] /Resources <<{} >> /Contents {} 0 R >>",
            page.width_pt, page.height_pt, res_parts, stream_obj_id
        );
        bodies.push(Vec::new());
        deferred_pages.push((page_id, page_dict));
    }

    let kids: String = page_ids
        .iter()
        .map(|id| format!("{} 0 R", id))
        .collect::<Vec<_>>()
        .join(" ");
    bodies[0] = b"<< /Type /Catalog /Pages 2 0 R >>".to_vec();
    bodies[1] = format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        kids,
        page_ids.len()
    )
    .into_bytes();
    for (pid, dict) in deferred_pages {
        bodies[pid - 1] = dict.into_bytes();
    }

    let mut pdf = Vec::<u8>::with_capacity(32_768);
    pdf.extend_from_slice(b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets = Vec::with_capacity(bodies.len());
    for (idx, body) in bodies.iter().enumerate() {
        offsets.push(pdf.len());
        let header = format!("{} 0 obj\n", idx + 1);
        pdf.extend_from_slice(header.as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
    }

    let xref_offset = pdf.len();
    let total_objs = offsets.len() + 1;
    let _ = writeln!(pdf_str_sink(&mut pdf), "xref\n0 {}", total_objs);
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for off in &offsets {
        let line = format!("{:010} 00000 n \n", off);
        pdf.extend_from_slice(line.as_bytes());
    }
    let trailer = format!(
        "trailer\n<< /Size {} /Root 1 0 R /Info 3 0 R >>\nstartxref\n{}\n%%EOF\n",
        total_objs, xref_offset
    );
    pdf.extend_from_slice(trailer.as_bytes());
    pdf
}

/// Serializes one or more compiled vector slides into a complete, standards-compliant PDF 1.7
/// document with vector Bezier paths and a searchable Unicode text layer (`/ToUnicode` CMap).
pub fn write_vector_pdf_document(
    slide_size: (Emu, Emu),
    slides: &[(RgbColor, Vec<CompiledSceneNode>, PathArena)],
    opts: &PdfVectorExportOptions,
) -> Vec<u8> {
    let empty_media = HashMap::new();
    let payloads: Vec<PdfSlidePayload<'_>> = slides
        .iter()
        .map(|(bg, nodes, arena)| PdfSlidePayload {
            bg_color: *bg,
            bg_fill: FillStyle::solid_opaque(*bg),
            nodes: nodes.as_slice(),
            arena,
            media: &empty_media,
            notes: None,
        })
        .collect();
    write_unified_pdf_document(slide_size, &payloads, opts, None)
}

fn parse_bfchar_cmap(txt: &str) -> BTreeMap<u16, String> {
    let mut map = BTreeMap::new();
    let mut in_bfchar = false;
    for line in txt.lines() {
        let trimmed = line.trim();
        if trimmed.ends_with("beginbfchar") {
            in_bfchar = true;
            continue;
        }
        if trimmed == "endbfchar" {
            in_bfchar = false;
            continue;
        }
        if !in_bfchar {
            continue;
        }
        if let (Some(a0), Some(a1)) = (trimmed.find('<'), trimmed.find('>')) {
            let cid_hex = &trimmed[a0 + 1..a1];
            let rest = &trimmed[a1 + 1..];
            if let (Some(b0), Some(b1)) = (rest.find('<'), rest.find('>')) {
                let u16_hex = &rest[b0 + 1..b1];
                if let Ok(cid) = u16::from_str_radix(cid_hex, 16) {
                    let units: Vec<u16> = u16_hex
                        .as_bytes()
                        .chunks_exact(4)
                        .filter_map(|c| {
                            std::str::from_utf8(c)
                                .ok()
                                .and_then(|h| u16::from_str_radix(h, 16).ok())
                        })
                        .collect();
                    if let Ok(decoded_str) = String::from_utf16(&units) {
                        map.insert(cid, decoded_str);
                    }
                }
            }
        }
    }
    map
}

/// Pure-Rust helper extracting searchable Unicode text from a `pptx5`-emitted PDF by parsing
/// every `/ToUnicode` CMap (`beginbfchar`, supporting both `/F0` and embedded `/FT*` TrueType
/// subset fonts) and decoding `<HEX> Tj` text operators across streams.
pub fn extract_pdf_searchable_text(pdf_bytes: &[u8]) -> String {
    let mut obj_streams: BTreeMap<usize, Vec<u8>> = BTreeMap::new();
    let mut obj_dicts: BTreeMap<usize, String> = BTreeMap::new();
    let mut content_streams: Vec<Vec<u8>> = Vec::new();

    // Parse top-level `N 0 obj ... endobj` blocks.
    let mut pos = 0usize;
    while let Some(rel) = find_subslice(&pdf_bytes[pos..], b" 0 obj\n") {
        let obj_marker = pos + rel;
        let num_start = pdf_bytes[..obj_marker]
            .iter()
            .rposition(|&b| !b.is_ascii_digit())
            .map(|i| i + 1)
            .unwrap_or(0);
        let obj_id = std::str::from_utf8(&pdf_bytes[num_start..obj_marker])
            .ok()
            .and_then(|s| s.parse::<usize>().ok());
        let body_start = obj_marker + 7;
        let Some(end_rel) = find_subslice(&pdf_bytes[body_start..], b"\nendobj") else {
            break;
        };
        let body = &pdf_bytes[body_start..body_start + end_rel];
        if let Some(id) = obj_id {
            if let Some(st_rel) = find_subslice(body, b"stream\n") {
                let dict_slice = &body[..st_rel];
                let is_flate = find_subslice(dict_slice, b"/FlateDecode").is_some();
                let is_image = find_subslice(dict_slice, b"/Subtype /Image").is_some();
                let is_font_file = find_subslice(dict_slice, b"/Length1 ").is_some();
                let data_start = st_rel + 7;
                if let Some(es_rel) = find_subslice(&body[data_start..], b"\nendstream") {
                    if !is_image && !is_font_file {
                        let raw_stream = &body[data_start..data_start + es_rel];
                        let decoded = if is_flate {
                            zlib_decompress(raw_stream, 32 * 1024 * 1024).unwrap_or_default()
                        } else {
                            raw_stream.to_vec()
                        };
                        if !decoded.is_empty() {
                            obj_streams.insert(id, decoded.clone());
                            content_streams.push(decoded);
                        }
                    }
                }
            } else if let Ok(dict_str) = std::str::from_utf8(body) {
                obj_dicts.insert(id, dict_str.to_string());
            }
        }
        pos = body_start + end_rel + 7;
    }

    // 1. Parse /ToUnicode CMap streams keyed by object ID.
    let mut cmap_by_obj: BTreeMap<usize, BTreeMap<u16, String>> = BTreeMap::new();
    let mut merged_fallback_cmap: BTreeMap<u16, String> = BTreeMap::new();
    for (&obj_id, st) in &obj_streams {
        if let Ok(txt) = std::str::from_utf8(st) {
            if txt.contains("beginbfchar") {
                let parsed = parse_bfchar_cmap(txt);
                for (k, v) in &parsed {
                    merged_fallback_cmap.entry(*k).or_insert_with(|| v.clone());
                }
                cmap_by_obj.insert(obj_id, parsed);
            }
        }
    }

    // 2. Map Type0 font object ID -> ToUnicode CMap object ID, and font resource name (/F0, /FT1) -> CMap.
    let mut type0_to_cmap: BTreeMap<usize, usize> = BTreeMap::new();
    for (&obj_id, dict) in &obj_dicts {
        if let Some(tu_pos) = dict.find("/ToUnicode ") {
            let tail = &dict[tu_pos + 11..];
            if let Some(num) = tail
                .split_ascii_whitespace()
                .next()
                .and_then(|s| s.parse::<usize>().ok())
            {
                type0_to_cmap.insert(obj_id, num);
            }
        }
    }
    let mut font_name_to_cmap: BTreeMap<String, usize> = BTreeMap::new();
    for dict in obj_dicts.values() {
        if let Some(fpos) = dict.find("/Font <<") {
            let tail = &dict[fpos + 8..];
            let end = tail.find(">>").unwrap_or(tail.len());
            let tokens: Vec<&str> = tail[..end].split_ascii_whitespace().collect();
            let mut i = 0usize;
            while i + 3 < tokens.len() {
                if tokens[i].starts_with('/') && tokens[i + 2] == "0" && tokens[i + 3] == "R" {
                    if let Ok(fobj) = tokens[i + 1].parse::<usize>() {
                        if let Some(&cmap_id) = type0_to_cmap.get(&fobj) {
                            font_name_to_cmap.insert(tokens[i].to_string(), cmap_id);
                        }
                    }
                    i += 4;
                } else {
                    i += 1;
                }
            }
        }
    }

    // 3. Decode `<HEX> Tj` text operators across page content streams using active font's CMap.
    let mut extracted = String::new();
    for st in &content_streams {
        let Ok(txt) = std::str::from_utf8(st) else {
            continue;
        };
        if txt.contains("beginbfchar") || !txt.contains(" Tj") {
            continue;
        }
        let mut active_font = String::from("/F0");
        for line in txt.lines() {
            if let Some(tf_pos) = line.find(" Tf") {
                if let Some(slash) = line[..tf_pos].rfind('/') {
                    if let Some(name) = line[slash..tf_pos].split_ascii_whitespace().next() {
                        active_font = name.to_string();
                    }
                }
            }
            if let Some(tj_pos) = line.find("> Tj") {
                if let Some(lt_pos) = line[..tj_pos].rfind('<') {
                    let hex = &line[lt_pos + 1..tj_pos];
                    let cmap = font_name_to_cmap
                        .get(&active_font)
                        .and_then(|id| cmap_by_obj.get(id))
                        .unwrap_or(&merged_fallback_cmap);
                    if !extracted.is_empty() {
                        extracted.push('\n');
                    }
                    for chunk in hex.as_bytes().chunks_exact(4) {
                        if let Ok(h) = std::str::from_utf8(chunk) {
                            if let Ok(cid) = u16::from_str_radix(h, 16) {
                                if let Some(s) = cmap.get(&cid) {
                                    extracted.push_str(s);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    extracted
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

struct VecByteWriter<'a>(&'a mut Vec<u8>);

fn pdf_str_sink(v: &mut Vec<u8>) -> VecByteWriter<'_> {
    VecByteWriter(v)
}

impl std::fmt::Write for VecByteWriter<'_> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0.extend_from_slice(s.as_bytes());
        Ok(())
    }
}

fn escape_pdf_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            _ => out.push(' '),
        }
    }
    out
}
