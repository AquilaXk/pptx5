//! Pure-Rust Vector Media Rasterizers for SVG (`asvg:svgBlip` / `.svg`),
//! Windows Metafile (`.wmf`, Aldus Placeable & Standard 16-bit GDI),
//! and Enhanced Metafile (`.emf` 32-bit GDI) with zero external crates and 100% safe Rust.

use crate::image_codecs::decode_image_rgba;
use crate::png_codec::DecodedImage;
use crate::{
    build_directed_edges, extrude_stroke_edges, FlattenedContour, PaintShader, RasterSurface,
};
use pptx5_geom::{ArenaPathRef, PathArena, SubpathBuilder, SubpathFlags, SubpathShade};
use pptx5_model::{Affine2D, ArrowEndKind, DashPreset, Emu, PackedRgba, RgbColor, StrokeStyle};
use pptx5_xml::{parse_xml, XmlElement};
use std::f64::consts::PI;

mod emf;
mod wmf;
pub use emf::decode_emf_rgba;
pub(crate) use emf::decode_emf_rgba_sized;
pub use wmf::decode_wmf_rgba;
pub(crate) use wmf::decode_wmf_rgba_sized;

#[derive(Clone, Copy)]
struct SvgStyleState {
    fill: Option<(RgbColor, u8)>,
    stroke: Option<(RgbColor, u8, f64)>,
    even_odd: bool,
    opacity: f64,
    affine: Affine2D,
}

impl Default for SvgStyleState {
    fn default() -> Self {
        Self {
            fill: Some((RgbColor::BLACK, 255)),
            stroke: None,
            even_odd: false,
            opacity: 1.0,
            affine: Affine2D::IDENTITY,
        }
    }
}

pub fn is_likely_svg(data: &[u8]) -> bool {
    let mut i = 0usize;
    if data.starts_with(&[0xEF, 0xBB, 0xBF]) {
        i = 3;
    }
    while i < data.len() && data[i].is_ascii_whitespace() {
        i += 1;
    }
    let tail = &data[i..data.len().min(i + 512)];
    if !tail.starts_with(b"<") {
        return false;
    }
    let s = String::from_utf8_lossy(tail).to_ascii_lowercase();
    s.contains("<svg")
}

pub fn is_wmf_magic(data: &[u8]) -> bool {
    if data.len() < 18 {
        return false;
    }
    if data.len() >= 22 && data[0..4] == [0xD7, 0xCD, 0xC6, 0x9A] {
        return true;
    }
    let ftype = u16::from_le_bytes([data[0], data[1]]);
    let hdr_words = u16::from_le_bytes([data[2], data[3]]);
    let ver = u16::from_le_bytes([data[4], data[5]]);
    (ftype == 1 || ftype == 2) && hdr_words == 9 && (ver == 0x0100 || ver == 0x0300)
}

pub fn is_emf_magic(data: &[u8]) -> bool {
    if data.len() < 88 {
        return false;
    }
    let rtype = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    let sig = u32::from_le_bytes([data[40], data[41], data[42], data[43]]);
    rtype == 1 && sig == 0x464D_4520
}

#[inline]
fn compute_vector_target_dims(aspect: f64, target_max_px: u32) -> (u32, u32) {
    let max_px = target_max_px.clamp(64, 2048);
    let max_f = max_px as f64;
    if aspect >= 1.0 {
        (max_px, ((max_f / aspect).round().max(16.0)) as u32)
    } else {
        (((max_f * aspect).round().max(16.0)) as u32, max_px)
    }
}

pub fn decode_svg_rgba(data: &[u8]) -> Option<DecodedImage> {
    decode_svg_rgba_sized(data, 256)
}

