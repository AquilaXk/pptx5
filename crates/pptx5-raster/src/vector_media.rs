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
    let mut init_state = SvgStyleState::default();
    init_state.affine = root_affine;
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

#[derive(Clone, Copy)]
enum MetaGdiObj {
    Empty,
    Brush(Option<RgbColor>),
    Pen(Option<(RgbColor, f64)>),
    Font {
        height_log: f64,
        angle_deg: f64,
        bold: bool,
    },
    Other,
}

#[inline]
fn rd_u16_le(buf: &[u8], off: usize) -> Option<u16> {
    let b = buf.get(off..off + 2)?;
    Some(u16::from_le_bytes([b[0], b[1]]))
}

#[inline]
fn rd_i16_le(buf: &[u8], off: usize) -> Option<i16> {
    let b = buf.get(off..off + 2)?;
    Some(i16::from_le_bytes([b[0], b[1]]))
}

#[inline]
fn rd_u32_le(buf: &[u8], off: usize) -> Option<u32> {
    let b = buf.get(off..off + 4)?;
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

#[inline]
fn rd_i32_le(buf: &[u8], off: usize) -> Option<i32> {
    let b = buf.get(off..off + 4)?;
    Some(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

#[inline]
fn rd_f32_le(buf: &[u8], off: usize) -> Option<f64> {
    let b = buf.get(off..off + 4)?;
    Some(f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64)
}

pub fn decode_wmf_rgba(data: &[u8]) -> Option<DecodedImage> {
    decode_wmf_rgba_sized(data, 256)
}

pub fn decode_wmf_rgba_sized(data: &[u8], target_max_px: u32) -> Option<DecodedImage> {
    if !is_wmf_magic(data) {
        return None;
    }
    let mut pos = 0usize;
    let mut win_x = 0.0f64;
    let mut win_y = 0.0f64;
    let mut win_w = 1000.0f64;
    let mut win_h = 1000.0f64;

    if data.len() >= 22 && data[0..4] == [0xD7, 0xCD, 0xC6, 0x9A] {
        let left = rd_i16_le(data, 6)? as f64;
        let top = rd_i16_le(data, 8)? as f64;
        let right = rd_i16_le(data, 10)? as f64;
        let bottom = rd_i16_le(data, 12)? as f64;
        if (right - left).abs() > 1.0 && (bottom - top).abs() > 1.0 {
            win_x = left;
            win_y = top;
            win_w = right - left;
            win_h = bottom - top;
        }
        pos = 22;
    }

    let hdr_words = rd_u16_le(data, pos + 2)? as usize;
    pos += hdr_words * 2;

    let scan_start = pos;
    let mut wmfc_chunks: Vec<(u32, Vec<u8>)> = Vec::new();
    let mut wmfc_expected_total = 0usize;
    let mut scan_p = scan_start;
    while scan_p + 6 <= data.len() {
        let words = rd_u32_le(data, scan_p)? as usize;
        let func = rd_u16_le(data, scan_p + 4)?;
        if words < 3 || scan_p + words * 2 > data.len() {
            break;
        }
        if func == 0x020B && words >= 5 {
            win_y = rd_i16_le(data, scan_p + 6)? as f64;
            win_x = rd_i16_le(data, scan_p + 8)? as f64;
        } else if func == 0x020C && words >= 5 {
            let ey = rd_i16_le(data, scan_p + 6)? as f64;
            let ex = rd_i16_le(data, scan_p + 8)? as f64;
            if ex.abs() > 1.0 && ey.abs() > 1.0 {
                win_w = ex;
                win_h = ey;
            }
        } else if func == 0x0626 && words >= 20 {
            let esc_rec = &data[scan_p + 6..scan_p + words * 2];
            if esc_rec.len() >= 38
                && rd_u16_le(esc_rec, 0) == Some(0x000F)
                && &esc_rec[4..8] == b"WMFC"
                && rd_u32_le(esc_rec, 8) == Some(1)
            {
                let total_emf_bytes = rd_u32_le(esc_rec, 22).unwrap_or(0) as usize;
                let chunk_bytes = rd_u32_le(esc_rec, 26).unwrap_or(0) as usize;
                let rem_bytes = rd_u32_le(esc_rec, 30).unwrap_or(0) as usize;
                if esc_rec.len() >= 38 + chunk_bytes && chunk_bytes > 0 {
                    wmfc_expected_total = wmfc_expected_total.max(total_emf_bytes);
                    let ord = total_emf_bytes
                        .saturating_sub(rem_bytes)
                        .saturating_sub(chunk_bytes) as u32;
                    wmfc_chunks.push((ord, esc_rec[38..38 + chunk_bytes].to_vec()));
                }
            }
        } else if func == 0x0000 {
            break;
        }
        scan_p += words * 2;
    }

    if !wmfc_chunks.is_empty() {
        wmfc_chunks.sort_by_key(|(ord, _)| *ord);
        let mut emf_stream = Vec::with_capacity(wmfc_expected_total.max(256));
        for (_, chunk) in wmfc_chunks {
            emf_stream.extend_from_slice(&chunk);
        }
        if let Some(decoded_emf) = decode_emf_rgba_sized(&emf_stream, target_max_px) {
            return Some(decoded_emf);
        }
    }

    let aspect = (win_w.abs() / win_h.abs().max(1.0)).clamp(0.1, 10.0);
    let (out_w, out_h) = compute_vector_target_dims(aspect, target_max_px);
    let mut surface = RasterSurface::new(out_w, out_h, PackedRgba::TRANSPARENT);

    let mut gdi_table: Vec<MetaGdiObj> = Vec::new();
    let alloc_gdi = |tbl: &mut Vec<MetaGdiObj>, obj: MetaGdiObj| {
        for slot in tbl.iter_mut() {
            if matches!(*slot, MetaGdiObj::Empty) {
                *slot = obj;
                return;
            }
        }
        tbl.push(obj);
    };

    let mut cur_brush: Option<RgbColor> = Some(RgbColor::WHITE);
    let mut cur_pen: Option<(RgbColor, f64)> = Some((RgbColor::BLACK, 1.0));
    let mut cur_pt = (0.0f64, 0.0f64);
    let mut even_odd = true;
    let mut wmf_text_color = RgbColor::BLACK;
    let mut wmf_font_h = 18.0f64;
    let mut wmf_font_ang = 0.0f64;
    let mut wmf_font_bold = false;

    let map_xy = |x: f64, y: f64, wx: f64, wy: f64, ww: f64, wh: f64| -> (f64, f64) {
        (
            ((x - wx) / ww) * (out_w as f64),
            ((y - wy) / wh) * (out_h as f64),
        )
    };

    while pos + 6 <= data.len() {
        let words = rd_u32_le(data, pos)? as usize;
        let func = rd_u16_le(data, pos + 4)?;
        if words < 3 || pos + words * 2 > data.len() || func == 0x0000 {
            break;
        }
        let rec = &data[pos + 6..pos + words * 2];
        match func {
            0x020B if rec.len() >= 4 => {
                win_y = rd_i16_le(rec, 0)? as f64;
                win_x = rd_i16_le(rec, 2)? as f64;
            }
            0x020C if rec.len() >= 4 => {
                let ey = rd_i16_le(rec, 0)? as f64;
                let ex = rd_i16_le(rec, 2)? as f64;
                if ex.abs() > 1.0 && ey.abs() > 1.0 {
                    win_w = ex;
                    win_h = ey;
                }
            }
            0x0106 if rec.len() >= 2 => {
                even_odd = rd_u16_le(rec, 0)? != 2;
            }
            0x02FC if rec.len() >= 6 => {
                let style = rd_u16_le(rec, 0)?;
                let c = RgbColor {
                    r: rec[2],
                    g: rec[3],
                    b: rec[4],
                };
                let br = if style == 1 { None } else { Some(c) };
                alloc_gdi(&mut gdi_table, MetaGdiObj::Brush(br));
            }
            0x02FA if rec.len() >= 10 => {
                let style = rd_u16_le(rec, 0)?;
                let w_log = (rd_i16_le(rec, 2)?.abs() as f64).max(1.0);
                let c = RgbColor {
                    r: rec[6],
                    g: rec[7],
                    b: rec[8],
                };
                let pen = if (style & 0x000F) == 5 {
                    None
                } else {
                    Some((c, w_log))
                };
                alloc_gdi(&mut gdi_table, MetaGdiObj::Pen(pen));
            }
            0x02FB if rec.len() >= 18 => {
                let fh = (rd_i16_le(rec, 0)?.abs() as f64).max(6.0);
                let esc = (rd_i16_le(rec, 4)? as f64) * 0.1;
                let wt = rd_i16_le(rec, 8)?;
                alloc_gdi(
                    &mut gdi_table,
                    MetaGdiObj::Font {
                        height_log: fh,
                        angle_deg: esc,
                        bold: wt >= 600,
                    },
                );
            }
            0x02FB | 0x00F7 | 0x0142 | 0x06FF => {
                alloc_gdi(&mut gdi_table, MetaGdiObj::Other);
            }
            0x012D if rec.len() >= 2 => {
                let idx = rd_u16_le(rec, 0)? as usize;
                if let Some(&obj) = gdi_table.get(idx) {
                    match obj {
                        MetaGdiObj::Brush(b) => cur_brush = b,
                        MetaGdiObj::Pen(p) => cur_pen = p,
                        MetaGdiObj::Font {
                            height_log,
                            angle_deg,
                            bold,
                        } => {
                            wmf_font_h = height_log;
                            wmf_font_ang = angle_deg;
                            wmf_font_bold = bold;
                        }
                        _ => {}
                    }
                }
            }
            0x01F0 if rec.len() >= 2 => {
                let idx = rd_u16_le(rec, 0)? as usize;
                if let Some(slot) = gdi_table.get_mut(idx) {
                    *slot = MetaGdiObj::Empty;
                }
            }
            0x0214 if rec.len() >= 4 => {
                let y = rd_i16_le(rec, 0)? as f64;
                let x = rd_i16_le(rec, 2)? as f64;
                cur_pt = map_xy(x, y, win_x, win_y, win_w, win_h);
            }
            0x0213 if rec.len() >= 4 => {
                let y = rd_i16_le(rec, 0)? as f64;
                let x = rd_i16_le(rec, 2)? as f64;
                let nxt = map_xy(x, y, win_x, win_y, win_w, win_h);
                draw_meta_contours(
                    &mut surface,
                    &[FlattenedContour {
                        points: vec![cur_pt, nxt],
                        closed: false,
                    }],
                    None,
                    cur_pen,
                    (out_w as f64) / win_w.abs().max(1.0),
                    false,
                );
                cur_pt = nxt;
            }
            0x041B if rec.len() >= 8 => {
                let b0 = rd_i16_le(rec, 0)? as f64;
                let r0 = rd_i16_le(rec, 2)? as f64;
                let t0 = rd_i16_le(rec, 4)? as f64;
                let l0 = rd_i16_le(rec, 6)? as f64;
                let (x0, y0) = map_xy(l0, t0, win_x, win_y, win_w, win_h);
                let (x1, y1) = map_xy(r0, b0, win_x, win_y, win_w, win_h);
                draw_meta_contours(
                    &mut surface,
                    &[FlattenedContour {
                        points: vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)],
                        closed: true,
                    }],
                    cur_brush,
                    cur_pen,
                    (out_w as f64) / win_w.abs().max(1.0),
                    even_odd,
                );
            }
            0x0418 if rec.len() >= 8 => {
                let b0 = rd_i16_le(rec, 0)? as f64;
                let r0 = rd_i16_le(rec, 2)? as f64;
                let t0 = rd_i16_le(rec, 4)? as f64;
                let l0 = rd_i16_le(rec, 6)? as f64;
                let (x0, y0) = map_xy(l0, t0, win_x, win_y, win_w, win_h);
                let (x1, y1) = map_xy(r0, b0, win_x, win_y, win_w, win_h);
                let pts = sample_ellipse_points(
                    (x0 + x1) * 0.5,
                    (y0 + y1) * 0.5,
                    (x1 - x0).abs() * 0.5,
                    (y1 - y0).abs() * 0.5,
                );
                draw_meta_contours(
                    &mut surface,
                    &[FlattenedContour {
                        points: pts,
                        closed: true,
                    }],
                    cur_brush,
                    cur_pen,
                    (out_w as f64) / win_w.abs().max(1.0),
                    even_odd,
                );
            }
            0x0324 | 0x0325 if rec.len() >= 6 => {
                let cnt = rd_u16_le(rec, 0)? as usize;
                if rec.len() >= 2 + cnt * 4 && cnt >= 2 {
                    let mut pts = Vec::with_capacity(cnt);
                    for i in 0..cnt {
                        let px = rd_i16_le(rec, 2 + i * 4)? as f64;
                        let py = rd_i16_le(rec, 4 + i * 4)? as f64;
                        pts.push(map_xy(px, py, win_x, win_y, win_w, win_h));
                    }
                    let closed = func == 0x0324;
                    draw_meta_contours(
                        &mut surface,
                        &[FlattenedContour {
                            points: pts,
                            closed,
                        }],
                        if closed { cur_brush } else { None },
                        cur_pen,
                        (out_w as f64) / win_w.abs().max(1.0),
                        even_odd,
                    );
                }
            }
            0x0209 if rec.len() >= 4 => {
                wmf_text_color = RgbColor {
                    r: rec[0],
                    g: rec[1],
                    b: rec[2],
                };
            }
            0x0521 if rec.len() >= 6 => {
                let slen = rd_u16_le(rec, 0)? as usize;
                let pad_len = (slen + 1) & !1;
                if rec.len() >= 2 + pad_len + 4 && slen > 0 {
                    let txt = String::from_utf8_lossy(&rec[2..2 + slen]).into_owned();
                    let ty = rd_i16_le(rec, 2 + pad_len)? as f64;
                    let tx = rd_i16_le(rec, 4 + pad_len)? as f64;
                    let (px, py) = map_xy(tx, ty, win_x, win_y, win_w, win_h);
                    let h_px =
                        (wmf_font_h * ((out_h as f64) / win_h.abs().max(1.0))).clamp(6.0, 96.0);
                    draw_meta_vector_text(
                        &mut surface,
                        &txt,
                        px,
                        py,
                        h_px,
                        wmf_font_ang,
                        wmf_font_bold,
                        wmf_text_color,
                    );
                }
            }
            0x0A32 if rec.len() >= 8 => {
                let ty = rd_i16_le(rec, 0)? as f64;
                let tx = rd_i16_le(rec, 2)? as f64;
                let slen = rd_u16_le(rec, 4)? as usize;
                let opts = rd_u16_le(rec, 6)?;
                let str_off = if (opts & 0x0006) != 0 {
                    16usize
                } else {
                    8usize
                };
                if rec.len() >= str_off + slen && slen > 0 {
                    let txt = String::from_utf8_lossy(&rec[str_off..str_off + slen]).into_owned();
                    let (px, py) = map_xy(tx, ty, win_x, win_y, win_w, win_h);
                    let h_px =
                        (wmf_font_h * ((out_h as f64) / win_h.abs().max(1.0))).clamp(6.0, 96.0);
                    draw_meta_vector_text(
                        &mut surface,
                        &txt,
                        px,
                        py,
                        h_px,
                        wmf_font_ang,
                        wmf_font_bold,
                        wmf_text_color,
                    );
                }
            }
            0x0F43 if rec.len() >= 22 => {
                let dy = rd_i16_le(rec, 18)? as f64;
                let dx = rd_i16_le(rec, 20)? as f64;
                let d_h = rd_i16_le(rec, 14)? as f64;
                let d_w = rd_i16_le(rec, 16)? as f64;
                let dib = &rec[22..];
                if dib.len() >= 44 {
                    let hdr_sz = rd_u32_le(dib, 0).unwrap_or(40) as usize;
                    let bpp = rd_u16_le(dib, 14).unwrap_or(24);
                    let pal_bytes = if bpp <= 8 { (1usize << bpp) * 4 } else { 0 };
                    let pix_off = (14 + hdr_sz + pal_bytes) as u32;
                    let total_sz = (14 + dib.len()) as u32;
                    let mut bmp = Vec::with_capacity(14 + dib.len());
                    bmp.extend_from_slice(b"BM");
                    bmp.extend_from_slice(&total_sz.to_le_bytes());
                    bmp.extend_from_slice(&0u32.to_le_bytes());
                    bmp.extend_from_slice(&pix_off.to_le_bytes());
                    bmp.extend_from_slice(dib);
                    if let Some(sub_img) = decode_image_rgba(&bmp) {
                        let (p0x, p0y) = map_xy(dx, dy, win_x, win_y, win_w, win_h);
                        let (p1x, p1y) = map_xy(dx + d_w, dy + d_h, win_x, win_y, win_w, win_h);
                        blit_decoded_rect(&mut surface, &sub_img, p0x, p0y, p1x, p1y);
                    }
                }
            }
            _ => {}
        }
        pos += words * 2;
    }

    Some(DecodedImage {
        width: out_w,
        height: out_h,
        pixels: surface.pixels,
    })
}

pub fn decode_emf_rgba(data: &[u8]) -> Option<DecodedImage> {
    decode_emf_rgba_sized(data, 256)
}

pub fn decode_emf_rgba_sized(data: &[u8], target_max_px: u32) -> Option<DecodedImage> {
    if !is_emf_magic(data) {
        return None;
    }
    let b_left = rd_i32_le(data, 8)? as f64;
    let b_top = rd_i32_le(data, 12)? as f64;
    let b_right = rd_i32_le(data, 16)? as f64;
    let b_bottom = rd_i32_le(data, 20)? as f64;

    let (mut ref_x, mut ref_y, mut ref_w, mut ref_h) =
        if (b_right - b_left) > 1.0 && (b_bottom - b_top) > 1.0 {
            (b_left, b_top, b_right - b_left, b_bottom - b_top)
        } else {
            let fl = rd_i32_le(data, 24)? as f64;
            let ft = rd_i32_le(data, 28)? as f64;
            let fr = rd_i32_le(data, 32)? as f64;
            let fb = rd_i32_le(data, 36)? as f64;
            (
                fl,
                ft,
                (fr - fl).abs().max(100.0),
                (fb - ft).abs().max(100.0),
            )
        };

    let aspect = (ref_w / ref_h.max(1.0)).clamp(0.1, 10.0);
    let (out_w, out_h) = compute_vector_target_dims(aspect, target_max_px);
    let mut surface = RasterSurface::new(out_w, out_h, PackedRgba::TRANSPARENT);

    let mut handles: Vec<MetaGdiObj> = vec![MetaGdiObj::Empty; 128];
    let set_handle = |tbl: &mut Vec<MetaGdiObj>, idx: usize, obj: MetaGdiObj| {
        if idx > 0 && idx < 4096 {
            if idx >= tbl.len() {
                tbl.resize(idx + 1, MetaGdiObj::Empty);
            }
            tbl[idx] = obj;
        }
    };

    let mut cur_brush: Option<RgbColor> = Some(RgbColor::WHITE);
    let mut cur_pen: Option<(RgbColor, f64)> = Some((RgbColor::BLACK, 1.0));
    let mut world_xf = Affine2D::IDENTITY;
    let mut cur_pt = (0.0f64, 0.0f64);
    let mut in_path = false;
    let mut path_contours: Vec<FlattenedContour> = Vec::new();
    let mut active_pts: Vec<(f64, f64)> = Vec::new();
    let mut emf_text_color = RgbColor::BLACK;
    let mut emf_font_h = 20.0f64;
    let mut emf_font_ang = 0.0f64;
    let mut emf_font_bold = false;
    let mut even_odd = true;

    let mut win_org = (ref_x, ref_y);
    let mut win_ext = (ref_w, ref_h);
    let mut vp_org = (ref_x, ref_y);
    let mut vp_ext = (ref_w, ref_h);
    let mut has_win_vp = false;

    let mut pos = 0usize;
    while pos + 8 <= data.len() {
        let rtype = rd_u32_le(data, pos)?;
        let rsize = rd_u32_le(data, pos + 4)? as usize;
        if rsize < 8 || pos + rsize > data.len() {
            break;
        }
        let rec = &data[pos..pos + rsize];

        let map_pt = |lx: f64,
                      ly: f64,
                      wxf: &Affine2D,
                      hwv: bool,
                      wo: (f64, f64),
                      we: (f64, f64),
                      vo: (f64, f64),
                      ve: (f64, f64),
                      rx: f64,
                      ry: f64,
                      rw: f64,
                      rh: f64|
         -> (f64, f64) {
            let (wx, wy) = wxf.apply(lx, ly);
            let (dx, dy) = if hwv && we.0.abs() > 1e-6 && we.1.abs() > 1e-6 {
                (
                    (wx - wo.0) * (ve.0 / we.0) + vo.0,
                    (wy - wo.1) * (ve.1 / we.1) + vo.1,
                )
            } else {
                (wx, wy)
            };
            (
                ((dx - rx) / rw.max(1.0)) * (out_w as f64),
                ((dy - ry) / rh.max(1.0)) * (out_h as f64),
            )
        };

        let unit_scale = (out_w as f64) / ref_w.abs().max(1.0);

        match rtype {
            14 => break,
            9 if rec.len() >= 16 => {
                vp_ext = (rd_i32_le(rec, 8)? as f64, rd_i32_le(rec, 12)? as f64);
                has_win_vp = true;
            }
            10 if rec.len() >= 16 => {
                vp_org = (rd_i32_le(rec, 8)? as f64, rd_i32_le(rec, 12)? as f64);
                has_win_vp = true;
            }
            11 if rec.len() >= 16 => {
                win_ext = (rd_i32_le(rec, 8)? as f64, rd_i32_le(rec, 12)? as f64);
                if !has_win_vp && (b_right - b_left) <= 1.0 {
                    ref_w = win_ext.0.abs().max(1.0);
                    ref_h = win_ext.1.abs().max(1.0);
                }
                has_win_vp = true;
            }
            12 if rec.len() >= 16 => {
                win_org = (rd_i32_le(rec, 8)? as f64, rd_i32_le(rec, 12)? as f64);
                if (b_right - b_left) <= 1.0 {
                    ref_x = win_org.0;
                    ref_y = win_org.1;
                }
                has_win_vp = true;
            }
            20 if rec.len() >= 12 => {
                even_odd = rd_u32_le(rec, 8)? != 2;
            }
            35 if rec.len() >= 32 => {
                world_xf = Affine2D {
                    m00: rd_f32_le(rec, 8)?,
                    m10: rd_f32_le(rec, 12)?,
                    m01: rd_f32_le(rec, 16)?,
                    m11: rd_f32_le(rec, 20)?,
                    tx: rd_f32_le(rec, 24)?,
                    ty: rd_f32_le(rec, 28)?,
                };
            }
            36 if rec.len() >= 36 => {
                let mode = rd_u32_le(rec, 32)?;
                if mode == 1 {
                    world_xf = Affine2D::IDENTITY;
                } else {
                    let xf = Affine2D {
                        m00: rd_f32_le(rec, 8)?,
                        m10: rd_f32_le(rec, 12)?,
                        m01: rd_f32_le(rec, 16)?,
                        m11: rd_f32_le(rec, 20)?,
                        tx: rd_f32_le(rec, 24)?,
                        ty: rd_f32_le(rec, 28)?,
                    };
                    world_xf = if mode == 2 {
                        world_xf.compose(&xf)
                    } else {
                        xf.compose(&world_xf)
                    };
                }
            }
            38 if rec.len() >= 28 => {
                let ih = rd_u32_le(rec, 8)? as usize;
                let style = rd_u32_le(rec, 12)?;
                let w = (rd_i32_le(rec, 16)?.abs() as f64).max(1.0);
                let c = RgbColor {
                    r: rec[24],
                    g: rec[25],
                    b: rec[26],
                };
                let pen = if (style & 0x0F) == 5 {
                    None
                } else {
                    Some((c, w))
                };
                set_handle(&mut handles, ih, MetaGdiObj::Pen(pen));
            }
            95 if rec.len() >= 52 => {
                let ih = rd_u32_le(rec, 8)? as usize;
                let style = rd_u32_le(rec, 28)?;
                let w = (rd_u32_le(rec, 32)? as f64).max(1.0);
                let c = RgbColor {
                    r: rec[40],
                    g: rec[41],
                    b: rec[42],
                };
                let pen = if (style & 0x0F) == 5 {
                    None
                } else {
                    Some((c, w))
                };
                set_handle(&mut handles, ih, MetaGdiObj::Pen(pen));
            }
            39 if rec.len() >= 24 => {
                let ih = rd_u32_le(rec, 8)? as usize;
                let style = rd_u32_le(rec, 12)?;
                let c = RgbColor {
                    r: rec[16],
                    g: rec[17],
                    b: rec[18],
                };
                let br = if style == 1 { None } else { Some(c) };
                set_handle(&mut handles, ih, MetaGdiObj::Brush(br));
            }
            37 if rec.len() >= 12 => {
                let ih = rd_u32_le(rec, 8)?;
                if (ih & 0x8000_0000) != 0 {
                    match ih & 0x7FFF_FFFF {
                        0 => cur_brush = Some(RgbColor::WHITE),
                        1 => {
                            cur_brush = Some(RgbColor {
                                r: 192,
                                g: 192,
                                b: 192,
                            })
                        }
                        2 | 3 => {
                            cur_brush = Some(RgbColor {
                                r: 128,
                                g: 128,
                                b: 128,
                            })
                        }
                        4 => cur_brush = Some(RgbColor::BLACK),
                        5 => cur_brush = None,
                        6 => cur_pen = Some((RgbColor::WHITE, 1.0)),
                        7 => cur_pen = Some((RgbColor::BLACK, 1.0)),
                        8 => cur_pen = None,
                        _ => {}
                    }
                } else if let Some(&obj) = handles.get(ih as usize) {
                    match obj {
                        MetaGdiObj::Brush(b) => cur_brush = b,
                        MetaGdiObj::Pen(p) => cur_pen = p,
                        MetaGdiObj::Font {
                            height_log,
                            angle_deg,
                            bold,
                        } => {
                            emf_font_h = height_log;
                            emf_font_ang = angle_deg;
                            emf_font_bold = bold;
                        }
                        _ => {}
                    }
                }
            }
            40 if rec.len() >= 12 => {
                let ih = rd_u32_le(rec, 8)? as usize;
                if let Some(slot) = handles.get_mut(ih) {
                    *slot = MetaGdiObj::Empty;
                }
            }
            59 => {
                in_path = true;
                path_contours.clear();
                active_pts.clear();
            }
            60 => {
                if !active_pts.is_empty() {
                    path_contours.push(FlattenedContour {
                        points: std::mem::take(&mut active_pts),
                        closed: false,
                    });
                }
                in_path = false;
            }
            61 => {
                if !active_pts.is_empty() {
                    path_contours.push(FlattenedContour {
                        points: std::mem::take(&mut active_pts),
                        closed: true,
                    });
                }
            }
            62 | 63 | 64 => {
                let do_fill = rtype == 62 || rtype == 63;
                let do_stroke = rtype == 63 || rtype == 64;
                draw_meta_contours(
                    &mut surface,
                    &path_contours,
                    if do_fill { cur_brush } else { None },
                    if do_stroke { cur_pen } else { None },
                    unit_scale,
                    even_odd,
                );
                path_contours.clear();
            }
            27 if rec.len() >= 16 => {
                let lx = rd_i32_le(rec, 8)? as f64;
                let ly = rd_i32_le(rec, 12)? as f64;
                let p = map_pt(
                    lx, ly, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                cur_pt = p;
                if in_path {
                    if !active_pts.is_empty() {
                        path_contours.push(FlattenedContour {
                            points: std::mem::take(&mut active_pts),
                            closed: false,
                        });
                    }
                    active_pts.push(p);
                }
            }
            54 if rec.len() >= 16 => {
                let lx = rd_i32_le(rec, 8)? as f64;
                let ly = rd_i32_le(rec, 12)? as f64;
                let p = map_pt(
                    lx, ly, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                if in_path {
                    if active_pts.is_empty() {
                        active_pts.push(cur_pt);
                    }
                    active_pts.push(p);
                } else {
                    draw_meta_contours(
                        &mut surface,
                        &[FlattenedContour {
                            points: vec![cur_pt, p],
                            closed: false,
                        }],
                        None,
                        cur_pen,
                        unit_scale,
                        false,
                    );
                }
                cur_pt = p;
            }
            42 | 43 if rec.len() >= 24 => {
                let l0 = rd_i32_le(rec, 8)? as f64;
                let t0 = rd_i32_le(rec, 12)? as f64;
                let r0 = rd_i32_le(rec, 16)? as f64;
                let b0 = rd_i32_le(rec, 20)? as f64;
                let (x0, y0) = map_pt(
                    l0, t0, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                let (x1, y1) = map_pt(
                    r0, b0, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                let pts = if rtype == 43 {
                    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
                } else {
                    sample_ellipse_points(
                        (x0 + x1) * 0.5,
                        (y0 + y1) * 0.5,
                        (x1 - x0).abs() * 0.5,
                        (y1 - y0).abs() * 0.5,
                    )
                };
                if in_path {
                    path_contours.push(FlattenedContour {
                        points: pts,
                        closed: true,
                    });
                } else {
                    draw_meta_contours(
                        &mut surface,
                        &[FlattenedContour {
                            points: pts,
                            closed: true,
                        }],
                        cur_brush,
                        cur_pen,
                        unit_scale,
                        even_odd,
                    );
                }
            }
            3 | 4 | 6 if rec.len() >= 28 => {
                let cnt = rd_u32_le(rec, 24)? as usize;
                if rec.len() >= 28 + cnt * 8 && cnt >= 1 {
                    let mut pts = Vec::with_capacity(cnt + 1);
                    if rtype == 6 {
                        pts.push(cur_pt);
                    }
                    for i in 0..cnt {
                        let lx = rd_i32_le(rec, 28 + i * 8)? as f64;
                        let ly = rd_i32_le(rec, 32 + i * 8)? as f64;
                        pts.push(map_pt(
                            lx, ly, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x,
                            ref_y, ref_w, ref_h,
                        ));
                    }
                    if let Some(&last) = pts.last() {
                        cur_pt = last;
                    }
                    let closed = rtype == 3;
                    if in_path {
                        if rtype == 6 {
                            if active_pts.is_empty() {
                                active_pts.extend_from_slice(&pts);
                            } else {
                                active_pts.extend_from_slice(&pts[1..]);
                            }
                        } else {
                            path_contours.push(FlattenedContour {
                                points: pts,
                                closed,
                            });
                        }
                    } else if pts.len() >= 2 {
                        draw_meta_contours(
                            &mut surface,
                            &[FlattenedContour {
                                points: pts,
                                closed,
                            }],
                            if closed { cur_brush } else { None },
                            cur_pen,
                            unit_scale,
                            even_odd,
                        );
                    }
                }
            }
            86 | 87 | 89 if rec.len() >= 28 => {
                let cnt = rd_u32_le(rec, 24)? as usize;
                if rec.len() >= 28 + cnt * 4 && cnt >= 1 {
                    let mut pts = Vec::with_capacity(cnt + 1);
                    if rtype == 89 {
                        pts.push(cur_pt);
                    }
                    for i in 0..cnt {
                        let lx = rd_i16_le(rec, 28 + i * 4)? as f64;
                        let ly = rd_i16_le(rec, 30 + i * 4)? as f64;
                        pts.push(map_pt(
                            lx, ly, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x,
                            ref_y, ref_w, ref_h,
                        ));
                    }
                    if let Some(&last) = pts.last() {
                        cur_pt = last;
                    }
                    let closed = rtype == 86;
                    if in_path {
                        if rtype == 89 {
                            if active_pts.is_empty() {
                                active_pts.extend_from_slice(&pts);
                            } else {
                                active_pts.extend_from_slice(&pts[1..]);
                            }
                        } else {
                            path_contours.push(FlattenedContour {
                                points: pts,
                                closed,
                            });
                        }
                    } else if pts.len() >= 2 {
                        draw_meta_contours(
                            &mut surface,
                            &[FlattenedContour {
                                points: pts,
                                closed,
                            }],
                            if closed { cur_brush } else { None },
                            cur_pen,
                            unit_scale,
                            even_odd,
                        );
                    }
                }
            }
            81 if rec.len() >= 80 => {
                let x_dest = rd_i32_le(rec, 24)? as f64;
                let y_dest = rd_i32_le(rec, 28)? as f64;
                let cx_dest = rd_i32_le(rec, 48)? as f64;
                let cy_dest = rd_i32_le(rec, 52)? as f64;
                let off_bmi = rd_u32_le(rec, 56)? as usize;
                let cb_bmi = rd_u32_le(rec, 60)? as usize;
                let off_bits = rd_u32_le(rec, 64)? as usize;
                let cb_bits = rd_u32_le(rec, 68)? as usize;
                if off_bmi + cb_bmi <= rec.len() && off_bits + cb_bits <= rec.len() && cb_bmi >= 40
                {
                    let mut bmp = Vec::with_capacity(14 + cb_bmi + cb_bits);
                    let total_sz = (14 + cb_bmi + cb_bits) as u32;
                    let pix_off = (14 + cb_bmi) as u32;
                    bmp.extend_from_slice(b"BM");
                    bmp.extend_from_slice(&total_sz.to_le_bytes());
                    bmp.extend_from_slice(&0u32.to_le_bytes());
                    bmp.extend_from_slice(&pix_off.to_le_bytes());
                    bmp.extend_from_slice(&rec[off_bmi..off_bmi + cb_bmi]);
                    bmp.extend_from_slice(&rec[off_bits..off_bits + cb_bits]);
                    if let Some(sub_img) = decode_image_rgba(&bmp) {
                        let (p0x, p0y) = map_pt(
                            x_dest, y_dest, &world_xf, has_win_vp, win_org, win_ext, vp_org,
                            vp_ext, ref_x, ref_y, ref_w, ref_h,
                        );
                        let (p1x, p1y) = map_pt(
                            x_dest + cx_dest,
                            y_dest + cy_dest,
                            &world_xf,
                            has_win_vp,
                            win_org,
                            win_ext,
                            vp_org,
                            vp_ext,
                            ref_x,
                            ref_y,
                            ref_w,
                            ref_h,
                        );
                        blit_decoded_rect(&mut surface, &sub_img, p0x, p0y, p1x, p1y);
                    }
                }
            }
            76 if rec.len() >= 100 => {
                let x_dest = rd_i32_le(rec, 24)? as f64;
                let y_dest = rd_i32_le(rec, 28)? as f64;
                let cx_dest = rd_i32_le(rec, 32)? as f64;
                let cy_dest = rd_i32_le(rec, 36)? as f64;
                let off_bmi = rd_u32_le(rec, 84)? as usize;
                let cb_bmi = rd_u32_le(rec, 88)? as usize;
                let off_bits = rd_u32_le(rec, 92)? as usize;
                let cb_bits = rd_u32_le(rec, 96)? as usize;
                if off_bmi + cb_bmi <= rec.len() && off_bits + cb_bits <= rec.len() && cb_bmi >= 40
                {
                    let mut bmp = Vec::with_capacity(14 + cb_bmi + cb_bits);
                    let total_sz = (14 + cb_bmi + cb_bits) as u32;
                    let pix_off = (14 + cb_bmi) as u32;
                    bmp.extend_from_slice(b"BM");
                    bmp.extend_from_slice(&total_sz.to_le_bytes());
                    bmp.extend_from_slice(&0u32.to_le_bytes());
                    bmp.extend_from_slice(&pix_off.to_le_bytes());
                    bmp.extend_from_slice(&rec[off_bmi..off_bmi + cb_bmi]);
                    bmp.extend_from_slice(&rec[off_bits..off_bits + cb_bits]);
                    if let Some(sub_img) = decode_image_rgba(&bmp) {
                        let (p0x, p0y) = map_pt(
                            x_dest, y_dest, &world_xf, has_win_vp, win_org, win_ext, vp_org,
                            vp_ext, ref_x, ref_y, ref_w, ref_h,
                        );
                        let (p1x, p1y) = map_pt(
                            x_dest + cx_dest,
                            y_dest + cy_dest,
                            &world_xf,
                            has_win_vp,
                            win_org,
                            win_ext,
                            vp_org,
                            vp_ext,
                            ref_x,
                            ref_y,
                            ref_w,
                            ref_h,
                        );
                        blit_decoded_rect(&mut surface, &sub_img, p0x, p0y, p1x, p1y);
                    }
                }
            }
            118 if rec.len() >= 36 => {
                let n_ver = rd_u32_le(rec, 24)? as usize;
                let n_tri = rd_u32_le(rec, 28)? as usize;
                let ul_mode = rd_u32_le(rec, 32)?;
                let ver_base = 36usize;
                let rect_base = ver_base + n_ver * 16;
                if (ul_mode == 0 || ul_mode == 1)
                    && rec.len() >= rect_base + n_tri * 8
                    && n_ver >= 2
                {
                    for ri in 0..n_tri {
                        let ul_idx = rd_u32_le(rec, rect_base + ri * 8)? as usize;
                        let lr_idx = rd_u32_le(rec, rect_base + ri * 8 + 4)? as usize;
                        if ul_idx < n_ver && lr_idx < n_ver {
                            let vo0 = ver_base + ul_idx * 16;
                            let vo1 = ver_base + lr_idx * 16;
                            let (x0, y0) = map_pt(
                                rd_i32_le(rec, vo0)? as f64,
                                rd_i32_le(rec, vo0 + 4)? as f64,
                                &world_xf,
                                has_win_vp,
                                win_org,
                                win_ext,
                                vp_org,
                                vp_ext,
                                ref_x,
                                ref_y,
                                ref_w,
                                ref_h,
                            );
                            let (x1, y1) = map_pt(
                                rd_i32_le(rec, vo1)? as f64,
                                rd_i32_le(rec, vo1 + 4)? as f64,
                                &world_xf,
                                has_win_vp,
                                win_org,
                                win_ext,
                                vp_org,
                                vp_ext,
                                ref_x,
                                ref_y,
                                ref_w,
                                ref_h,
                            );
                            let c0 = PackedRgba::new(
                                (rd_u16_le(rec, vo0 + 8)? >> 8) as u8,
                                (rd_u16_le(rec, vo0 + 10)? >> 8) as u8,
                                (rd_u16_le(rec, vo0 + 12)? >> 8) as u8,
                                255,
                            );
                            let c1 = PackedRgba::new(
                                (rd_u16_le(rec, vo1 + 8)? >> 8) as u8,
                                (rd_u16_le(rec, vo1 + 10)? >> 8) as u8,
                                (rd_u16_le(rec, vo1 + 12)? >> 8) as u8,
                                255,
                            );
                            let rx0 = x0.min(x1).floor().max(0.0) as u32;
                            let rx1 = x0.max(x1).ceil().min(surface.width as f64) as u32;
                            let ry0 = y0.min(y1).floor().max(0.0) as u32;
                            let ry1 = y0.max(y1).ceil().min(surface.height as f64) as u32;
                            let span = if ul_mode == 0 {
                                (x1 - x0).abs().max(1.0)
                            } else {
                                (y1 - y0).abs().max(1.0)
                            };
                            let stride = surface.width as usize;
                            for py in ry0..ry1 {
                                for px in rx0..rx1 {
                                    let t_f = if ul_mode == 0 {
                                        (((px as f64) - x0.min(x1)) / span).clamp(0.0, 1.0)
                                    } else {
                                        (((py as f64) - y0.min(y1)) / span).clamp(0.0, 1.0)
                                    };
                                    let col =
                                        PackedRgba::lerp_q8(c0, c1, (t_f * 256.0).round() as u32);
                                    surface.pixels[(py as usize) * stride + (px as usize)] = col;
                                }
                            }
                        }
                    }
                }
            }
            24 if rec.len() >= 12 => {
                emf_text_color = RgbColor {
                    r: rec[8],
                    g: rec[9],
                    b: rec[10],
                };
            }
            82 if rec.len() >= 52 => {
                let ih = rd_u32_le(rec, 8)? as usize;
                let fh = (rd_i32_le(rec, 12)?.abs() as f64).max(6.0);
                let esc = (rd_i32_le(rec, 20)? as f64) * 0.1;
                let wt = rd_i32_le(rec, 28)?;
                set_handle(
                    &mut handles,
                    ih,
                    MetaGdiObj::Font {
                        height_log: fh,
                        angle_deg: esc,
                        bold: wt >= 600,
                    },
                );
            }
            83 | 84 if rec.len() >= 76 => {
                let ref_pt_x = rd_i32_le(rec, 36)? as f64;
                let ref_pt_y = rd_i32_le(rec, 40)? as f64;
                let n_chars = rd_u32_le(rec, 44)? as usize;
                let off_str = rd_u32_le(rec, 48)? as usize;
                if n_chars > 0 && n_chars < 4096 {
                    let txt = if rtype == 84 && off_str + n_chars * 2 <= rec.len() {
                        let mut u16s = Vec::with_capacity(n_chars);
                        for ci in 0..n_chars {
                            if let Some(u) = rd_u16_le(rec, off_str + ci * 2) {
                                if u != 0 {
                                    u16s.push(u);
                                }
                            }
                        }
                        String::from_utf16_lossy(&u16s)
                    } else if rtype == 83 && off_str + n_chars <= rec.len() {
                        String::from_utf8_lossy(&rec[off_str..off_str + n_chars]).into_owned()
                    } else {
                        String::new()
                    };
                    if !txt.is_empty() {
                        let (px, py) = map_pt(
                            ref_pt_x, ref_pt_y, &world_xf, has_win_vp, win_org, win_ext, vp_org,
                            vp_ext, ref_x, ref_y, ref_w, ref_h,
                        );
                        let h_px = (emf_font_h * unit_scale).clamp(6.0, 96.0);
                        draw_meta_vector_text(
                            &mut surface,
                            &txt,
                            px,
                            py,
                            h_px,
                            emf_font_ang,
                            emf_font_bold,
                            emf_text_color,
                        );
                    }
                }
            }
            44 if rec.len() >= 32 => {
                let l0 = rd_i32_le(rec, 8)? as f64;
                let t0 = rd_i32_le(rec, 12)? as f64;
                let r0 = rd_i32_le(rec, 16)? as f64;
                let b0 = rd_i32_le(rec, 20)? as f64;
                let (x0, y0) = map_pt(
                    l0, t0, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                let (x1, y1) = map_pt(
                    r0, b0, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                draw_meta_contours(
                    &mut surface,
                    &[FlattenedContour {
                        points: vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)],
                        closed: true,
                    }],
                    cur_brush,
                    cur_pen,
                    unit_scale,
                    even_odd,
                );
            }
            30 if rec.len() >= 24 => {
                let l0 = rd_i32_le(rec, 8)? as f64;
                let t0 = rd_i32_le(rec, 12)? as f64;
                let r0 = rd_i32_le(rec, 16)? as f64;
                let b0 = rd_i32_le(rec, 20)? as f64;
                let (x0, y0) = map_pt(
                    l0, t0, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                let (x1, y1) = map_pt(
                    r0, b0, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                let clip = pptx5_model::PixelScissor {
                    min_x: x0.min(x1).floor().max(0.0) as u32,
                    min_y: y0.min(y1).floor().max(0.0) as u32,
                    max_x: x0.max(x1).ceil().min(surface.width as f64) as u32,
                    max_y: y0.max(y1).ceil().min(surface.height as f64) as u32,
                };
                surface.scissor = pptx5_model::PixelScissor {
                    min_x: surface.scissor.min_x.max(clip.min_x),
                    min_y: surface.scissor.min_y.max(clip.min_y),
                    max_x: surface.scissor.max_x.min(clip.max_x),
                    max_y: surface.scissor.max_y.min(clip.max_y),
                };
            }
            _ => {}
        }
        pos += rsize;
    }

    Some(DecodedImage {
        width: out_w,
        height: out_h,
        pixels: surface.pixels,
    })
}

fn sample_ellipse_points(cx: f64, cy: f64, rx: f64, ry: f64) -> Vec<(f64, f64)> {
    let steps = 40usize;
    let mut pts = Vec::with_capacity(steps);
    for i in 0..steps {
        let a = (i as f64) * (2.0 * PI / (steps as f64));
        pts.push((cx + rx * a.cos(), cy + ry * a.sin()));
    }
    pts
}

fn draw_meta_contours(
    surface: &mut RasterSurface,
    contours: &[FlattenedContour],
    brush: Option<RgbColor>,
    pen: Option<(RgbColor, f64)>,
    unit_scale: f64,
    even_odd: bool,
) {
    if let Some(fc) = brush {
        let edges = build_directed_edges(contours, &Affine2D::IDENTITY);
        let shader = PaintShader::Solid(PackedRgba::from_rgb(fc, 255));
        surface.fill_edges(&edges, even_odd, &shader);
    }
    if let Some((sc, sw_log)) = pen {
        let sw_px = (sw_log * unit_scale).clamp(1.0, 24.0);
        let st = StrokeStyle {
            color: sc,
            alpha: 255,
            width: Emu((sw_px * 9525.0).round() as i64),
            dash: DashPreset::Solid,
            head_end: ArrowEndKind::None,
            tail_end: ArrowEndKind::None,
        };
        let s_edges = extrude_stroke_edges(contours, &Affine2D::IDENTITY, &st, 1.0 / 9525.0);
        let shader = PaintShader::Solid(PackedRgba::from_rgb(sc, 255));
        surface.fill_edges(&s_edges, false, &shader);
    }
}

fn blit_decoded_rect(
    surface: &mut RasterSurface,
    img: &DecodedImage,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
) {
    let min_x = x0.min(x1).floor().max(0.0) as u32;
    let max_x = x0.max(x1).ceil().min(surface.width as f64) as u32;
    let min_y = y0.min(y1).floor().max(0.0) as u32;
    let max_y = y0.max(y1).ceil().min(surface.height as f64) as u32;
    let w = (x1 - x0).abs().max(1.0);
    let h = (y1 - y0).abs().max(1.0);
    let stride = surface.width as usize;
    for py in min_y..max_y {
        let v = (((py as f64) + 0.5 - y0.min(y1)) / h).clamp(0.0, 1.0);
        for px in min_x..max_x {
            let u = (((px as f64) + 0.5 - x0.min(x1)) / w).clamp(0.0, 1.0);
            let src = img.sample_bilinear(u, v, 255);
            if src.a() > 0 {
                let idx = (py as usize) * stride + (px as usize);
                surface.pixels[idx] = PackedRgba::blend_over(src, surface.pixels[idx]);
            }
        }
    }
}

fn vector_glyph_strokes(ch: char) -> &'static [&'static [(f64, f64)]] {
    match ch.to_ascii_uppercase() {
        'A' => &[
            &[(0.0, 1.0), (0.5, 0.0), (1.0, 1.0)],
            &[(0.2, 0.65), (0.8, 0.65)],
        ],
        'B' => &[
            &[
                (0.0, 0.0),
                (0.0, 1.0),
                (0.75, 1.0),
                (0.9, 0.75),
                (0.7, 0.5),
                (0.0, 0.5),
            ],
            &[(0.0, 0.0), (0.7, 0.0), (0.85, 0.25), (0.7, 0.5)],
        ],
        'C' => &[&[
            (0.95, 0.18),
            (0.65, 0.0),
            (0.25, 0.0),
            (0.0, 0.25),
            (0.0, 0.75),
            (0.25, 1.0),
            (0.65, 1.0),
            (0.95, 0.82),
        ]],
        'D' => &[&[
            (0.0, 0.0),
            (0.0, 1.0),
            (0.65, 1.0),
            (0.95, 0.7),
            (0.95, 0.3),
            (0.65, 0.0),
            (0.0, 0.0),
        ]],
        'E' => &[
            &[(0.9, 0.0), (0.0, 0.0), (0.0, 1.0), (0.9, 1.0)],
            &[(0.0, 0.5), (0.75, 0.5)],
        ],
        'F' => &[
            &[(0.9, 0.0), (0.0, 0.0), (0.0, 1.0)],
            &[(0.0, 0.5), (0.75, 0.5)],
        ],
        'G' => &[&[
            (0.95, 0.18),
            (0.65, 0.0),
            (0.25, 0.0),
            (0.0, 0.25),
            (0.0, 0.75),
            (0.25, 1.0),
            (0.85, 1.0),
            (0.85, 0.55),
            (0.5, 0.55),
        ]],
        'H' => &[
            &[(0.0, 0.0), (0.0, 1.0)],
            &[(1.0, 0.0), (1.0, 1.0)],
            &[(0.0, 0.5), (1.0, 0.5)],
        ],
        'I' => &[
            &[(0.2, 0.0), (0.8, 0.0)],
            &[(0.5, 0.0), (0.5, 1.0)],
            &[(0.2, 1.0), (0.8, 1.0)],
        ],
        'J' => &[&[(0.8, 0.0), (0.8, 0.8), (0.55, 1.0), (0.2, 1.0), (0.05, 0.8)]],
        'K' => &[
            &[(0.0, 0.0), (0.0, 1.0)],
            &[(0.9, 0.0), (0.0, 0.55), (0.95, 1.0)],
        ],
        'L' => &[&[(0.0, 0.0), (0.0, 1.0), (0.9, 1.0)]],
        'M' => &[&[(0.0, 1.0), (0.0, 0.0), (0.5, 0.6), (1.0, 0.0), (1.0, 1.0)]],
        'N' => &[&[(0.0, 1.0), (0.0, 0.0), (1.0, 1.0), (1.0, 0.0)]],
        'O' | '0' => &[&[
            (0.25, 0.0),
            (0.75, 0.0),
            (1.0, 0.25),
            (1.0, 0.75),
            (0.75, 1.0),
            (0.25, 1.0),
            (0.0, 0.75),
            (0.0, 0.25),
            (0.25, 0.0),
        ]],
        'P' => &[&[
            (0.0, 1.0),
            (0.0, 0.0),
            (0.75, 0.0),
            (0.95, 0.25),
            (0.75, 0.5),
            (0.0, 0.5),
        ]],
        'Q' => &[
            &[
                (0.25, 0.0),
                (0.75, 0.0),
                (1.0, 0.25),
                (1.0, 0.75),
                (0.75, 1.0),
                (0.25, 1.0),
                (0.0, 0.75),
                (0.0, 0.25),
                (0.25, 0.0),
            ],
            &[(0.6, 0.65), (1.05, 1.05)],
        ],
        'R' => &[
            &[
                (0.0, 1.0),
                (0.0, 0.0),
                (0.75, 0.0),
                (0.95, 0.25),
                (0.75, 0.5),
                (0.0, 0.5),
            ],
            &[(0.55, 0.5), (0.95, 1.0)],
        ],
        'S' | '5' => &[&[
            (0.9, 0.15),
            (0.65, 0.0),
            (0.2, 0.0),
            (0.05, 0.22),
            (0.2, 0.48),
            (0.8, 0.55),
            (0.95, 0.78),
            (0.75, 1.0),
            (0.2, 1.0),
            (0.05, 0.85),
        ]],
        'T' => &[&[(0.0, 0.0), (1.0, 0.0)], &[(0.5, 0.0), (0.5, 1.0)]],
        'U' => &[&[
            (0.0, 0.0),
            (0.0, 0.78),
            (0.25, 1.0),
            (0.75, 1.0),
            (1.0, 0.78),
            (1.0, 0.0),
        ]],
        'V' => &[&[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)]],
        'W' => &[&[(0.0, 0.0), (0.25, 1.0), (0.5, 0.4), (0.75, 1.0), (1.0, 0.0)]],
        'X' => &[&[(0.0, 0.0), (1.0, 1.0)], &[(1.0, 0.0), (0.0, 1.0)]],
        'Y' => &[
            &[(0.0, 0.0), (0.5, 0.5), (1.0, 0.0)],
            &[(0.5, 0.5), (0.5, 1.0)],
        ],
        'Z' | '2' => &[&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]],
        '1' => &[
            &[(0.25, 0.2), (0.5, 0.0), (0.5, 1.0)],
            &[(0.2, 1.0), (0.8, 1.0)],
        ],
        '3' => &[&[
            (0.1, 0.0),
            (0.85, 0.0),
            (0.5, 0.45),
            (0.9, 0.65),
            (0.8, 1.0),
            (0.1, 1.0),
        ]],
        '4' => &[&[(0.75, 1.0), (0.75, 0.0), (0.05, 0.68), (0.95, 0.68)]],
        '6' => &[&[
            (0.85, 0.0),
            (0.2, 0.0),
            (0.0, 0.35),
            (0.0, 0.8),
            (0.25, 1.0),
            (0.75, 1.0),
            (0.95, 0.75),
            (0.75, 0.5),
            (0.0, 0.5),
        ]],
        '7' => &[&[(0.05, 0.0), (0.95, 0.0), (0.35, 1.0)]],
        '8' => &[&[
            (0.2, 0.0),
            (0.8, 0.0),
            (0.95, 0.25),
            (0.2, 0.55),
            (0.05, 0.8),
            (0.2, 1.0),
            (0.8, 1.0),
            (0.95, 0.8),
            (0.8, 0.55),
            (0.05, 0.25),
            (0.2, 0.0),
        ]],
        '9' => &[&[
            (0.95, 0.5),
            (0.25, 0.5),
            (0.05, 0.25),
            (0.25, 0.0),
            (0.75, 0.0),
            (0.95, 0.25),
            (0.95, 0.85),
            (0.65, 1.0),
            (0.15, 1.0),
        ]],
        '-' => &[&[(0.15, 0.5), (0.85, 0.5)]],
        '+' => &[&[(0.15, 0.5), (0.85, 0.5)], &[(0.5, 0.2), (0.5, 0.8)]],
        '.' => &[&[
            (0.45, 0.9),
            (0.55, 0.9),
            (0.55, 1.0),
            (0.45, 1.0),
            (0.45, 0.9),
        ]],
        ':' => &[&[(0.45, 0.3), (0.55, 0.3)], &[(0.45, 0.8), (0.55, 0.8)]],
        '/' => &[&[(0.1, 1.0), (0.9, 0.0)]],
        ' ' => &[],
        _ => &[&[
            (0.15, 0.15),
            (0.85, 0.15),
            (0.85, 0.85),
            (0.15, 0.85),
            (0.15, 0.15),
        ]],
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_meta_vector_text(
    surface: &mut RasterSurface,
    text: &str,
    origin_x: f64,
    origin_y: f64,
    height_px: f64,
    angle_deg: f64,
    bold: bool,
    color: RgbColor,
) {
    let char_h = (height_px * 0.76).max(4.0);
    let char_w = char_h * 0.56;
    let adv_w = char_w * 1.32;
    let sw_px = if bold {
        (char_h * 0.14).clamp(1.2, 6.0)
    } else {
        (char_h * 0.095).clamp(1.0, 4.0)
    };
    let rad = -angle_deg * (PI / 180.0);
    let (sa, ca) = rad.sin_cos();

    let mut contours = Vec::new();
    let mut cursor = 0.0f64;
    for ch in text.chars() {
        for poly in vector_glyph_strokes(ch) {
            let mut pts = Vec::with_capacity(poly.len());
            for &(ux, uy) in *poly {
                let lx = cursor + ux * char_w;
                let ly = uy * char_h;
                let rx = origin_x + lx * ca - ly * sa;
                let ry = origin_y + lx * sa + ly * ca;
                pts.push((rx, ry));
            }
            if pts.len() >= 2 {
                contours.push(FlattenedContour {
                    points: pts,
                    closed: false,
                });
            }
        }
        cursor += adv_w;
    }

    if !contours.is_empty() {
        draw_meta_contours(surface, &contours, None, Some((color, sw_px)), 1.0, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wmfc_embedded_emf_inside_wmf_reassembles_and_renders() {
        let mut emf = vec![0u8; 108 + 32 + 20];
        emf[0..4].copy_from_slice(&1u32.to_le_bytes());
        emf[4..8].copy_from_slice(&108u32.to_le_bytes());
        emf[8..12].copy_from_slice(&0i32.to_le_bytes());
        emf[12..16].copy_from_slice(&0i32.to_le_bytes());
        emf[16..20].copy_from_slice(&100i32.to_le_bytes());
        emf[20..24].copy_from_slice(&100i32.to_le_bytes());
        emf[40..44].copy_from_slice(&0x464D_4520u32.to_le_bytes());
        emf[44..48].copy_from_slice(&0x0001_0000u32.to_le_bytes());
        let total_emf = emf.len() as u32;
        emf[48..52].copy_from_slice(&total_emf.to_le_bytes());
        emf[52..56].copy_from_slice(&3u32.to_le_bytes());

        let r_off = 108usize;
        emf[r_off..r_off + 4].copy_from_slice(&44u32.to_le_bytes());
        emf[r_off + 4..r_off + 8].copy_from_slice(&32u32.to_le_bytes());
        emf[r_off + 8..r_off + 12].copy_from_slice(&10i32.to_le_bytes());
        emf[r_off + 12..r_off + 16].copy_from_slice(&10i32.to_le_bytes());
        emf[r_off + 16..r_off + 20].copy_from_slice(&90i32.to_le_bytes());
        emf[r_off + 20..r_off + 24].copy_from_slice(&90i32.to_le_bytes());

        let e_off = r_off + 32;
        emf[e_off..e_off + 4].copy_from_slice(&14u32.to_le_bytes());
        emf[e_off + 4..e_off + 8].copy_from_slice(&20u32.to_le_bytes());

        let mut wmf = Vec::new();
        wmf.extend_from_slice(&1u16.to_le_bytes());
        wmf.extend_from_slice(&9u16.to_le_bytes());
        wmf.extend_from_slice(&0x0300u16.to_le_bytes());
        wmf.extend_from_slice(&0u32.to_le_bytes());
        wmf.extend_from_slice(&0u16.to_le_bytes());
        wmf.extend_from_slice(&0u32.to_le_bytes());
        wmf.extend_from_slice(&0u16.to_le_bytes());

        let mut esc_payload = vec![0u8; 38 + emf.len()];
        esc_payload[0..2].copy_from_slice(&0x000Fu16.to_le_bytes());
        esc_payload[2..4].copy_from_slice(&((34 + emf.len()) as u16).to_le_bytes());
        esc_payload[4..8].copy_from_slice(b"WMFC");
        esc_payload[8..12].copy_from_slice(&1u32.to_le_bytes());
        esc_payload[22..26].copy_from_slice(&(emf.len() as u32).to_le_bytes());
        esc_payload[26..30].copy_from_slice(&(emf.len() as u32).to_le_bytes());
        esc_payload[30..34].copy_from_slice(&0u32.to_le_bytes());
        esc_payload[38..].copy_from_slice(&emf);
        if esc_payload.len() % 2 != 0 {
            esc_payload.push(0);
        }
        let rec_words = (6 + esc_payload.len()) / 2;
        wmf.extend_from_slice(&(rec_words as u32).to_le_bytes());
        wmf.extend_from_slice(&0x0626u16.to_le_bytes());
        wmf.extend_from_slice(&esc_payload);

        wmf.extend_from_slice(&3u32.to_le_bytes());
        wmf.extend_from_slice(&0u16.to_le_bytes());
        let total_words = (wmf.len() / 2) as u32;
        wmf[6..10].copy_from_slice(&total_words.to_le_bytes());

        let img = decode_wmf_rgba(&wmf).expect("WMFC embedded EMF decoded");
        assert_eq!(img.width, 256);
        assert!(img.pixels.iter().any(|p| p.a() > 0));
    }
}
