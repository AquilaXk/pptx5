//! DOM-free Phase 4 SVG Renderer supporting nested group affine matrices,
//! multi-subpath 3D shading, outer drop shadows, linear/radial gradients,
//! 64-bit 8x8 pattern bitboards, cropped base64 media blips, dashed strokes,
//! arrowhead markers, positioned rich text spans, decorations, XSS-safe hyperlinks,
//! and Phase 4 DrawingML Tables (`CompiledTable`) & SmartArt diagrams.

use pptx5_geom::{PathArena, SubpathShade};
use pptx5_layout::{CompiledTextLayout, DecorationKind};
use pptx5_model::{
    sample_pattern_bit, ArrowEndKind, Emu, FillStyle, GradientKind, PackedRgba, RgbColor,
    RunPropMask, StrokeStyle, EMU_PER_PX_96DPI,
};
use pptx5_query::{ChartPrimitive, CompiledChart, CompiledSceneNode, CompiledTable};
use pptx5_xml::{escape_xml_attr, escape_xml_text};
use std::collections::HashMap;
use std::f64::consts::PI;

const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn encode_base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(((bytes.len() + 2) / 3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(B64_TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64_TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn shaded_rgb_hex(c: RgbColor, alpha: u8, shade: SubpathShade) -> (String, f64) {
    let p = PackedRgba::from_rgb(c, alpha).apply_subpath_shade(shade);
    (
        format!("#{:02X}{:02X}{:02X}", p.r(), p.g(), p.b()),
        (p.a() as f64) / 255.0,
    )
}

fn resolve_svg_box_fill(
    fill: &FillStyle,
    shade: SubpathShade,
    defs: &mut String,
    def_seq: &mut u32,
) -> Option<(String, String)> {
    match fill {
        FillStyle::None | FillStyle::GroupInherited | FillStyle::Blip(_) => None,
        FillStyle::Solid { color, alpha } => {
            let (hex, op) = shaded_rgb_hex(*color, *alpha, shade);
            let op_str = if (op - 1.0).abs() > 0.004 {
                format!(" fill-opacity=\"{:.3}\"", op)
            } else {
                String::new()
            };
            Some((hex, op_str))
        }
        FillStyle::Gradient { stops, kind } => {
            *def_seq += 1;
            let gid = format!("pp5_grad_{}", *def_seq);
            match *kind {
                GradientKind::Linear { angle_60k, .. }
                | GradientKind::TiledLinear { angle_60k, .. } => {
                    let rad = ((angle_60k as f64) / 60_000.0) * (PI / 180.0);
                    let x1 = 50.0 - 50.0 * rad.cos();
                    let y1 = 50.0 - 50.0 * rad.sin();
                    let x2 = 50.0 + 50.0 * rad.cos();
                    let y2 = 50.0 + 50.0 * rad.sin();
                    defs.push_str(&format!(
                        "<linearGradient id=\"{}\" x1=\"{:.1}%\" y1=\"{:.1}%\" x2=\"{:.1}%\" y2=\"{:.1}%\">",
                        gid, x1, y1, x2, y2
                    ));
                    for st in stops {
                        let (hex, op) = shaded_rgb_hex(st.color, st.alpha, shade);
                        defs.push_str(&format!(
                            "<stop offset=\"{:.2}%\" stop-color=\"{}\" stop-opacity=\"{:.3}\"/>",
                            (st.pos_100k as f64) / 1000.0,
                            hex,
                            op
                        ));
                    }
                    defs.push_str("</linearGradient>");
                }
                GradientKind::PathRect {
                    left_100k,
                    top_100k,
                    right_100k,
                    bottom_100k,
                } => {
                    let cx = ((left_100k + (100_000 - right_100k)) as f64) / 2000.0;
                    let cy = ((top_100k + (100_000 - bottom_100k)) as f64) / 2000.0;
                    defs.push_str(&format!(
                        "<radialGradient id=\"{}\" cx=\"{:.1}%\" cy=\"{:.1}%\" r=\"72%\">",
                        gid, cx, cy
                    ));
                    for st in stops {
                        let (hex, op) = shaded_rgb_hex(st.color, st.alpha, shade);
                        defs.push_str(&format!(
                            "<stop offset=\"{:.2}%\" stop-color=\"{}\" stop-opacity=\"{:.3}\"/>",
                            (st.pos_100k as f64) / 1000.0,
                            hex,
                            op
                        ));
                    }
                    defs.push_str("</radialGradient>");
                }
                GradientKind::TiledPathRect { fill_to_rect, .. } => {
                    let cx = ((fill_to_rect.left_100k + (100_000 - fill_to_rect.right_100k))
                        as f64)
                        / 2000.0;
                    let cy = ((fill_to_rect.top_100k + (100_000 - fill_to_rect.bottom_100k))
                        as f64)
                        / 2000.0;
                    defs.push_str(&format!(
                        "<radialGradient id=\"{}\" cx=\"{:.1}%\" cy=\"{:.1}%\" r=\"72%\">",
                        gid, cx, cy
                    ));
                    for st in stops {
                        let (hex, op) = shaded_rgb_hex(st.color, st.alpha, shade);
                        defs.push_str(&format!(
                            "<stop offset=\"{:.2}%\" stop-color=\"{}\" stop-opacity=\"{:.3}\"/>",
                            (st.pos_100k as f64) / 1000.0,
                            hex,
                            op
                        ));
                    }
                    defs.push_str("</radialGradient>");
                }
                GradientKind::Radial {
                    center_x_100k,
                    center_y_100k,
                } => {
                    defs.push_str(&format!(
                        "<radialGradient id=\"{}\" cx=\"{:.1}%\" cy=\"{:.1}%\" r=\"70%\">",
                        gid,
                        (center_x_100k as f64) / 1000.0,
                        (center_y_100k as f64) / 1000.0
                    ));
                    for st in stops {
                        let (hex, op) = shaded_rgb_hex(st.color, st.alpha, shade);
                        defs.push_str(&format!(
                            "<stop offset=\"{:.2}%\" stop-color=\"{}\" stop-opacity=\"{:.3}\"/>",
                            (st.pos_100k as f64) / 1000.0,
                            hex,
                            op
                        ));
                    }
                    defs.push_str("</radialGradient>");
                }
                GradientKind::FocalCircle { fill_to_rect, .. } => {
                    let cx = ((fill_to_rect.left_100k + (100_000 - fill_to_rect.right_100k))
                        as f64)
                        / 2000.0;
                    let cy = ((fill_to_rect.top_100k + (100_000 - fill_to_rect.bottom_100k))
                        as f64)
                        / 2000.0;
                    defs.push_str(&format!(
                        "<radialGradient id=\"{}\" cx=\"{:.1}%\" cy=\"{:.1}%\" r=\"100%\">",
                        gid, cx, cy
                    ));
                    for st in stops {
                        let (hex, op) = shaded_rgb_hex(st.color, st.alpha, shade);
                        defs.push_str(&format!(
                            "<stop offset=\"{:.2}%\" stop-color=\"{}\" stop-opacity=\"{:.3}\"/>",
                            (st.pos_100k as f64) / 1000.0,
                            hex,
                            op
                        ));
                    }
                    defs.push_str("</radialGradient>");
                }
            }
            Some((format!("url(#{})", gid), String::new()))
        }
        FillStyle::Pattern {
            bitboard_8x8,
            fg,
            bg,
            ..
        } => {
            *def_seq += 1;
            let pid = format!("pp5_pat_{}", *def_seq);
            let (fg_hex, _) = shaded_rgb_hex(*fg, 255, shade);
            let (bg_hex, _) = shaded_rgb_hex(*bg, 255, shade);
            defs.push_str(&format!(
                "<pattern id=\"{}\" width=\"8\" height=\"8\" patternUnits=\"userSpaceOnUse\">",
                pid
            ));
            defs.push_str(&format!(
                "<rect width=\"8\" height=\"8\" fill=\"{}\"/>",
                bg_hex
            ));
            for py in 0..8u32 {
                for px in 0..8u32 {
                    if sample_pattern_bit(*bitboard_8x8, px, py) {
                        defs.push_str(&format!(
                            "<rect x=\"{}\" y=\"{}\" width=\"1\" height=\"1\" fill=\"{}\"/>",
                            px, py, fg_hex
                        ));
                    }
                }
            }
            defs.push_str("</pattern>");
            Some((format!("url(#{})", pid), String::new()))
        }
    }
}

fn append_text_layout_svg(
    body: &mut String,
    tl: &CompiledTextLayout,
    scale: f64,
    raw_media_map: &HashMap<String, (String, Vec<u8>)>,
) {
    for pb in &tl.pic_bullets {
        if let Some((mime, raw_bytes)) = raw_media_map.get(&pb.rel_id) {
            let b64 = encode_base64(raw_bytes);
            body.push_str(&format!(
                "<image x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" href=\"data:{};base64,{}\"/>",
                pb.x_emu * scale,
                pb.y_emu * scale,
                (pb.w_emu * scale).max(1.0),
                (pb.h_emu * scale).max(1.0),
                mime,
                b64
            ));
        }
    }
    for q in &tl.quads {
        if q.kind == DecorationKind::Highlight {
            body.push_str(&format!(
                "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\"/>",
                q.x_emu * scale,
                q.y_emu * scale,
                (q.w_emu * scale).max(0.8),
                (q.h_emu * scale).max(0.8),
                q.color.to_css_hex()
            ));
        }
    }

    for sp in &tl.svg_spans {
        let x_px = sp.x_emu * scale;
        let y_px = sp.y_emu * scale;
        let sz_px = (sp.font_size_emu * scale).max(4.0);
        let weight = if sp.bold { "bold" } else { "normal" };
        let style_attr = if sp.italic {
            " font-style=\"italic\""
        } else {
            ""
        };
        let rot_attr = if sp.rotate_deg.abs() > 0.01 {
            format!(
                " transform=\"rotate({:.2} {:.2} {:.2})\"",
                sp.rotate_deg, x_px, y_px
            )
        } else {
            String::new()
        };
        let text_el = format!(
            "<text xml:space=\"preserve\" x=\"{:.2}\" y=\"{:.2}\" font-family=\"{}\" font-size=\"{:.2}\" font-weight=\"{}\"{}{} fill=\"{}\">{}</text>",
            x_px,
            y_px,
            escape_xml_attr(&sp.font_family),
            sz_px,
            weight,
            style_attr,
            rot_attr,
            sp.color.to_css_hex(),
            escape_xml_text(&sp.text)
        );
        if let Some(ref url) = sp.hyperlink_url {
            body.push_str(&format!(
                "<a href=\"{}\" rel=\"noopener noreferrer\">{}</a>",
                escape_xml_attr(url),
                text_el
            ));
        } else {
            body.push_str(&text_el);
        }
    }

    for q in &tl.quads {
        if q.kind != DecorationKind::Highlight {
            body.push_str(&format!(
                "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\"/>",
                q.x_emu * scale,
                q.y_emu * scale,
                (q.w_emu * scale).max(0.8),
                (q.h_emu * scale).max(0.8),
                q.color.to_css_hex()
            ));
        }
    }

    for mp in &tl.svg_math_paths {
        let mut d = String::new();
        for &(op, ref c) in &mp.cmds {
            match op {
                'M' => d.push_str(&format!("M {:.2} {:.2} ", c[0] * scale, c[1] * scale)),
                'L' => d.push_str(&format!("L {:.2} {:.2} ", c[0] * scale, c[1] * scale)),
                'C' => d.push_str(&format!(
                    "C {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} ",
                    c[0] * scale,
                    c[1] * scale,
                    c[2] * scale,
                    c[3] * scale,
                    c[4] * scale,
                    c[5] * scale
                )),
                _ => {}
            }
        }
        if !d.is_empty() {
            body.push_str(&format!(
                "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{:.2}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
                d.trim(),
                mp.color.to_css_hex(),
                (mp.stroke_width_emu * scale).max(1.0)
            ));
        }
    }
}

fn append_svg_stroke_line(
    body: &mut String,
    x0_px: f64,
    y0_px: f64,
    x1_px: f64,
    y1_px: f64,
    st: &StrokeStyle,
) {
    let sw = st.width.to_px().max(1.0);
    let mut attrs = format!(
        " stroke=\"{}\" stroke-width=\"{:.2}\" stroke-linecap=\"square\"",
        st.color.to_css_hex(),
        sw
    );
    if st.alpha < 255 {
        attrs.push_str(&format!(
            " stroke-opacity=\"{:.3}\"",
            (st.alpha as f64) / 255.0
        ));
    }
    if let Some(da) = st.dash.svg_dasharray(sw) {
        attrs.push_str(&format!(" stroke-dasharray=\"{}\"", da));
    }
    body.push_str(&format!(
        "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\"{}/>",
        x0_px, y0_px, x1_px, y1_px, attrs
    ));
}

fn render_table_node_svg(
    node: &CompiledSceneNode,
    tbl: &CompiledTable,
    scale: f64,
    raw_media_map: &HashMap<String, (String, Vec<u8>)>,
    defs: &mut String,
    body: &mut String,
    def_seq: &mut u32,
) {
    let matrix = node.world_affine.to_svg_matrix(scale);
    body.push_str(&format!(
        "<g data-shape-id=\"{}\" data-name=\"{}\" data-preset=\"table\" transform=\"{}\">",
        node.id,
        escape_xml_attr(&node.name),
        matrix
    ));

    if let Some((fill_attr, op_attr)) =
        resolve_svg_box_fill(&tbl.table_bg, SubpathShade::Norm, defs, def_seq)
    {
        body.push_str(&format!(
            "<rect x=\"0\" y=\"0\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\"{}/>",
            (tbl.total_w_emu as f64) * scale,
            (tbl.total_h_emu as f64) * scale,
            fill_attr,
            op_attr
        ));
    }

    for cell in &tbl.cells {
        let cx = (cell.x_emu as f64) * scale;
        let cy = (cell.y_emu as f64) * scale;
        let cw = (cell.w_emu as f64) * scale;
        let ch = (cell.h_emu as f64) * scale;

        body.push_str(&format!(
            "<g data-row=\"{}\" data-col=\"{}\" transform=\"translate({:.2} {:.2})\">",
            cell.row, cell.col, cx, cy
        ));
        if let Some((fill_attr, op_attr)) =
            resolve_svg_box_fill(&cell.fill, SubpathShade::Norm, defs, def_seq)
        {
            body.push_str(&format!(
                "<rect x=\"0\" y=\"0\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\"{}/>",
                cw, ch, fill_attr, op_attr
            ));
        }
        if let Some(ref st) = cell.diag_tl_to_br {
            append_svg_stroke_line(body, 0.0, 0.0, cw, ch, st);
        }
        if let Some(ref st) = cell.diag_bl_to_tr {
            append_svg_stroke_line(body, 0.0, ch, cw, 0.0, st);
        }
        if let Some(ref tl) = cell.text_layout {
            append_text_layout_svg(body, tl, scale, raw_media_map);
        }
        body.push_str("</g>");
    }

    for seg in &tbl.border_segments {
        append_svg_stroke_line(
            body,
            (seg.x0_emu as f64) * scale,
            (seg.y0_emu as f64) * scale,
            (seg.x1_emu as f64) * scale,
            (seg.y1_emu as f64) * scale,
            &seg.stroke,
        );
    }

    body.push_str("</g>");
}

fn render_chart_node_svg(
    node: &CompiledSceneNode,
    chart: &CompiledChart,
    arena: &PathArena,
    scale: f64,
    raw_media_map: &HashMap<String, (String, Vec<u8>)>,
    defs: &mut String,
    body: &mut String,
    def_seq: &mut u32,
) {
    let matrix = node.world_affine.to_svg_matrix(scale);
    body.push_str(&format!(
        "<g data-shape-id=\"{}\" data-name=\"{}\" data-preset=\"chart\" transform=\"{}\">",
        node.id,
        escape_xml_attr(&node.name),
        matrix
    ));

    for prim in &chart.primitives {
        match prim {
            ChartPrimitive::Path {
                path_ref,
                ref fill,
                ref stroke,
            } => {
                for &span in arena.subpaths_of(*path_ref) {
                    let d = arena.format_subpath_svg(span, scale);
                    if d.is_empty() {
                        continue;
                    }
                    let shade = span.flags.shade();
                    let fill_rule = if span.flags.is_even_odd() {
                        " fill-rule=\"evenodd\""
                    } else {
                        ""
                    };
                    let (fill_attr, op_attr) = if shade == SubpathShade::None {
                        ("none".to_string(), String::new())
                    } else {
                        resolve_svg_box_fill(fill, shade, defs, def_seq)
                            .unwrap_or_else(|| ("none".to_string(), String::new()))
                    };
                    let mut stroke_attrs = String::from(" stroke=\"none\" stroke-width=\"0\"");
                    if span.flags.is_stroked() {
                        if let Some(ref st) = stroke {
                            let sw = st.width.to_px().max(1.0);
                            stroke_attrs = format!(
                                " stroke=\"{}\" stroke-width=\"{:.2}\"",
                                st.color.to_css_hex(),
                                sw
                            );
                            if st.alpha < 255 {
                                stroke_attrs.push_str(&format!(
                                    " stroke-opacity=\"{:.3}\"",
                                    (st.alpha as f64) / 255.0
                                ));
                            }
                            if let Some(da) = st.dash.svg_dasharray(sw) {
                                stroke_attrs.push_str(&format!(" stroke-dasharray=\"{}\"", da));
                            }
                        }
                    }
                    body.push_str(&format!(
                        "<path d=\"{}\" fill=\"{}\"{}{}{}/>",
                        d, fill_attr, op_attr, fill_rule, stroke_attrs
                    ));
                }
            }
            ChartPrimitive::Text {
                x_emu,
                y_emu,
                ref layout,
            } => {
                body.push_str(&format!(
                    "<g transform=\"translate({:.2} {:.2})\">",
                    (*x_emu as f64) * scale,
                    (*y_emu as f64) * scale
                ));
                append_text_layout_svg(body, layout, scale, raw_media_map);
                body.push_str("</g>");
            }
        }
    }

    body.push_str("</g>");
}

pub fn render_compiled_scene_to_svg(
    slide_size: (Emu, Emu),
    background: RgbColor,
    nodes: &[CompiledSceneNode],
    arena: &PathArena,
    raw_media_map: &HashMap<String, (String, Vec<u8>)>,
) -> String {
    let scale = 1.0 / (EMU_PER_PX_96DPI as f64);
    let w_px = slide_size.0.to_px();
    let h_px = slide_size.1.to_px();

    let mut defs = String::new();
    let mut body = String::new();
    let mut def_seq: u32 = 0;

    for node in nodes {
        if let Some(ref tbl) = node.table {
            render_table_node_svg(
                node,
                tbl,
                scale,
                raw_media_map,
                &mut defs,
                &mut body,
                &mut def_seq,
            );
            continue;
        }
        if let Some(ref chart) = node.chart {
            render_chart_node_svg(
                node,
                chart,
                arena,
                scale,
                raw_media_map,
                &mut defs,
                &mut body,
                &mut def_seq,
            );
            continue;
        }

        let pref = match node.path_ref {
            Some(p) => p,
            None => continue,
        };
        let filter_attr = if let Some(ref shdw) = node.shadow {
            def_seq += 1;
            let fid = format!("pp5_shdw_{}", def_seq);
            let dir_rad = ((shdw.dir_60k as f64) / 60_000.0) * (PI / 180.0);
            let dist_px = shdw.dist.to_px();
            let dx = dist_px * dir_rad.cos();
            let dy = dist_px * dir_rad.sin();
            let std_dev = shdw.blur_rad.to_px() * 0.52;
            defs.push_str(&format!(
                "<filter id=\"{}\" x=\"-25%\" y=\"-25%\" width=\"150%\" height=\"150%\"><feDropShadow dx=\"{:.2}\" dy=\"{:.2}\" stdDeviation=\"{:.2}\" flood-color=\"{}\" flood-opacity=\"{:.3}\"/></filter>",
                fid,
                dx,
                dy,
                std_dev,
                shdw.color.to_css_hex(),
                (shdw.alpha as f64) / 255.0
            ));
            format!(" filter=\"url(#{})\"", fid)
        } else {
            String::new()
        };

        let matrix = node.world_affine.to_svg_matrix(scale);
        body.push_str(&format!(
            "<g data-shape-id=\"{}\" data-name=\"{}\" data-preset=\"{}\" transform=\"{}\"{}>",
            node.id,
            escape_xml_attr(&node.name),
            escape_xml_attr(&node.preset_name),
            matrix,
            filter_attr
        ));

        let lw = node.local_size.0.to_px().max(1.0);
        let lh = node.local_size.1.to_px().max(1.0);

        for &span in arena.subpaths_of(pref) {
            let d = arena.format_subpath_svg(span, scale);
            if d.is_empty() {
                continue;
            }
            let shade = span.flags.shade();
            let fill_rule = if span.flags.is_even_odd() {
                " fill-rule=\"evenodd\""
            } else {
                ""
            };

            let (fill_attr, fill_opacity_attr, extra_blip) = if shade == SubpathShade::None {
                ("none".to_string(), String::new(), None)
            } else {
                match &node.fill {
                    FillStyle::Blip(blip) => {
                        if let Some((mime, raw_bytes)) = raw_media_map.get(&blip.rel_id) {
                            def_seq += 1;
                            let cid = format!("pp5_clip_{}", def_seq);
                            defs.push_str(&format!(
                                "<clipPath id=\"{}\"><path d=\"{}\"{}/></clipPath>",
                                cid, d, fill_rule
                            ));
                            let cl = (blip.crop.left_100k as f64) / 100_000.0;
                            let cr = (blip.crop.right_100k as f64) / 100_000.0;
                            let ct = (blip.crop.top_100k as f64) / 100_000.0;
                            let cb = (blip.crop.bottom_100k as f64) / 100_000.0;
                            let vis_w = (1.0 - cl - cr).max(0.01);
                            let vis_h = (1.0 - ct - cb).max(0.01);
                            let img_w = lw / vis_w;
                            let img_h = lh / vis_h;
                            let img_x = -cl * img_w;
                            let img_y = -ct * img_h;
                            let b64 = encode_base64(raw_bytes);
                            let img_tag = format!(
                                "<image clip-path=\"url(#{})\" x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" preserveAspectRatio=\"none\" opacity=\"{:.3}\" href=\"data:{};base64,{}\"/>",
                                cid,
                                img_x,
                                img_y,
                                img_w,
                                img_h,
                                (blip.alpha as f64) / 255.0,
                                mime,
                                b64
                            );
                            ("none".to_string(), String::new(), Some(img_tag))
                        } else {
                            ("none".to_string(), String::new(), None)
                        }
                    }
                    other => match resolve_svg_box_fill(other, shade, &mut defs, &mut def_seq) {
                        Some((fa, oa)) => (fa, oa, None),
                        None => ("none".to_string(), String::new(), None),
                    },
                }
            };

            if let Some(img_el) = extra_blip {
                body.push_str(&img_el);
            }

            let mut stroke_attrs = String::from(" stroke=\"none\" stroke-width=\"0\"");
            if span.flags.is_stroked() {
                if let Some(ref st) = node.stroke {
                    let sw = st.width.to_px().max(1.0);
                    stroke_attrs = format!(
                        " stroke=\"{}\" stroke-width=\"{:.2}\"",
                        st.color.to_css_hex(),
                        sw
                    );
                    if st.alpha < 255 {
                        stroke_attrs.push_str(&format!(
                            " stroke-opacity=\"{:.3}\"",
                            (st.alpha as f64) / 255.0
                        ));
                    }
                    if let Some(da) = st.dash.svg_dasharray(sw) {
                        stroke_attrs.push_str(&format!(" stroke-dasharray=\"{}\"", da));
                    }
                    if st.head_end != ArrowEndKind::None {
                        def_seq += 1;
                        let mid = format!("pp5_mh_{}", def_seq);
                        append_svg_marker(&mut defs, &mid, st.color, true);
                        stroke_attrs.push_str(&format!(" marker-start=\"url(#{})\"", mid));
                    }
                    if st.tail_end != ArrowEndKind::None {
                        def_seq += 1;
                        let mid = format!("pp5_mt_{}", def_seq);
                        append_svg_marker(&mut defs, &mid, st.color, false);
                        stroke_attrs.push_str(&format!(" marker-end=\"url(#{})\"", mid));
                    }
                }
            }

            body.push_str(&format!(
                "<path d=\"{}\" fill=\"{}\"{}{}{}/>",
                d, fill_attr, fill_opacity_attr, fill_rule, stroke_attrs
            ));
        }

        if let Some(ref tl) = node.text_layout {
            append_text_layout_svg(&mut body, tl, scale, raw_media_map);
        } else {
            let mut line_y = 20.0;
            for para in &node.paragraphs {
                let mut line_text = String::new();
                let mut sz_pt = 18.0f64;
                let mut color_css = "#000000".to_string();
                let mut is_bold = false;
                for run in &para.runs {
                    if !run.is_line_break {
                        line_text.push_str(&run.text);
                    }
                    if run.style.mask.has(RunPropMask::FONT_SIZE) {
                        sz_pt = (run.style.font_size_hundredths_pt as f64) / 100.0;
                    }
                    if let Some(c) = run.style.color {
                        color_css = c.to_css_hex();
                    }
                    if run.style.mask.has(RunPropMask::BOLD) && run.style.bold {
                        is_bold = true;
                    }
                }
                if !line_text.is_empty() {
                    let sz_px = sz_pt * (96.0 / 72.0);
                    let weight = if is_bold { "bold" } else { "normal" };
                    body.push_str(&format!(
                        "<text x=\"8.00\" y=\"{:.2}\" font-size=\"{:.2}\" font-weight=\"{}\" fill=\"{}\">{}</text>",
                        line_y,
                        sz_px,
                        weight,
                        color_css,
                        escape_xml_text(&line_text)
                    ));
                    line_y += sz_px * 1.25;
                }
            }
        }
        body.push_str("</g>");
    }

    let mut svg = String::with_capacity(defs.len() + body.len() + 256);
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {:.2} {:.2}\" width=\"{:.0}\" height=\"{:.0}\">",
        w_px, h_px, w_px, h_px
    ));
    if !defs.is_empty() {
        svg.push_str("<defs>");
        svg.push_str(&defs);
        svg.push_str("</defs>");
    }
    svg.push_str(&format!(
        "<rect x=\"0\" y=\"0\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{}\"/>",
        w_px,
        h_px,
        background.to_css_hex()
    ));
    svg.push_str(&body);
    svg.push_str("</svg>");
    svg
}

fn append_svg_marker(defs: &mut String, id: &str, color: RgbColor, is_start: bool) {
    let hex = color.to_css_hex();
    if is_start {
        defs.push_str(&format!(
            "<marker id=\"{}\" viewBox=\"0 0 10 10\" refX=\"1\" refY=\"5\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto\"><path d=\"M 10 0 L 0 5 L 10 10 z\" fill=\"{}\"/></marker>",
            id, hex
        ));
    } else {
        defs.push_str(&format!(
            "<marker id=\"{}\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto\"><path d=\"M 0 0 L 10 5 L 0 10 z\" fill=\"{}\"/></marker>",
            id, hex
        ));
    }
}
