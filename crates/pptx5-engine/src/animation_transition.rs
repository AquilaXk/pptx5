//! PresentationML SMIL Animation (`p:timing`) and Slide Transition (`p:transition` + `p159:morph`)
//! Engine with Arbitrary `(click_step, elapsed_ms)` Seeking and Smoothstep Morph Interpolation.

use crate::{
    decode_image_rgba, encode_png_rgba, mime_for_media_path, svg_writer, Affine2D,
    CompiledSceneNode, Emu, EngineError, FillStyle, PackedRgba, PixelScissor, PresentationSession,
    RasterSurface, RgbColor, SceneQuery,
};
use pptx5_raster::{rasterize_compiled_scene, rasterize_compiled_scene_overlay};
use pptx5_xml::{parse_xml, XmlElement};
use std::collections::HashMap;
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimPresetClass {
    Entrance,
    Emphasis,
    Exit,
    Motion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionDir {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnimFilterKind {
    Appear,
    Fade,
    Wipe(TransitionDir),
    Fly(TransitionDir),
    Zoom,
    Split { vertical: bool },
    Rotate { by_deg: f64 },
    Scale { sx: f64, sy: f64 },
    Motion { dx_norm: f64, dy_norm: f64 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct SlideAnimEffect {
    pub shape_id: u32,
    pub paragraph_range: Option<(u32, u32)>,
    pub click_step: usize,
    pub delay_ms: u32,
    pub duration_ms: u32,
    pub class: AnimPresetClass,
    pub filter: AnimFilterKind,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SlideTimingTimeline {
    pub total_clicks: usize,
    pub effects: Vec<SlideAnimEffect>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionKind {
    None,
    Cut,
    Fade { thru_black: bool },
    Push(TransitionDir),
    Wipe(TransitionDir),
    Cover(TransitionDir),
    Uncover(TransitionDir),
    Split { vertical: bool, outward: bool },
    ShapeCircle,
    ShapeDiamond,
    ShapePlus,
    Dissolve,
    Morph,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlideTransitionSpec {
    pub kind: TransitionKind,
    pub duration_ms: u32,
    pub advance_after_ms: Option<u32>,
}

impl Default for SlideTransitionSpec {
    fn default() -> Self {
        Self {
            kind: TransitionKind::None,
            duration_ms: 700,
            advance_after_ms: None,
        }
    }
}

fn parse_dir_attr(raw: Option<&str>) -> TransitionDir {
    match raw.unwrap_or("l") {
        "r" | "right" => TransitionDir::Right,
        "u" | "up" => TransitionDir::Up,
        "d" | "down" => TransitionDir::Down,
        _ => TransitionDir::Left,
    }
}

fn parse_ms_attr(raw: Option<&str>, fallback: u32) -> u32 {
    match raw {
        Some("indefinite") | None => fallback,
        Some(s) => s.trim().parse::<u32>().unwrap_or(fallback),
    }
}

fn extract_sp_tgt(el: &XmlElement) -> Option<(u32, Option<(u32, u32)>)> {
    if el.local_name() == "spTgt" {
        let spid = el.attr_u32("spid")?;
        let prg = el
            .find_child("txEl")
            .and_then(|tx| tx.find_child("pRg"))
            .and_then(|rg| Some((rg.attr_u32("st")?, rg.attr_u32("end")?)));
        return Some((spid, prg));
    }
    for ch in el.child_elements() {
        if let Some(hit) = extract_sp_tgt(ch) {
            return Some(hit);
        }
    }
    None
}

fn parse_motion_path_delta(path_str: &str) -> (f64, f64) {
    let mut nums = Vec::new();
    for tok in
        path_str.split(|c: char| c.is_ascii_whitespace() || c == ',' || c.is_ascii_alphabetic())
    {
        let t = tok.trim();
        if !t.is_empty() {
            if let Ok(v) = t.parse::<f64>() {
                nums.push(v);
            }
        }
    }
    if nums.len() >= 4 {
        let x0 = nums[0];
        let y0 = nums[1];
        let xn = nums[nums.len() - 2];
        let yn = nums[nums.len() - 1];
        (xn - x0, yn - y0)
    } else if nums.len() == 2 {
        (nums[0], nums[1])
    } else {
        (0.25, 0.0)
    }
}

fn infer_effect_leaf(effect_par: &XmlElement, class: AnimPresetClass) -> (u32, AnimFilterKind) {
    let mut max_dur = 1u32;
    let mut chosen: Option<AnimFilterKind> = None;

    fn visit(node: &XmlElement, max_dur: &mut u32, chosen: &mut Option<AnimFilterKind>) {
        match node.local_name() {
            "cTn" => {
                if let Some(d) = node.attr("dur").and_then(|s| s.parse::<u32>().ok()) {
                    if d > *max_dur {
                        *max_dur = d;
                    }
                }
            }
            "animEffect" => {
                let filt = node.attr("filter").unwrap_or("fade").to_ascii_lowercase();
                if filt.starts_with("wipe") {
                    let dir = if filt.contains("left") {
                        TransitionDir::Left
                    } else if filt.contains("up") {
                        TransitionDir::Up
                    } else if filt.contains("down") {
                        TransitionDir::Down
                    } else {
                        TransitionDir::Right
                    };
                    *chosen = Some(AnimFilterKind::Wipe(dir));
                } else if filt.starts_with("slide") || filt.starts_with("fly") {
                    let dir = if filt.contains("right") {
                        TransitionDir::Right
                    } else if filt.contains("up") || filt.contains("top") {
                        TransitionDir::Up
                    } else if filt.contains("down") || filt.contains("bottom") {
                        TransitionDir::Down
                    } else {
                        TransitionDir::Left
                    };
                    *chosen = Some(AnimFilterKind::Fly(dir));
                } else if filt.starts_with("split") || filt.starts_with("barn") {
                    *chosen = Some(AnimFilterKind::Split {
                        vertical: filt.contains("vertical"),
                    });
                } else if filt.starts_with("box")
                    || filt.starts_with("zoom")
                    || filt.starts_with("circle")
                {
                    *chosen = Some(AnimFilterKind::Zoom);
                } else {
                    *chosen = Some(AnimFilterKind::Fade);
                }
            }
            "animRot" => {
                let by_60k = node.attr_i64("by").unwrap_or(21_600_000);
                *chosen = Some(AnimFilterKind::Rotate {
                    by_deg: (by_60k as f64) / 60_000.0,
                });
            }
            "animScale" => {
                let (sx, sy) = node
                    .find_child("by")
                    .or_else(|| node.find_child("to"))
                    .map(|p| {
                        let x = p.attr_i64("x").unwrap_or(125_000) as f64 / 100_000.0;
                        let y = p.attr_i64("y").unwrap_or(125_000) as f64 / 100_000.0;
                        (x, y)
                    })
                    .unwrap_or((1.25, 1.25));
                *chosen = Some(AnimFilterKind::Scale { sx, sy });
            }
            "animMotion" => {
                let (dx, dy) =
                    parse_motion_path_delta(node.attr("path").unwrap_or("M 0 0 L 0.25 0"));
                *chosen = Some(AnimFilterKind::Motion {
                    dx_norm: dx,
                    dy_norm: dy,
                });
            }
            "anim" => {
                if chosen.is_none() {
                    let attr_txt = node.text_content();
                    if attr_txt.contains("ppt_x") || attr_txt.contains("ppt_y") {
                        *chosen = Some(AnimFilterKind::Fly(TransitionDir::Down));
                    } else if attr_txt.contains("ppt_w") || attr_txt.contains("ppt_h") {
                        *chosen = Some(AnimFilterKind::Zoom);
                    }
                }
            }
            _ => {}
        }
        for ch in node.child_elements() {
            visit(ch, max_dur, chosen);
        }
    }

    visit(effect_par, &mut max_dur, &mut chosen);
    let kind = match chosen {
        Some(k) => k,
        None => match class {
            AnimPresetClass::Entrance | AnimPresetClass::Exit => {
                if max_dur <= 5 {
                    AnimFilterKind::Appear
                } else {
                    AnimFilterKind::Fade
                }
            }
            AnimPresetClass::Emphasis => AnimFilterKind::Scale { sx: 1.15, sy: 1.15 },
            AnimPresetClass::Motion => AnimFilterKind::Motion {
                dx_norm: 0.2,
                dy_norm: 0.0,
            },
        },
    };
    (max_dur.max(1), kind)
}

fn collect_timing_effects(
    el: &XmlElement,
    cur_click: &mut usize,
    running_after_delay: &mut u32,
    out: &mut Vec<SlideAnimEffect>,
) {
    if el.local_name() == "cTn" {
        if let Some(nt) = el.attr("nodeType") {
            let is_effect_node = matches!(
                nt,
                "clickEffect" | "withEffect" | "afterEffect" | "clickPar" | "withPar" | "afterPar"
            ) && (el.attr("presetClass").is_some()
                || extract_sp_tgt(el).is_some());

            if is_effect_node {
                if nt == "clickEffect" || nt == "clickPar" || *cur_click == 0 {
                    *cur_click += 1;
                    *running_after_delay = 0;
                }
                let explicit_delay = el
                    .find_child("stCondLst")
                    .and_then(|s| s.find_child("cond"))
                    .map(|c| parse_ms_attr(c.attr("delay"), 0))
                    .unwrap_or(0);
                let base_delay = if nt == "afterEffect" || nt == "afterPar" {
                    *running_after_delay + explicit_delay
                } else {
                    explicit_delay
                };
                let class = match el.attr("presetClass").unwrap_or("entr") {
                    "emph" => AnimPresetClass::Emphasis,
                    "exit" => AnimPresetClass::Exit,
                    "path" => AnimPresetClass::Motion,
                    _ => AnimPresetClass::Entrance,
                };
                if let Some((shape_id, paragraph_range)) = extract_sp_tgt(el) {
                    let (dur, filter) = infer_effect_leaf(el, class);
                    out.push(SlideAnimEffect {
                        shape_id,
                        paragraph_range,
                        click_step: *cur_click,
                        delay_ms: base_delay,
                        duration_ms: dur,
                        class,
                        filter,
                    });
                    *running_after_delay = base_delay.saturating_add(dur);
                    return;
                }
            }
        }
    }
    for ch in el.child_elements() {
        collect_timing_effects(ch, cur_click, running_after_delay, out);
    }
}

fn find_transition_elements<'a>(root: &'a XmlElement, out: &mut Vec<&'a XmlElement>) {
    for ch in root.child_elements() {
        if ch.local_name() == "transition" {
            out.push(ch);
        } else if ch.local_name() == "AlternateContent" {
            for branch in ch.child_elements() {
                if branch.local_name() == "Choice" || branch.local_name() == "Fallback" {
                    find_transition_elements(branch, out);
                }
            }
        }
    }
}

fn parse_single_transition_el(tr: &XmlElement) -> SlideTransitionSpec {
    let spd_ms = match tr.attr("spd").unwrap_or("med") {
        "fast" => 350,
        "slow" => 1000,
        _ => 700,
    };
    let duration_ms = tr
        .attr("dur")
        .or_else(|| tr.attr("p14:dur"))
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(spd_ms)
        .max(1);
    let advance_after_ms = tr.attr("advTm").and_then(|s| s.parse::<u32>().ok());

    let mut kind = TransitionKind::None;
    for ch in tr.child_elements() {
        kind = match ch.local_name() {
            "morph" => TransitionKind::Morph,
            "cut" => TransitionKind::Cut,
            "fade" => TransitionKind::Fade {
                thru_black: ch.attr("thruBlk") == Some("1") || ch.attr("thruBlk") == Some("true"),
            },
            "push" => TransitionKind::Push(parse_dir_attr(ch.attr("dir"))),
            "wipe" => TransitionKind::Wipe(parse_dir_attr(ch.attr("dir"))),
            "cover" | "pull" => TransitionKind::Cover(parse_dir_attr(ch.attr("dir"))),
            "uncover" => TransitionKind::Uncover(parse_dir_attr(ch.attr("dir"))),
            "split" => TransitionKind::Split {
                vertical: ch.attr("orient") == Some("vert"),
                outward: ch.attr("dir") != Some("in"),
            },
            "circle" | "zoom" => TransitionKind::ShapeCircle,
            "diamond" | "wedge" => TransitionKind::ShapeDiamond,
            "plus" | "box" => TransitionKind::ShapePlus,
            "dissolve" | "checker" | "comb" | "blinds" | "randomBar" | "strips" => {
                TransitionKind::Dissolve
            }
            _ => TransitionKind::Fade { thru_black: false },
        };
        if kind == TransitionKind::Morph {
            break;
        }
    }
    SlideTransitionSpec {
        kind,
        duration_ms,
        advance_after_ms,
    }
}

fn scale_node_opacity(node: &mut CompiledSceneNode, factor: f64) {
    let f = factor.clamp(0.0, 1.0);
    if f >= 0.999 {
        return;
    }
    match node.fill {
        FillStyle::Solid { ref mut alpha, .. } => {
            *alpha = ((*alpha as f64) * f).round().clamp(0.0, 255.0) as u8;
        }
        FillStyle::Gradient { ref mut stops, .. } => {
            for st in stops {
                st.alpha = ((st.alpha as f64) * f).round().clamp(0.0, 255.0) as u8;
            }
        }
        FillStyle::Pattern { .. } => {}
        FillStyle::Blip(ref mut b) => {
            b.alpha = ((b.alpha as f64) * f).round().clamp(0.0, 255.0) as u8;
        }
        FillStyle::None | FillStyle::GroupInherited => {}
    }
    if let Some(ref mut st) = node.stroke {
        st.alpha = ((st.alpha as f64) * f).round().clamp(0.0, 255.0) as u8;
    }
    if let Some(ref mut sh) = node.shadow {
        sh.alpha = ((sh.alpha as f64) * f).round().clamp(0.0, 255.0) as u8;
    }
    if let Some(ref mut tl) = node.text_layout {
        for g in &mut tl.glyphs {
            if let FillStyle::Solid { ref mut alpha, .. } = g.fill {
                *alpha = ((*alpha as f64) * f).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

fn translate_node_emu(node: &mut CompiledSceneNode, dx_emu: f64, dy_emu: f64) {
    node.world_affine.tx += dx_emu;
    node.world_affine.ty += dy_emu;
}

fn scale_node_about_center(node: &mut CompiledSceneNode, sx: f64, sy: f64) {
    let cx = 0.5 * ((node.world_aabb.min_x + node.world_aabb.max_x) as f64);
    let cy = 0.5 * ((node.world_aabb.min_y + node.world_aabb.max_y) as f64);
    let s_aff = Affine2D {
        m00: sx,
        m01: 0.0,
        m10: 0.0,
        m11: sy,
        tx: cx * (1.0 - sx),
        ty: cy * (1.0 - sy),
    };
    node.world_affine = s_aff.compose(&node.world_affine);
}

fn rotate_node_about_center(node: &mut CompiledSceneNode, deg: f64) {
    let rad = deg * (PI / 180.0);
    let (s, c) = rad.sin_cos();
    let cx = 0.5 * ((node.world_aabb.min_x + node.world_aabb.max_x) as f64);
    let cy = 0.5 * ((node.world_aabb.min_y + node.world_aabb.max_y) as f64);
    let r_aff = Affine2D {
        m00: c,
        m01: -s,
        m10: s,
        m11: c,
        tx: cx - (c * cx - s * cy),
        ty: cy - (s * cx + c * cy),
    };
    node.world_affine = r_aff.compose(&node.world_affine);
}

fn apply_timeline_to_nodes(
    nodes: &[CompiledSceneNode],
    slide_dims: (Emu, Emu),
    timeline: &SlideTimingTimeline,
    click_step: usize,
    elapsed_ms: u32,
) -> Vec<CompiledSceneNode> {
    if timeline.effects.is_empty() {
        return nodes.to_vec();
    }
    let sw = slide_dims.0 .0 as f64;
    let sh = slide_dims.1 .0 as f64;
    let mut out = Vec::with_capacity(nodes.len());

    for orig in nodes {
        let shape_effects: Vec<&SlideAnimEffect> = timeline
            .effects
            .iter()
            .filter(|e| e.shape_id == orig.id)
            .collect();
        if shape_effects.is_empty() {
            out.push(orig.clone());
            continue;
        }

        let mut node = orig.clone();
        let mut visible = !shape_effects
            .iter()
            .any(|e| e.class == AnimPresetClass::Entrance);

        for eff in shape_effects {
            let progress = if eff.click_step < click_step {
                1.0
            } else if eff.click_step > click_step || elapsed_ms <= eff.delay_ms {
                0.0
            } else {
                (((elapsed_ms - eff.delay_ms) as f64) / (eff.duration_ms.max(1) as f64))
                    .clamp(0.0, 1.0)
            };

            match eff.class {
                AnimPresetClass::Entrance => {
                    if progress <= 0.0 {
                        continue;
                    }
                    visible = true;
                    if progress < 1.0 {
                        match eff.filter {
                            AnimFilterKind::Appear => {}
                            AnimFilterKind::Fade
                            | AnimFilterKind::Wipe(_)
                            | AnimFilterKind::Split { .. } => {
                                scale_node_opacity(&mut node, progress);
                            }
                            AnimFilterKind::Fly(dir) => {
                                let rem = 1.0 - progress;
                                let (dx, dy) = match dir {
                                    TransitionDir::Left => (-sw * 0.35 * rem, 0.0),
                                    TransitionDir::Right => (sw * 0.35 * rem, 0.0),
                                    TransitionDir::Up => (0.0, -sh * 0.35 * rem),
                                    TransitionDir::Down => (0.0, sh * 0.35 * rem),
                                };
                                translate_node_emu(&mut node, dx, dy);
                                scale_node_opacity(&mut node, (progress * 1.5).min(1.0));
                            }
                            AnimFilterKind::Zoom => {
                                let sc = 0.2 + 0.8 * progress;
                                scale_node_about_center(&mut node, sc, sc);
                                scale_node_opacity(&mut node, progress);
                            }
                            _ => scale_node_opacity(&mut node, progress),
                        }
                    }
                }
                AnimPresetClass::Exit => {
                    if progress >= 1.0 {
                        visible = false;
                    } else if progress > 0.0 {
                        scale_node_opacity(&mut node, 1.0 - progress);
                    }
                }
                AnimPresetClass::Emphasis => {
                    if progress > 0.0 {
                        match eff.filter {
                            AnimFilterKind::Rotate { by_deg } => {
                                rotate_node_about_center(&mut node, by_deg * progress);
                            }
                            AnimFilterKind::Scale { sx, sy } => {
                                let cur_sx = 1.0 + (sx - 1.0) * progress;
                                let cur_sy = 1.0 + (sy - 1.0) * progress;
                                scale_node_about_center(&mut node, cur_sx, cur_sy);
                            }
                            _ => {}
                        }
                    }
                }
                AnimPresetClass::Motion => {
                    if progress > 0.0 {
                        if let AnimFilterKind::Motion { dx_norm, dy_norm } = eff.filter {
                            translate_node_emu(
                                &mut node,
                                dx_norm * sw * progress,
                                dy_norm * sh * progress,
                            );
                        }
                    }
                }
            }
        }

        if visible {
            out.push(node);
        }
    }
    out
}

fn lerp_f64(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn lerp_u8(a: u8, b: u8, t: f64) -> u8 {
    lerp_f64(a as f64, b as f64, t).round().clamp(0.0, 255.0) as u8
}

fn lerp_rgb(a: RgbColor, b: RgbColor, t: f64) -> RgbColor {
    RgbColor {
        r: lerp_u8(a.r, b.r, t),
        g: lerp_u8(a.g, b.g, t),
        b: lerp_u8(a.b, b.b, t),
    }
}

fn smoothstep(t: f64) -> f64 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn match_morph_pairs(
    from_nodes: &[CompiledSceneNode],
    to_nodes: &[CompiledSceneNode],
) -> Vec<(usize, usize)> {
    let mut used_from = vec![false; from_nodes.len()];
    let mut used_to = vec![false; to_nodes.len()];
    let mut pairs = Vec::new();

    for (fi, fn_node) in from_nodes.iter().enumerate() {
        if fn_node.name.starts_with("!!") && fn_node.name.len() > 2 {
            for (ti, tn_node) in to_nodes.iter().enumerate() {
                if !used_to[ti] && tn_node.name == fn_node.name {
                    used_from[fi] = true;
                    used_to[ti] = true;
                    pairs.push((fi, ti));
                    break;
                }
            }
        }
    }

    for (fi, fn_node) in from_nodes.iter().enumerate() {
        if used_from[fi] || fn_node.name.trim().is_empty() {
            continue;
        }
        for (ti, tn_node) in to_nodes.iter().enumerate() {
            if !used_to[ti]
                && tn_node.name == fn_node.name
                && tn_node.preset_name == fn_node.preset_name
            {
                used_from[fi] = true;
                used_to[ti] = true;
                pairs.push((fi, ti));
                break;
            }
        }
    }

    for (fi, fn_node) in from_nodes.iter().enumerate() {
        if used_from[fi] {
            continue;
        }
        for (ti, tn_node) in to_nodes.iter().enumerate() {
            if !used_to[ti]
                && tn_node.id == fn_node.id
                && tn_node.preset_name == fn_node.preset_name
                && tn_node.table.is_none()
                && fn_node.table.is_none()
            {
                used_from[fi] = true;
                used_to[ti] = true;
                pairs.push((fi, ti));
                break;
            }
        }
    }

    pairs
}

impl PresentationSession {
    pub fn is_slide_hidden(&self, slide_index: usize) -> bool {
        let path = match self.slide_paths.get(slide_index) {
            Some(p) => p,
            None => return false,
        };
        let raw = match self.package.get_part_str(path) {
            Ok(s) => s,
            Err(_) => return false,
        };
        match parse_xml(raw) {
            Ok(doc) => matches!(doc.root.attr("show"), Some("0") | Some("false")),
            Err(_) => false,
        }
    }

    pub fn parse_slide_timing(
        &self,
        slide_index: usize,
    ) -> Result<SlideTimingTimeline, EngineError> {
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
        let raw = self.package.get_part_str(slide_path)?;
        let doc = parse_xml(raw)?;
        let mut effects = Vec::new();
        let mut cur_click = 0usize;
        let mut after_delay = 0u32;
        if let Some(timing) = doc.root.find_child("timing") {
            collect_timing_effects(timing, &mut cur_click, &mut after_delay, &mut effects);
        }
        Ok(SlideTimingTimeline {
            total_clicks: cur_click,
            effects,
        })
    }

    pub fn animation_step_count(&self, slide_index: usize) -> Result<usize, EngineError> {
        Ok(self.parse_slide_timing(slide_index)?.total_clicks)
    }

    pub fn seek_animation_raster(
        &self,
        slide_index: usize,
        click_step: usize,
        elapsed_ms: u32,
        dpi: f64,
    ) -> Result<RasterSurface, EngineError> {
        let timeline = self.parse_slide_timing(slide_index)?;
        let ctx = self.get_cached_slide_context(slide_index)?;
        let out = self.execute_render_query(slide_index, &SceneQuery::full_render())?;
        let animated_nodes = apply_timeline_to_nodes(
            &out.nodes,
            (self.slide_width, self.slide_height),
            &timeline,
            click_step,
            elapsed_ms,
        );
        let decoded_media = self.decode_slide_media_map_at_dpi(slide_index, dpi)?;
        Ok(rasterize_compiled_scene(
            (self.slide_width, self.slide_height),
            ctx.background,
            &animated_nodes,
            &out.arena,
            &decoded_media,
            dpi,
        ))
    }

    pub fn seek_animation_svg(
        &self,
        slide_index: usize,
        click_step: usize,
        elapsed_ms: u32,
    ) -> Result<String, EngineError> {
        let timeline = self.parse_slide_timing(slide_index)?;
        let ctx = self.get_cached_slide_context(slide_index)?;
        let out = self.execute_render_query(slide_index, &SceneQuery::full_render())?;
        let animated_nodes = apply_timeline_to_nodes(
            &out.nodes,
            (self.slide_width, self.slide_height),
            &timeline,
            click_step,
            elapsed_ms,
        );
        let mut raw_media = HashMap::new();
        for (rid, (_, target_path)) in &ctx.slide_rels {
            if let Some(bytes) = self.package.get_part(target_path) {
                let lower = target_path.to_ascii_lowercase();
                if lower.ends_with(".emf")
                    || lower.ends_with(".wmf")
                    || lower.ends_with(".tif")
                    || lower.ends_with(".tiff")
                {
                    if let Some(dec) = decode_image_rgba(&bytes) {
                        if let Ok(png) = encode_png_rgba(dec.width, dec.height, &dec.pixels) {
                            raw_media.insert(rid.clone(), ("image/png".to_string(), png));
                            continue;
                        }
                    }
                }
                raw_media.insert(
                    rid.clone(),
                    (mime_for_media_path(target_path).to_string(), bytes.to_vec()),
                );
            }
        }
        Ok(svg_writer::render_compiled_scene_to_svg(
            (self.slide_width, self.slide_height),
            ctx.background,
            &animated_nodes,
            &out.arena,
            &raw_media,
        ))
    }

    pub fn parse_slide_transition(
        &self,
        slide_index: usize,
    ) -> Result<SlideTransitionSpec, EngineError> {
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
        let raw = self.package.get_part_str(slide_path)?;
        let doc = parse_xml(raw)?;
        let mut candidates = Vec::new();
        find_transition_elements(&doc.root, &mut candidates);
        if candidates.is_empty() {
            return Ok(SlideTransitionSpec::default());
        }
        let mut best = parse_single_transition_el(candidates[0]);
        for cand in &candidates[1..] {
            let parsed = parse_single_transition_el(cand);
            if parsed.kind == TransitionKind::Morph
                || (best.kind == TransitionKind::None && parsed.kind != TransitionKind::None)
            {
                best = parsed;
            }
        }
        Ok(best)
    }

    pub fn preview_transition_raster(
        &self,
        from_slide: usize,
        to_slide: usize,
        progress: f64,
        dpi: f64,
    ) -> Result<RasterSurface, EngineError> {
        let t = progress.clamp(0.0, 1.0);
        if t <= 0.0 {
            return self.render_slide_raster(from_slide, dpi);
        }
        if t >= 1.0 {
            return self.render_slide_raster(to_slide, dpi);
        }

        let spec = self.parse_slide_transition(to_slide)?;
        if spec.kind == TransitionKind::Morph {
            return self.render_morph_transition_frame(from_slide, to_slide, t, dpi);
        }

        let src_a = self.render_slide_raster(from_slide, dpi)?;
        let src_b = self.render_slide_raster(to_slide, dpi)?;
        let w = src_a.width;
        let h = src_a.height;
        let mut out_px = vec![PackedRgba::BLACK; (w * h) as usize];

        match spec.kind {
            TransitionKind::None | TransitionKind::Cut => {
                if t < 0.5 {
                    out_px.copy_from_slice(&src_a.pixels);
                } else {
                    out_px.copy_from_slice(&src_b.pixels);
                }
            }
            TransitionKind::Fade { thru_black } => {
                if thru_black {
                    if t < 0.5 {
                        let k = ((1.0 - t * 2.0) * 256.0).round() as u32;
                        for (i, &pa) in src_a.pixels.iter().enumerate() {
                            out_px[i] = PackedRgba::lerp_q8(PackedRgba::BLACK, pa, k);
                        }
                    } else {
                        let k = (((t - 0.5) * 2.0) * 256.0).round() as u32;
                        for (i, &pb) in src_b.pixels.iter().enumerate() {
                            out_px[i] = PackedRgba::lerp_q8(PackedRgba::BLACK, pb, k);
                        }
                    }
                } else {
                    let k = (t * 256.0).round() as u32;
                    for i in 0..out_px.len() {
                        out_px[i] = PackedRgba::lerp_q8(src_a.pixels[i], src_b.pixels[i], k);
                    }
                }
            }
            TransitionKind::Wipe(dir) => {
                for y in 0..h {
                    let yf = (y as f64) / (h.max(1) as f64);
                    for x in 0..w {
                        let xf = (x as f64) / (w.max(1) as f64);
                        let show_b = match dir {
                            TransitionDir::Right => xf <= t,
                            TransitionDir::Left => (1.0 - xf) <= t,
                            TransitionDir::Down => yf <= t,
                            TransitionDir::Up => (1.0 - yf) <= t,
                        };
                        let idx = (y * w + x) as usize;
                        out_px[idx] = if show_b {
                            src_b.pixels[idx]
                        } else {
                            src_a.pixels[idx]
                        };
                    }
                }
            }
            TransitionKind::Push(dir)
            | TransitionKind::Cover(dir)
            | TransitionKind::Uncover(dir) => {
                let is_push = matches!(spec.kind, TransitionKind::Push(_));
                let dx = ((w as f64) * t).round() as i32;
                let dy = ((h as f64) * t).round() as i32;
                out_px.copy_from_slice(&src_a.pixels);
                for y in 0..h {
                    for x in 0..w {
                        let idx = (y * w + x) as usize;
                        let (bx, by) = match dir {
                            TransitionDir::Left => ((x as i32) - ((w as i32) - dx), y as i32),
                            TransitionDir::Right => ((x as i32) + ((w as i32) - dx), y as i32),
                            TransitionDir::Up => (x as i32, (y as i32) - ((h as i32) - dy)),
                            TransitionDir::Down => (x as i32, (y as i32) + ((h as i32) - dy)),
                        };
                        if bx >= 0 && bx < (w as i32) && by >= 0 && by < (h as i32) {
                            out_px[idx] = src_b.pixels[(by as u32 * w + bx as u32) as usize];
                        } else if is_push {
                            let (ax, ay) = match dir {
                                TransitionDir::Left => ((x as i32) + dx, y as i32),
                                TransitionDir::Right => ((x as i32) - dx, y as i32),
                                TransitionDir::Up => (x as i32, (y as i32) + dy),
                                TransitionDir::Down => (x as i32, (y as i32) - dy),
                            };
                            if ax >= 0 && ax < (w as i32) && ay >= 0 && ay < (h as i32) {
                                out_px[idx] = src_a.pixels[(ay as u32 * w + ax as u32) as usize];
                            }
                        }
                    }
                }
            }
            TransitionKind::Split { vertical, outward } => {
                for y in 0..h {
                    let dy_c = (((y as f64) / (h.max(1) as f64)) - 0.5).abs() * 2.0;
                    for x in 0..w {
                        let dx_c = (((x as f64) / (w.max(1) as f64)) - 0.5).abs() * 2.0;
                        let metric = if vertical { dx_c } else { dy_c };
                        let show_b = if outward {
                            metric <= t
                        } else {
                            (1.0 - metric) <= t
                        };
                        let idx = (y * w + x) as usize;
                        out_px[idx] = if show_b {
                            src_b.pixels[idx]
                        } else {
                            src_a.pixels[idx]
                        };
                    }
                }
            }
            TransitionKind::ShapeCircle
            | TransitionKind::ShapeDiamond
            | TransitionKind::ShapePlus => {
                for y in 0..h {
                    let ny = (((y as f64) / (h.max(1) as f64)) - 0.5) * 2.0;
                    for x in 0..w {
                        let nx = (((x as f64) / (w.max(1) as f64)) - 0.5) * 2.0;
                        let dist = match spec.kind {
                            TransitionKind::ShapeDiamond => (nx.abs() + ny.abs()) * 0.5,
                            TransitionKind::ShapePlus => nx.abs().min(ny.abs()),
                            _ => nx.hypot(ny) / std::f64::consts::SQRT_2,
                        };
                        let idx = (y * w + x) as usize;
                        out_px[idx] = if dist <= t {
                            src_b.pixels[idx]
                        } else {
                            src_a.pixels[idx]
                        };
                    }
                }
            }
            TransitionKind::Dissolve => {
                let threshold = (t * 65_535.0).round() as u32;
                for y in 0..h {
                    for x in 0..w {
                        let hash = ((x.wrapping_mul(0x045D_9F3B)) ^ (y.wrapping_mul(0x119D_E1F3)))
                            & 0xFFFF;
                        let idx = (y * w + x) as usize;
                        out_px[idx] = if hash <= threshold {
                            src_b.pixels[idx]
                        } else {
                            src_a.pixels[idx]
                        };
                    }
                }
            }
            TransitionKind::Morph => {}
        }

        Ok(RasterSurface {
            width: w,
            height: h,
            pixels: out_px,
            scissor: src_a.scissor,
        })
    }

    fn render_morph_transition_frame(
        &self,
        from_slide: usize,
        to_slide: usize,
        raw_t: f64,
        dpi: f64,
    ) -> Result<RasterSurface, EngineError> {
        let s = smoothstep(raw_t);
        let ctx_a = self.get_cached_slide_context(from_slide)?;
        let ctx_b = self.get_cached_slide_context(to_slide)?;
        let out_a = self.execute_render_query(from_slide, &SceneQuery::full_render())?;
        let out_b = self.execute_render_query(to_slide, &SceneQuery::full_render())?;

        let pairs = match_morph_pairs(&out_a.nodes, &out_b.nodes);
        let mut matched_a = vec![false; out_a.nodes.len()];
        let mut matched_b = vec![false; out_b.nodes.len()];
        for &(ia, ib) in &pairs {
            matched_a[ia] = true;
            matched_b[ib] = true;
        }

        let mut layer_a_nodes: Vec<CompiledSceneNode> = Vec::new();
        let mut layer_b_nodes: Vec<CompiledSceneNode> = Vec::new();

        for (ia, node_a) in out_a.nodes.iter().enumerate() {
            if matched_a[ia] {
                continue;
            }
            let mut copy = node_a.clone();
            scale_node_opacity(&mut copy, 1.0 - s);
            layer_a_nodes.push(copy);
        }

        for &(ia, ib) in &pairs {
            let na = &out_a.nodes[ia];
            let nb = &out_b.nodes[ib];
            let use_a = s < 0.5;
            let mut morphed = if use_a { na.clone() } else { nb.clone() };

            let wa = (na.local_size.0 .0.max(1)) as f64;
            let wb = (nb.local_size.0 .0.max(1)) as f64;
            let ha = (na.local_size.1 .0.max(1)) as f64;
            let hb = (nb.local_size.1 .0.max(1)) as f64;
            let sx_ratio = if use_a {
                lerp_f64(1.0, wb / wa, s)
            } else {
                lerp_f64(wa / wb, 1.0, s)
            };
            let sy_ratio = if use_a {
                lerp_f64(1.0, hb / ha, s)
            } else {
                lerp_f64(ha / hb, 1.0, s)
            };

            morphed.world_affine = Affine2D {
                m00: lerp_f64(na.world_affine.m00, nb.world_affine.m00, s) * sx_ratio,
                m01: lerp_f64(na.world_affine.m01, nb.world_affine.m01, s) * sy_ratio,
                m10: lerp_f64(na.world_affine.m10, nb.world_affine.m10, s) * sx_ratio,
                m11: lerp_f64(na.world_affine.m11, nb.world_affine.m11, s) * sy_ratio,
                tx: lerp_f64(na.world_affine.tx, nb.world_affine.tx, s),
                ty: lerp_f64(na.world_affine.ty, nb.world_affine.ty, s),
            };

            if let (
                FillStyle::Solid {
                    color: ca,
                    alpha: aa,
                },
                FillStyle::Solid {
                    color: cb,
                    alpha: ab,
                },
            ) = (&na.fill, &nb.fill)
            {
                morphed.fill = FillStyle::Solid {
                    color: lerp_rgb(*ca, *cb, s),
                    alpha: lerp_u8(*aa, *ab, s),
                };
            }

            if let (Some(ref sta), Some(ref stb)) = (&na.stroke, &nb.stroke) {
                let mut st = *stb;
                st.color = lerp_rgb(sta.color, stb.color, s);
                st.alpha = lerp_u8(sta.alpha, stb.alpha, s);
                st.width = Emu(lerp_f64(sta.width.0 as f64, stb.width.0 as f64, s).round() as i64);
                morphed.stroke = Some(st);
            }

            if use_a {
                layer_a_nodes.push(morphed);
            } else {
                layer_b_nodes.push(morphed);
            }
        }

        for (ib, node_b) in out_b.nodes.iter().enumerate() {
            if matched_b[ib] {
                continue;
            }
            let mut copy = node_b.clone();
            scale_node_opacity(&mut copy, s);
            layer_b_nodes.push(copy);
        }

        let media_a = self.decode_slide_media_map_at_dpi(from_slide, dpi)?;
        let media_b = self.decode_slide_media_map_at_dpi(to_slide, dpi)?;
        let bg = lerp_rgb(ctx_a.background, ctx_b.background, s);
        let mut surface = rasterize_compiled_scene(
            (self.slide_width, self.slide_height),
            bg,
            &layer_a_nodes,
            &out_a.arena,
            &media_a,
            dpi,
        );
        if !layer_b_nodes.is_empty() {
            let full_sc = PixelScissor::full(surface.width, surface.height);
            rasterize_compiled_scene_overlay(
                &mut surface,
                bg,
                &layer_b_nodes,
                &out_b.arena,
                &media_b,
                dpi,
                full_sc,
            );
        }
        Ok(surface)
    }
}