pub fn decode_svg_rgba_sized(data: &[u8], target_max_px: u32) -> Option<DecodedImage> {
    let mut slice = data;
    if slice.starts_with(&[0xEF, 0xBB, 0xBF]) {
        slice = &slice[3..];
    }
    let xml_str = std::str::from_utf8(slice).ok()?;
    let doc = parse_xml(xml_str).ok()?;
    if doc.root.local_name() != "svg" {
        return None;
    }

    let (vb_x, vb_y, vb_w, vb_h) = parse_svg_viewbox(&doc.root);
    let aspect = (vb_w / vb_h.max(1e-6)).clamp(0.1, 10.0);
    let (out_w, out_h) = compute_vector_target_dims(aspect, target_max_px);

    let sx = (out_w as f64) / vb_w.max(1e-6);
    let sy = (out_h as f64) / vb_h.max(1e-6);
    let root_affine = Affine2D {
        m00: sx,
        m01: 0.0,
        m10: 0.0,
        m11: sy,
        tx: -vb_x * sx,
        ty: -vb_y * sy,
    };

    let mut surface = RasterSurface::new(out_w, out_h, PackedRgba::TRANSPARENT);
    let mut init_state = SvgStyleState {
        affine: root_affine,
        ..Default::default()
    };
    apply_svg_element_style(&doc.root, &mut init_state);
    render_svg_children(&doc.root, init_state, &mut surface, 0);

    Some(DecodedImage {
        width: out_w,
        height: out_h,
        pixels: surface.pixels,
    })
}

fn parse_svg_viewbox(root: &XmlElement) -> (f64, f64, f64, f64) {
    if let Some(vb) = root.attr("viewBox").or_else(|| root.attr("viewbox")) {
        let nums = parse_svg_number_list(vb);
        if nums.len() >= 4 && nums[2] > 0.0 && nums[3] > 0.0 {
            return (nums[0], nums[1], nums[2], nums[3]);
        }
    }
    let w = root
        .attr("width")
        .and_then(parse_svg_len)
        .unwrap_or(100.0)
        .max(1.0);
    let h = root
        .attr("height")
        .and_then(parse_svg_len)
        .unwrap_or(100.0)
        .max(1.0);
    (0.0, 0.0, w, h)
}

fn parse_svg_len(s: &str) -> Option<f64> {
    let trimmed = s
        .trim()
        .trim_end_matches("px")
        .trim_end_matches("pt")
        .trim_end_matches('%')
        .trim();
    trimmed.parse::<f64>().ok()
}

