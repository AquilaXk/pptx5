//! Pure-Rust PDF 1.7 Vector Graphics Content-Stream & Document Emitter (`pptx5-engine`):
//! - Direct `PathArena` cubic/quadratic Bezier to PDF path operators (`m`, `l`, `c`, `h`, `f`, `S`, `B`)
//! - Graphics state alpha opacity (`ExtGState` `/ca`/`/CA`) deduplication table
//! - Pure-Rust zlib FlateDecode compressed page content streams
//! - Deterministic PDF 1.7 cross-reference (`xref`) & trailer serializer (zero external crates)

use pptx5_geom::{ArenaPathRef, CmdOpcode, PathArena};
use pptx5_model::{Affine2D, Emu, FillStyle, RgbColor, StrokeStyle};
use pptx5_opc::zlib_compress;
use pptx5_query::CompiledSceneNode;
use std::collections::BTreeMap;
use std::fmt::Write as _;

const EMU_PER_PT_F64: f64 = 12_700.0;

/// Options for pure-Rust PDF 1.7 vector slide export.
#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct PdfVectorExportOptions {
    pub title: String,
    pub author: String,
    pub compress_streams: bool,
}

impl Default for PdfVectorExportOptions {
    fn default() -> Self {
        Self {
            title: "pptx5 Presentation".to_string(),
            author: "pptx5".to_string(),
            compress_streams: true,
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
}

/// Manages deduplicated `/ExtGState` alpha opacity slots for a PDF page stream.
#[derive(Debug, Default)]
struct PdfAlphaRegistry {
    /// alpha_u8 -> resource name (e.g. "GS1")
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

/// Converts a compiled slide scene into a PDF 1.7 content stream with exact vector paths.
fn build_slide_pdf_content_stream(
    slide_w_pt: f64,
    slide_h_pt: f64,
    bg: RgbColor,
    nodes: &[CompiledSceneNode],
    arena: &PathArena,
    alpha_reg: &mut PdfAlphaRegistry,
) -> String {
    let mut s = String::with_capacity(8192);
    // Solid slide background fill
    let _ = writeln!(
        s,
        "q {:.4} {:.4} {:.4} rg 0 0 {:.3} {:.3} re f Q",
        (bg.r as f64) / 255.0,
        (bg.g as f64) / 255.0,
        (bg.b as f64) / 255.0,
        slide_w_pt,
        slide_h_pt
    );

    for node in nodes {
        if let Some(pref) = node.path_ref {
            emit_path_node_pdf(
                &mut s,
                slide_h_pt,
                &node.world_affine,
                pref,
                &node.fill,
                node.stroke.as_ref(),
                arena,
                alpha_reg,
            );
        }
        if let Some(ref tl) = node.text_layout {
            for g in &tl.glyphs {
                let composed = node.world_affine.compose(&g.local_affine_emu);
                let fill = FillStyle::solid_opaque(g.color);
                emit_path_node_pdf(
                    &mut s,
                    slide_h_pt,
                    &composed,
                    g.path_ref,
                    &fill,
                    g.stroke.as_ref(),
                    arena,
                    alpha_reg,
                );
            }
        }
        if let Some(ref chart) = node.chart {
            for prim in &chart.primitives {
                match prim {
                    pptx5_query::ChartPrimitive::Path {
                        path_ref,
                        fill,
                        stroke,
                    } => {
                        emit_path_node_pdf(
                            &mut s,
                            slide_h_pt,
                            &node.world_affine,
                            *path_ref,
                            fill,
                            stroke.as_ref(),
                            arena,
                            alpha_reg,
                        );
                    }
                    pptx5_query::ChartPrimitive::Text {
                        x_emu,
                        y_emu,
                        layout,
                    } => {
                        let offset_aff = Affine2D {
                            m00: 1.0,
                            m01: 0.0,
                            m10: 0.0,
                            m11: 1.0,
                            tx: *x_emu as f64,
                            ty: *y_emu as f64,
                        };
                        let base = node.world_affine.compose(&offset_aff);
                        for g in &layout.glyphs {
                            let composed = base.compose(&g.local_affine_emu);
                            let fill = FillStyle::solid_opaque(g.color);
                            emit_path_node_pdf(
                                &mut s,
                                slide_h_pt,
                                &composed,
                                g.path_ref,
                                &fill,
                                g.stroke.as_ref(),
                                arena,
                                alpha_reg,
                            );
                        }
                    }
                }
            }
        }
    }
    s
}

#[allow(clippy::too_many_arguments)]
fn emit_path_node_pdf(
    out: &mut String,
    slide_h_pt: f64,
    affine: &Affine2D,
    pref: ArenaPathRef,
    fill: &FillStyle,
    stroke: Option<&StrokeStyle>,
    arena: &PathArena,
    alpha_reg: &mut PdfAlphaRegistry,
) {
    let fill_rgb = match fill {
        FillStyle::Solid { color, alpha } if *alpha > 0 => Some((*color, *alpha)),
        FillStyle::Gradient { stops, .. } => stops.first().map(|st| (st.color, st.alpha)),
        FillStyle::Pattern { fg, .. } => Some((*fg, 255)),
        _ => None,
    };
    let has_fill = fill_rgb.is_some();
    let has_stroke = stroke.is_some();
    if !has_fill && !has_stroke {
        return;
    }

    let _ = writeln!(out, "q");
    if let Some((c, a)) = fill_rgb {
        if a < 255 {
            let gs = alpha_reg.ensure_alpha(a);
            let _ = writeln!(out, "/{} gs", gs);
        }
        let _ = writeln!(
            out,
            "{:.4} {:.4} {:.4} rg",
            (c.r as f64) / 255.0,
            (c.g as f64) / 255.0,
            (c.b as f64) / 255.0
        );
    }
    if let Some(st) = stroke {
        let w_pt = ((st.width.0 as f64) / EMU_PER_PT_F64).max(0.25);
        let _ = writeln!(
            out,
            "{:.4} {:.4} {:.4} RG {:.3} w",
            (st.color.r as f64) / 255.0,
            (st.color.g as f64) / 255.0,
            (st.color.b as f64) / 255.0,
            w_pt
        );
    }

    let to_pdf = |lx: f64, ly: f64| -> (f64, f64) {
        let (wx, wy) = affine.apply(lx, ly);
        (wx / EMU_PER_PT_F64, slide_h_pt - wy / EMU_PER_PT_F64)
    };

    let mut emitted_any = false;
    for sp in arena.subpaths_of(pref) {
        let mut cur = (0.0f64, 0.0f64);
        for cmd in arena.cmds_of(*sp) {
            match cmd.opcode {
                CmdOpcode::MoveTo => {
                    let c = arena.coords_at(cmd.coord_offset, 2);
                    let p = to_pdf(c[0], c[1]);
                    cur = p;
                    let _ = writeln!(out, "{:.3} {:.3} m", p.0, p.1);
                    emitted_any = true;
                }
                CmdOpcode::LineTo => {
                    let c = arena.coords_at(cmd.coord_offset, 2);
                    let p = to_pdf(c[0], c[1]);
                    cur = p;
                    let _ = writeln!(out, "{:.3} {:.3} l", p.0, p.1);
                    emitted_any = true;
                }
                CmdOpcode::QuadTo => {
                    // Elevate quadratic Bezier to exact cubic Bezier for PDF `c` operator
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
                    emitted_any = true;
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
                    emitted_any = true;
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
                    emitted_any = true;
                }
                CmdOpcode::Close => {
                    let _ = writeln!(out, "h");
                }
            }
        }
    }

    if emitted_any {
        let op = match (has_fill, has_stroke) {
            (true, true) => "B",
            (true, false) => "f",
            (false, true) => "S",
            (false, false) => "n",
        };
        let _ = writeln!(out, "{}", op);
    }
    let _ = writeln!(out, "Q");
}

/// Serializes one or more compiled vector slides into a complete, standards-compliant PDF 1.7 file.
pub fn write_vector_pdf_document(
    slide_size: (Emu, Emu),
    slides: &[(RgbColor, Vec<CompiledSceneNode>, PathArena)],
    opts: &PdfVectorExportOptions,
) -> Vec<u8> {
    let w_pt = ((slide_size.0 .0.max(12_700) as f64) / EMU_PER_PT_F64).clamp(72.0, 14_400.0);
    let h_pt = ((slide_size.1 .0.max(12_700) as f64) / EMU_PER_PT_F64).clamp(72.0, 14_400.0);

    let mut pdf = Vec::<u8>::with_capacity(16_384);
    pdf.extend_from_slice(b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n");

    let mut offsets: Vec<usize> = Vec::new();
    let mut push_obj = |body: &[u8]| -> usize {
        let obj_id = offsets.len() + 1;
        offsets.push(pdf.len());
        let header = format!("{} 0 obj\n", obj_id);
        pdf.extend_from_slice(header.as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
        obj_id
    };

    // Reserve IDs: 1 = Catalog, 2 = Pages, 3 = Info, then per-slide (Content, ExtGState?, Page)
    let mut page_ids = Vec::with_capacity(slides.len());
    let mut deferred_pages: Vec<(usize, String)> = Vec::new();

    // Object 1: Catalog (placeholder written cleanly via two-stage object assembly)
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

    for (bg, nodes, arena) in slides {
        let mut alpha_reg = PdfAlphaRegistry::default();
        let stream_txt =
            build_slide_pdf_content_stream(w_pt, h_pt, *bg, nodes, arena, &mut alpha_reg);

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

        let mut ext_gstate_dict = String::new();
        if !alpha_reg.slots.is_empty() {
            ext_gstate_dict.push_str(" /ExtGState <<");
            for (alpha_u8, name) in &alpha_reg.slots {
                let af = (*alpha_u8 as f64) / 255.0;
                let gs_id = bodies.len() + 1;
                bodies.push(
                    format!("<< /Type /ExtGState /ca {:.4} /CA {:.4} >>", af, af).into_bytes(),
                );
                let _ = write!(ext_gstate_dict, " /{} {} 0 R", name, gs_id);
            }
            ext_gstate_dict.push_str(" >>");
        }

        let page_id = bodies.len() + 1;
        page_ids.push(page_id);
        let page_dict = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.3} {:.3}] /Resources <<{} >> /Contents {} 0 R >>",
            w_pt, h_pt, ext_gstate_dict, stream_obj_id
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

    for body in &bodies {
        push_obj(body);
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

struct VecByteWriter<'a>(&'a mut Vec<u8>);

fn pdf_str_sink(v: &mut Vec<u8>) -> VecByteWriter<'_> {
    VecByteWriter(v)
}

impl<'a> std::fmt::Write for VecByteWriter<'a> {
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