fn parse_svg_number_list(s: &str) -> Vec<f64> {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let start = i;
        if bytes[i] == b'+' || bytes[i] == b'-' {
            i += 1;
        }
        let mut saw_dot = false;
        while i < bytes.len() {
            if bytes[i].is_ascii_digit() {
                i += 1;
            } else if bytes[i] == b'.' && !saw_dot {
                saw_dot = true;
                i += 1;
            } else if (bytes[i] == b'e' || bytes[i] == b'E') && i > start {
                i += 1;
                if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
                    i += 1;
                }
            } else {
                break;
            }
        }
        if i > start {
            if let Ok(v) = s[start..i].parse::<f64>() {
                out.push(v);
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    out
}

fn parse_svg_color(raw: &str) -> Option<Option<RgbColor>> {
    let t = raw.trim();
    if t.eq_ignore_ascii_case("none") || t.eq_ignore_ascii_case("transparent") {
        return Some(None);
    }
    if let Some(hex) = t.strip_prefix('#') {
        if hex.len() == 6 {
            return RgbColor::from_hex(hex).map(Some);
        }
        if hex.len() == 3 {
            let mut full = String::with_capacity(6);
            for ch in hex.chars() {
                full.push(ch);
                full.push(ch);
            }
            return RgbColor::from_hex(&full).map(Some);
        }
    }
    let lower = t.to_ascii_lowercase();
    if let Some(inner) = lower.strip_prefix("rgb(").and_then(|x| x.strip_suffix(')')) {
        let nums = parse_svg_number_list(inner);
        if nums.len() >= 3 {
            return Some(Some(RgbColor {
                r: nums[0].round().clamp(0.0, 255.0) as u8,
                g: nums[1].round().clamp(0.0, 255.0) as u8,
                b: nums[2].round().clamp(0.0, 255.0) as u8,
            }));
        }
    }
    let named = match lower.as_str() {
        "black" | "currentcolor" => RgbColor::BLACK,
        "white" => RgbColor::WHITE,
        "red" => RgbColor { r: 255, g: 0, b: 0 },
        "green" => RgbColor { r: 0, g: 128, b: 0 },
        "lime" => RgbColor { r: 0, g: 255, b: 0 },
        "blue" => RgbColor { r: 0, g: 0, b: 255 },
        "yellow" => RgbColor {
            r: 255,
            g: 255,
            b: 0,
        },
        "orange" => RgbColor {
            r: 255,
            g: 165,
            b: 0,
        },
        "purple" => RgbColor {
            r: 128,
            g: 0,
            b: 128,
        },
        "cyan" | "aqua" => RgbColor {
            r: 0,
            g: 255,
            b: 255,
        },
        "magenta" | "fuchsia" => RgbColor {
            r: 255,
            g: 0,
            b: 255,
        },
        "gray" | "grey" => RgbColor {
            r: 128,
            g: 128,
            b: 128,
        },
        "silver" => RgbColor {
            r: 192,
            g: 192,
            b: 192,
        },
        "navy" => RgbColor { r: 0, g: 0, b: 128 },
        "teal" => RgbColor {
            r: 0,
            g: 128,
            b: 128,
        },
        "maroon" => RgbColor { r: 128, g: 0, b: 0 },
        _ => return None,
    };
    Some(Some(named))
}

fn parse_svg_transform(raw: &str) -> Affine2D {
    let mut acc = Affine2D::IDENTITY;
    let mut rest = raw.trim();
    while let Some(open) = rest.find('(') {
        let fn_name = rest[..open].trim().to_ascii_lowercase();
        let after_open = &rest[open + 1..];
        let close = match after_open.find(')') {
            Some(c) => c,
            None => break,
        };
        let args = parse_svg_number_list(&after_open[..close]);
        let m = if fn_name.ends_with("translate") {
            let tx = args.first().copied().unwrap_or(0.0);
            let ty = args.get(1).copied().unwrap_or(0.0);
            Affine2D::translation(tx, ty)
        } else if fn_name.ends_with("scale") {
            let sx = args.first().copied().unwrap_or(1.0);
            let sy = args.get(1).copied().unwrap_or(sx);
            Affine2D::scale(sx, sy)
        } else if fn_name.ends_with("rotate") {
            let deg = args.first().copied().unwrap_or(0.0);
            let rad = deg * (PI / 180.0);
            if args.len() >= 3 {
                let cx = args[1];
                let cy = args[2];
                Affine2D::translation(cx, cy)
                    .compose(&Affine2D::rotation_rad(rad))
                    .compose(&Affine2D::translation(-cx, -cy))
            } else {
                Affine2D::rotation_rad(rad)
            }
        } else if fn_name.ends_with("matrix") && args.len() >= 6 {
            Affine2D {
                m00: args[0],
                m10: args[1],
                m01: args[2],
                m11: args[3],
                tx: args[4],
                ty: args[5],
            }
        } else {
            Affine2D::IDENTITY
        };
        acc = acc.compose(&m);
        rest = after_open[close + 1..].trim();
    }
    acc
}

fn apply_svg_kv(key: &str, val: &str, st: &mut SvgStyleState) {
    match key.trim() {
        "fill" => {
            if let Some(parsed) = parse_svg_color(val) {
                let prev_a = st.fill.map(|(_, a)| a).unwrap_or(255);
                st.fill = parsed.map(|c| (c, prev_a));
            }
        }
        "fill-opacity" => {
            if let Ok(op) = val.trim().parse::<f64>() {
                if let Some((c, _)) = st.fill {
                    st.fill = Some((c, (op.clamp(0.0, 1.0) * 255.0).round() as u8));
                }
            }
        }
        "stroke" => {
            if let Some(parsed) = parse_svg_color(val) {
                let (_, prev_a, prev_w) = st.stroke.unwrap_or((RgbColor::BLACK, 255, 1.0));
                st.stroke = parsed.map(|c| (c, prev_a, prev_w));
            }
        }
        "stroke-width" => {
            if let Some(w) = parse_svg_len(val) {
                if let Some((c, a, _)) = st.stroke {
                    st.stroke = Some((c, a, w.max(0.0)));
                }
            }
        }
        "stroke-opacity" => {
            if let Ok(op) = val.trim().parse::<f64>() {
                if let Some((c, _, w)) = st.stroke {
                    st.stroke = Some((c, (op.clamp(0.0, 1.0) * 255.0).round() as u8, w));
                }
            }
        }
        "opacity" => {
            if let Ok(op) = val.trim().parse::<f64>() {
                st.opacity *= op.clamp(0.0, 1.0);
            }
        }
        "fill-rule" => {
            st.even_odd = val.trim().eq_ignore_ascii_case("evenodd");
        }
        _ => {}
    }
}

fn apply_svg_element_style(el: &XmlElement, st: &mut SvgStyleState) {
    if let Some(xf) = el.attr("transform") {
        st.affine = st.affine.compose(&parse_svg_transform(xf));
    }
    for key in &[
        "fill",
        "fill-opacity",
        "stroke",
        "stroke-width",
        "stroke-opacity",
        "opacity",
        "fill-rule",
    ] {
        if let Some(v) = el.attr(key) {
            apply_svg_kv(key, v, st);
        }
    }
    if let Some(inline_style) = el.attr("style") {
        for decl in inline_style.split(';') {
            if let Some(colon) = decl.find(':') {
                apply_svg_kv(&decl[..colon], &decl[colon + 1..], st);
            }
        }
    }
}

const MAX_SVG_DEPTH: usize = 64;

fn render_svg_children(
    parent: &XmlElement,
    parent_state: SvgStyleState,
    surface: &mut RasterSurface,
    depth: usize,
) {
    if depth >= MAX_SVG_DEPTH {
        return;
    }
    for el in parent.child_elements() {
        let tag = el.local_name();
        if matches!(
            tag,
            "defs" | "clipPath" | "mask" | "style" | "title" | "desc" | "metadata"
        ) {
            continue;
        }
        if el.attr("display") == Some("none") || el.attr("visibility") == Some("hidden") {
            continue;
        }
        let mut st = parent_state;
        apply_svg_element_style(el, &mut st);
        if tag == "g" || tag == "svg" || tag == "a" {
            render_svg_children(el, st, surface, depth + 1);
            continue;
        }

        let mut arena = PathArena::with_capacity(4, 64);
        let flags = if st.even_odd {
            SubpathFlags::even_odd_norm()
        } else {
            SubpathFlags::norm()
        };
        let pref_opt = match tag {
            "path" => el
                .attr("d")
                .map(|d| compile_svg_path_d(d, flags, &mut arena)),
            "rect" => {
                let x = el.attr("x").and_then(parse_svg_len).unwrap_or(0.0);
                let y = el.attr("y").and_then(parse_svg_len).unwrap_or(0.0);
                let w = el.attr("width").and_then(parse_svg_len).unwrap_or(0.0);
                let h = el.attr("height").and_then(parse_svg_len).unwrap_or(0.0);
                if w > 0.0 && h > 0.0 {
                    let start = arena.mark_shape_start();
                    let mut b = arena.begin_subpath(flags);
                    b.rect_loop(x, y, w, h, true);
                    b.finish();
                    Some(arena.finish_shape(start))
                } else {
                    None
                }
            }
            "circle" => {
                let cx = el.attr("cx").and_then(parse_svg_len).unwrap_or(0.0);
                let cy = el.attr("cy").and_then(parse_svg_len).unwrap_or(0.0);
                let r = el.attr("r").and_then(parse_svg_len).unwrap_or(0.0);
                if r > 0.0 {
                    Some(build_ellipse_arena(cx, cy, r, r, flags, &mut arena))
                } else {
                    None
                }
            }
            "ellipse" => {
                let cx = el.attr("cx").and_then(parse_svg_len).unwrap_or(0.0);
                let cy = el.attr("cy").and_then(parse_svg_len).unwrap_or(0.0);
                let rx = el.attr("rx").and_then(parse_svg_len).unwrap_or(0.0);
                let ry = el.attr("ry").and_then(parse_svg_len).unwrap_or(0.0);
                if rx > 0.0 && ry > 0.0 {
                    Some(build_ellipse_arena(cx, cy, rx, ry, flags, &mut arena))
                } else {
                    None
                }
            }
            "line" => {
                let x1 = el.attr("x1").and_then(parse_svg_len).unwrap_or(0.0);
                let y1 = el.attr("y1").and_then(parse_svg_len).unwrap_or(0.0);
                let x2 = el.attr("x2").and_then(parse_svg_len).unwrap_or(0.0);
                let y2 = el.attr("y2").and_then(parse_svg_len).unwrap_or(0.0);
                let start = arena.mark_shape_start();
                let mut b = arena.begin_subpath(SubpathFlags::stroke_only());
                b.move_to(x1, y1);
                b.line_to(x2, y2);
                b.finish();
                Some(arena.finish_shape(start))
            }
            "polygon" | "polyline" => {
                if let Some(pts_str) = el.attr("points") {
                    let nums = parse_svg_number_list(pts_str);
                    if nums.len() >= 4 {
                        let is_poly = tag == "polygon";
                        let start = arena.mark_shape_start();
                        let pf = if is_poly {
                            flags
                        } else {
                            SubpathFlags::stroke_only()
                        };
                        let mut b = arena.begin_subpath(pf);
                        b.move_to(nums[0], nums[1]);
                        let mut k = 2usize;
                        while k + 1 < nums.len() {
                            b.line_to(nums[k], nums[k + 1]);
                            k += 2;
                        }
                        if is_poly {
                            b.close();
                        }
                        b.finish();
                        Some(arena.finish_shape(start))
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            _ => None,
        };

        if let Some(pref) = pref_opt {
            let scale_est = st.affine.m00.hypot(st.affine.m10).max(0.5);
            for &span in arena.subpaths_of(pref) {
                let contours = arena.flatten_subpath(span, 1.0, 0.15 / scale_est);
                if span.flags.shade() != SubpathShade::None {
                    if let Some((fc, fa)) = st.fill {
                        let eff_a = ((fa as f64) * st.opacity).round().clamp(0.0, 255.0) as u8;
                        if eff_a > 0 {
                            let edges = build_directed_edges(&contours, &st.affine);
                            let shader = PaintShader::Solid(PackedRgba::from_rgb(fc, eff_a));
                            surface.fill_edges(&edges, st.even_odd, &shader);
                        }
                    }
                }
                if let Some((sc, sa, sw)) = st.stroke {
                    let eff_a = ((sa as f64) * st.opacity).round().clamp(0.0, 255.0) as u8;
                    if eff_a > 0 && sw > 0.0 {
                        let sw_px = (sw * scale_est).max(1.0);
                        let stroke_spec = StrokeStyle {
                            color: sc,
                            alpha: eff_a,
                            width: Emu((sw_px * 9525.0).round() as i64),
                            dash: DashPreset::Solid,
                            head_end: ArrowEndKind::None,
                            tail_end: ArrowEndKind::None,
                        };
                        let s_edges =
                            extrude_stroke_edges(&contours, &st.affine, &stroke_spec, 1.0 / 9525.0);
                        let shader = PaintShader::Solid(PackedRgba::from_rgb(sc, eff_a));
                        surface.fill_edges(&s_edges, false, &shader);
                    }
                }
            }
        }
    }
}

fn build_ellipse_arena(
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
    flags: SubpathFlags,
    arena: &mut PathArena,
) -> ArenaPathRef {
    let k = 0.5522847498 * rx;
    let ky = 0.5522847498 * ry;
    let start = arena.mark_shape_start();
    let mut b = arena.begin_subpath(flags);
    b.move_to(cx + rx, cy);
    b.cubic_to(cx + rx, cy + ky, cx + k, cy + ry, cx, cy + ry);
    b.cubic_to(cx - k, cy + ry, cx - rx, cy + ky, cx - rx, cy);
    b.cubic_to(cx - rx, cy - ky, cx - k, cy - ry, cx, cy - ry);
    b.cubic_to(cx + k, cy - ry, cx + rx, cy - ky, cx + rx, cy);
    b.close();
    b.finish();
    arena.finish_shape(start)
}

#[derive(Clone, Copy)]
enum SvgTok {
    Cmd(char),
    Num(f64),
}

fn tokenize_svg_path(d: &str) -> Vec<SvgTok> {
    let mut out = Vec::new();
    let bytes = d.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() || b == b',' {
            i += 1;
            continue;
        }
        if b.is_ascii_alphabetic() {
            out.push(SvgTok::Cmd(b as char));
            i += 1;
            continue;
        }
        let start = i;
        if b == b'+' || b == b'-' {
            i += 1;
        }
        let mut saw_dot = false;
        while i < bytes.len() {
            let c = bytes[i];
            if c.is_ascii_digit() {
                i += 1;
            } else if c == b'.' && !saw_dot {
                saw_dot = true;
                i += 1;
            } else if (c == b'e' || c == b'E') && i > start {
                i += 1;
                if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
                    i += 1;
                }
            } else {
                break;
            }
        }
        if i > start {
            if let Ok(v) = d[start..i].parse::<f64>() {
                out.push(SvgTok::Num(v));
            }
        } else {
            i += 1;
        }
    }
    out
}

fn compile_svg_path_d(d: &str, flags: SubpathFlags, arena: &mut PathArena) -> ArenaPathRef {
    let toks = tokenize_svg_path(d);
    let start = arena.mark_shape_start();
    let mut b = arena.begin_subpath(flags);

    let mut idx = 0usize;
    let mut cmd = 'M';
    let mut cx = 0.0f64;
    let mut cy = 0.0f64;
    let mut sx = 0.0f64;
    let mut sy = 0.0f64;
    let mut last_ctrl_x = 0.0f64;
    let mut last_ctrl_y = 0.0f64;
    let mut prev_cmd = ' ';

    let next_num = |toks: &[SvgTok], p: &mut usize| -> Option<f64> {
        match toks.get(*p) {
            Some(SvgTok::Num(v)) => {
                *p += 1;
                Some(*v)
            }
            _ => None,
        }
    };

    while idx < toks.len() {
        if let SvgTok::Cmd(c) = toks[idx] {
            cmd = c;
            idx += 1;
        }
        match cmd {
            'M' | 'm' => {
                let rel = cmd == 'm';
                if let (Some(x), Some(y)) = (next_num(&toks, &mut idx), next_num(&toks, &mut idx)) {
                    let nx = if rel { cx + x } else { x };
                    let ny = if rel { cy + y } else { y };
                    b.move_to(nx, ny);
                    cx = nx;
                    cy = ny;
                    sx = nx;
                    sy = ny;
                    cmd = if rel { 'l' } else { 'L' };
                    prev_cmd = 'M';
                } else {
                    break;
                }
            }
            'L' | 'l' => {
                let rel = cmd == 'l';
                if let (Some(x), Some(y)) = (next_num(&toks, &mut idx), next_num(&toks, &mut idx)) {
                    cx = if rel { cx + x } else { x };
                    cy = if rel { cy + y } else { y };
                    b.line_to(cx, cy);
                    prev_cmd = 'L';
                } else {
                    break;
                }
            }
            'H' | 'h' => {
                let rel = cmd == 'h';
                if let Some(x) = next_num(&toks, &mut idx) {
                    cx = if rel { cx + x } else { x };
                    b.line_to(cx, cy);
                    prev_cmd = 'H';
                } else {
                    break;
                }
            }
            'V' | 'v' => {
                let rel = cmd == 'v';
                if let Some(y) = next_num(&toks, &mut idx) {
                    cy = if rel { cy + y } else { y };
                    b.line_to(cx, cy);
                    prev_cmd = 'V';
                } else {
                    break;
                }
            }
            'C' | 'c' => {
                let rel = cmd == 'c';
                let (x1, y1, x2, y2, x, y) = match (
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                ) {
                    (Some(a), Some(b0), Some(c0), Some(d0), Some(e0), Some(f0)) => {
                        (a, b0, c0, d0, e0, f0)
                    }
                    _ => break,
                };
                let (c1x, c1y) = if rel { (cx + x1, cy + y1) } else { (x1, y1) };
                let (c2x, c2y) = if rel { (cx + x2, cy + y2) } else { (x2, y2) };
                let (nx, ny) = if rel { (cx + x, cy + y) } else { (x, y) };
                b.cubic_to(c1x, c1y, c2x, c2y, nx, ny);
                last_ctrl_x = c2x;
                last_ctrl_y = c2y;
                cx = nx;
                cy = ny;
                prev_cmd = 'C';
            }
            'S' | 's' => {
                let rel = cmd == 's';
                let (x2, y2, x, y) = match (
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                ) {
                    (Some(a), Some(b0), Some(c0), Some(d0)) => (a, b0, c0, d0),
                    _ => break,
                };
                let (c1x, c1y) = if matches!(prev_cmd, 'C' | 'S') {
                    (2.0 * cx - last_ctrl_x, 2.0 * cy - last_ctrl_y)
                } else {
                    (cx, cy)
                };
                let (c2x, c2y) = if rel { (cx + x2, cy + y2) } else { (x2, y2) };
                let (nx, ny) = if rel { (cx + x, cy + y) } else { (x, y) };
                b.cubic_to(c1x, c1y, c2x, c2y, nx, ny);
                last_ctrl_x = c2x;
                last_ctrl_y = c2y;
                cx = nx;
                cy = ny;
                prev_cmd = 'S';
            }
            'Q' | 'q' => {
                let rel = cmd == 'q';
                let (x1, y1, x, y) = match (
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                ) {
                    (Some(a), Some(b0), Some(c0), Some(d0)) => (a, b0, c0, d0),
                    _ => break,
                };
                let (qx, qy) = if rel { (cx + x1, cy + y1) } else { (x1, y1) };
                let (nx, ny) = if rel { (cx + x, cy + y) } else { (x, y) };
                b.quad_to(qx, qy, nx, ny);
                last_ctrl_x = qx;
                last_ctrl_y = qy;
                cx = nx;
                cy = ny;
                prev_cmd = 'Q';
            }
            'T' | 't' => {
                let rel = cmd == 't';
                let (x, y) = match (next_num(&toks, &mut idx), next_num(&toks, &mut idx)) {
                    (Some(a), Some(b0)) => (a, b0),
                    _ => break,
                };
                let (qx, qy) = if matches!(prev_cmd, 'Q' | 'T') {
                    (2.0 * cx - last_ctrl_x, 2.0 * cy - last_ctrl_y)
                } else {
                    (cx, cy)
                };
                let (nx, ny) = if rel { (cx + x, cy + y) } else { (x, y) };
                b.quad_to(qx, qy, nx, ny);
                last_ctrl_x = qx;
                last_ctrl_y = qy;
                cx = nx;
                cy = ny;
                prev_cmd = 'T';
            }
            'A' | 'a' => {
                let rel = cmd == 'a';
                let (rx, ry, rot_deg, large_f, sweep_f, x, y) = match (
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                    next_num(&toks, &mut idx),
                ) {
                    (Some(a), Some(b0), Some(c0), Some(d0), Some(e0), Some(f0), Some(g0)) => {
                        (a, b0, c0, d0, e0, f0, g0)
                    }
                    _ => break,
                };
                let (nx, ny) = if rel { (cx + x, cy + y) } else { (x, y) };
                emit_svg_arc_segments(
                    &mut b,
                    cx,
                    cy,
                    rx.abs(),
                    ry.abs(),
                    rot_deg,
                    large_f.abs() > 0.5,
                    sweep_f.abs() > 0.5,
                    nx,
                    ny,
                );
                cx = nx;
                cy = ny;
                prev_cmd = 'A';
            }
            'Z' | 'z' => {
                b.close();
                cx = sx;
                cy = sy;
                prev_cmd = 'Z';
                if idx < toks.len() && matches!(toks[idx], SvgTok::Num(_)) {
                    break;
                }
            }
            _ => {
                idx += 1;
            }
        }
    }

    b.finish();
    arena.finish_shape(start)
}

#[allow(clippy::too_many_arguments)]
fn emit_svg_arc_segments(
    b: &mut SubpathBuilder<'_>,
    x1: f64,
    y1: f64,
    mut rx: f64,
    mut ry: f64,
    phi_deg: f64,
    large_arc: bool,
    sweep: bool,
    x2: f64,
    y2: f64,
) {
    if (x1 - x2).hypot(y1 - y2) < 1e-6 {
        return;
    }
    if rx < 1e-6 || ry < 1e-6 {
        b.line_to(x2, y2);
        return;
    }
    let phi = phi_deg * (PI / 180.0);
    let (sin_p, cos_p) = phi.sin_cos();
    let dx2 = (x1 - x2) * 0.5;
    let dy2 = (y1 - y2) * 0.5;
    let x1p = cos_p * dx2 + sin_p * dy2;
    let y1p = -sin_p * dx2 + cos_p * dy2;

    let lam = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lam > 1.0 {
        let s = lam.sqrt();
        rx *= s;
        ry *= s;
    }
    let rx2 = rx * rx;
    let ry2 = ry * ry;
    let x1p2 = x1p * x1p;
    let y1p2 = y1p * y1p;
    let num = (rx2 * ry2 - rx2 * y1p2 - ry2 * x1p2).max(0.0);
    let den = (rx2 * y1p2 + ry2 * x1p2).max(1e-12);
    let mut coef = (num / den).sqrt();
    if large_arc == sweep {
        coef = -coef;
    }
    let cxp = coef * (rx * y1p / ry);
    let cyp = coef * (-ry * x1p / rx);
    let cx = cos_p * cxp - sin_p * cyp + (x1 + x2) * 0.5;
    let cy = sin_p * cxp + cos_p * cyp + (y1 + y2) * 0.5;

    let ux = (x1p - cxp) / rx;
    let uy = (y1p - cyp) / ry;
    let vx = (-x1p - cxp) / rx;
    let vy = (-y1p - cyp) / ry;

    let theta1 = uy.atan2(ux);
    let mut dtheta = (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
    if !sweep && dtheta > 0.0 {
        dtheta -= 2.0 * PI;
    } else if sweep && dtheta < 0.0 {
        dtheta += 2.0 * PI;
    }

    let steps = ((dtheta.abs() / (PI / 12.0)).ceil() as usize).clamp(4, 48);
    for i in 1..=steps {
        let a = theta1 + dtheta * ((i as f64) / (steps as f64));
        let (sa, ca) = a.sin_cos();
        let px = cx + cos_p * rx * ca - sin_p * ry * sa;
        let py = cy + sin_p * rx * ca + cos_p * ry * sa;
        b.line_to(px, py);
    }
}
