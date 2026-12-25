//! Rich Fills (Solid with Alpha, Linear/Radial Gradients, 64-bit 8x8 Pattern Bitboards,
//! Cropped/Tiled/Inset Blip Pictures with Color Transforms & `asvg:svgBlip`, Group-Inherited Fills),
//! Strokes (11 Preset Dashes, Inline Custom Dashes, Compound Lines, Sized Arrowhead Ends),
//! and DrawingML Effect Specifications (`outerShdw`, `innerShdw`, `glow`, `reflection`, `softEdge`, `sp3d`).

use crate::{
    parse_blip_filter_chain, parse_three_d_properties, resolve_color_with_alpha,
    resolve_color_with_ph, BlipFilter, Emu, RgbColor, ThemePalette, ThreeDProperties,
};
use pptx5_xml::XmlElement;
use std::collections::BTreeMap;

/// Outer drop-shadow parameters parsed from DrawingML `a:outerShdw`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OuterShadowSpec {
    pub color: RgbColor,
    pub alpha: u8,
    pub blur_rad: Emu,
    pub dist: Emu,
    pub dir_60k: i32,
    pub rot_with_shape: bool,
}

/// Inner shadow parameters parsed from DrawingML `a:innerShdw`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InnerShadowSpec {
    pub color: RgbColor,
    pub alpha: u8,
    pub blur_rad: Emu,
    pub dist: Emu,
    pub dir_60k: i32,
}

/// Outer glow halo radius and color parsed from `a:glow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlowSpec {
    pub color: RgbColor,
    pub alpha: u8,
    pub rad: Emu,
}

/// Vertical reflection fade, distance, and skew parameters parsed from `a:reflection`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReflectionSpec {
    pub blur_rad: Emu,
    pub dist: Emu,
    pub start_alpha_100k: i32,
    pub end_alpha_100k: i32,
    pub end_pos_100k: i32,
}

/// Shape top/bottom bevel width, height, and preset profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Bevel3DSpec {
    pub top_w: Emu,
    pub top_h: Emu,
    pub bot_w: Emu,
    pub bot_h: Emu,
    pub extrusion_h: Emu,
    pub contour_color: Option<RgbColor>,
}

/// Aggregated non-drop-shadow visual effects attached to a shape `a:effectLst`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExtraShapeEffects {
    pub inner_shadow: Option<InnerShadowSpec>,
    pub glow: Option<GlowSpec>,
    pub reflection: Option<ReflectionSpec>,
    pub soft_edge_rad: Option<Emu>,
    pub bevel_3d: Option<Bevel3DSpec>,
    pub three_d: Option<ThreeDProperties>,
}

impl ExtraShapeEffects {
    /// Returns `true` when no glow, soft edge, reflection, inner shadow, blur, or bevel is active.
    pub fn is_empty(&self) -> bool {
        self.inner_shadow.is_none()
            && self.glow.is_none()
            && self.reflection.is_none()
            && self.soft_edge_rad.is_none()
            && self.bevel_3d.is_none()
            && self.three_d.is_none()
    }

    /// Computes the maximum extra bounding-box halo margin in EMU needed for rasterizing active effects.
    pub fn halo_margin_emu(&self) -> i64 {
        let mut m = 0i64;
        if let Some(g) = self.glow {
            m = m.max(g.rad.0 * 2);
        }
        if let Some(r) = self.reflection {
            m = m.max(r.dist.0 + r.blur_rad.0 + 914_400);
        }
        if let Some(b) = self.bevel_3d {
            m = m.max(b.extrusion_h.0 + b.top_w.0);
        }
        if let Some(td) = self.three_d {
            m = m.max(td.extrusion_h.0 * 2 + td.contour_w.0 * 2 + 228_600);
        }
        m
    }
}

/// Parses an `a:outerShdw` element inside `a:effectLst` with theme and placeholder color resolution.
pub fn parse_outer_shadow(
    shdw: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<OuterShadowSpec> {
    let blur_rad = Emu(shdw.attr_i64("blurRad").unwrap_or(0).max(0));
    let dist = Emu(shdw.attr_i64("dist").unwrap_or(0).max(0));
    let dir_60k = shdw.attr_i32("dir").unwrap_or(0);
    let rot_with_shape = shdw.attr_bool("rotWithShape").unwrap_or(true);
    let (color, alpha) =
        resolve_color_with_alpha(shdw, theme, color_map).unwrap_or((RgbColor::BLACK, 89));
    Some(OuterShadowSpec {
        color,
        alpha,
        blur_rad,
        dist,
        dir_60k,
        rot_with_shape,
    })
}

/// Parses glow, soft edge, reflection, inner shadow, blur, and 3D bevel effects from a shape properties node.
pub fn parse_extra_shape_effects(
    sp_pr: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> ExtraShapeEffects {
    let mut out = ExtraShapeEffects::default();
    if let Some(eff) = sp_pr.find_child("effectLst") {
        if let Some(is) = eff.find_child("innerShdw") {
            let (color, alpha) =
                resolve_color_with_alpha(is, theme, color_map).unwrap_or((RgbColor::BLACK, 110));
            out.inner_shadow = Some(InnerShadowSpec {
                color,
                alpha,
                blur_rad: Emu(is.attr_i64("blurRad").unwrap_or(38_100).max(0)),
                dist: Emu(is.attr_i64("dist").unwrap_or(25_400).max(0)),
                dir_60k: is.attr_i32("dir").unwrap_or(2_700_000),
            });
        }
        if let Some(gl) = eff.find_child("glow") {
            let (color, alpha) = resolve_color_with_alpha(gl, theme, color_map).unwrap_or((
                RgbColor {
                    r: 255,
                    g: 192,
                    b: 0,
                },
                150,
            ));
            out.glow = Some(GlowSpec {
                color,
                alpha,
                rad: Emu(gl.attr_i64("rad").unwrap_or(63_500).max(0)),
            });
        }
        if let Some(rf) = eff.find_child("reflection") {
            out.reflection = Some(ReflectionSpec {
                blur_rad: Emu(rf.attr_i64("blurRad").unwrap_or(6_350).max(0)),
                dist: Emu(rf.attr_i64("dist").unwrap_or(0).max(0)),
                start_alpha_100k: rf.attr_i32("stA").unwrap_or(50_000).clamp(0, 100_000),
                end_alpha_100k: rf.attr_i32("endA").unwrap_or(0).clamp(0, 100_000),
                end_pos_100k: rf
                    .attr_i32("endPos")
                    .unwrap_or(50_000)
                    .clamp(1_000, 100_000),
            });
        }
        if let Some(se) = eff.find_child("softEdge") {
            let rad = se.attr_i64("rad").unwrap_or(0).max(0);
            if rad > 0 {
                out.soft_edge_rad = Some(Emu(rad));
            }
        }
    }
    if let Some(sp3d) = sp_pr.find_child("sp3d") {
        let top = sp3d.find_child("bevelT");
        let bot = sp3d.find_child("bevelB");
        let ext_h = sp3d.attr_i64("extrusionH").unwrap_or(0).max(0);
        if top.is_some() || bot.is_some() || ext_h > 0 {
            let top_w = top
                .and_then(|b| b.attr_i64("w"))
                .unwrap_or(if top.is_some() { 76_200 } else { 0 });
            let top_h = top
                .and_then(|b| b.attr_i64("h"))
                .unwrap_or(if top.is_some() { 76_200 } else { 0 });
            let bot_w = bot.and_then(|b| b.attr_i64("w")).unwrap_or(0);
            let bot_h = bot.and_then(|b| b.attr_i64("h")).unwrap_or(0);
            let contour_color = sp3d
                .find_child("contourClr")
                .and_then(|c| resolve_color_with_alpha(c, theme, color_map))
                .map(|(c, _)| c);
            out.bevel_3d = Some(Bevel3DSpec {
                top_w: Emu(top_w.max(0)),
                top_h: Emu(top_h.max(0)),
                bot_w: Emu(bot_w.max(0)),
                bot_h: Emu(bot_h.max(0)),
                extrusion_h: Emu(ext_h),
                contour_color,
            });
        }
    }
    out.three_d = parse_three_d_properties(sp_pr, theme, color_map);
    out
}

/// Single color stop along a DrawingML gradient ramp (`pos_pct` in 0..=100_000).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GradientStop {
    pub pos_100k: i32,
    pub color: RgbColor,
    pub alpha: u8,
}

/// Linear or path (radial/rectangular/shape) DrawingML gradient geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GradientKind {
    Linear {
        angle_60k: i32,
        scaled: bool,
    },
    TiledLinear {
        angle_60k: i32,
        scaled: bool,
        tile_rect: CropRectPct,
        flip: TileFlipMode,
    },
    Radial {
        center_x_100k: i32,
        center_y_100k: i32,
    },
    FocalCircle {
        fill_to_rect: CropRectPct,
        tile_rect: CropRectPct,
        flip: TileFlipMode,
    },
    PathRect {
        left_100k: i32,
        top_100k: i32,
        right_100k: i32,
        bottom_100k: i32,
    },
    TiledPathRect {
        fill_to_rect: CropRectPct,
        tile_rect: CropRectPct,
        flip: TileFlipMode,
    },
}

/// Image source crop percentages (1/1000th of a percent) from `a:srcRect`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CropRectPct {
    pub left_100k: i32,
    pub top_100k: i32,
    pub right_100k: i32,
    pub bottom_100k: i32,
}

impl CropRectPct {
    /// Returns `true` when all four crop margins are zero.
    pub fn is_identity(&self) -> bool {
        self.left_100k == 0 && self.top_100k == 0 && self.right_100k == 0 && self.bottom_100k == 0
    }

    /// Parses `l`, `t`, `r`, and `b` crop percentages from an `a:srcRect` XML element.
    pub fn from_xml(el: &XmlElement) -> Self {
        Self {
            left_100k: el.attr_i32("l").unwrap_or(0),
            top_100k: el.attr_i32("t").unwrap_or(0),
            right_100k: el.attr_i32("r").unwrap_or(0),
            bottom_100k: el.attr_i32("b").unwrap_or(0),
        }
    }
}

/// Axis mirroring mode for tiled blip fills (`a:tile/@flip`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TileFlipMode {
    #[default]
    None,
    X,
    Y,
    XY,
}

impl TileFlipMode {
    /// Parses an OOXML `ST_TileFlipMode` attribute value.
    pub fn from_xml(s: Option<&str>) -> Self {
        match s {
            Some("x") => Self::X,
            Some("y") => Self::Y,
            Some("xy") => Self::XY,
            _ => Self::None,
        }
    }
}

/// Nine-point anchor alignment used by tiled blips and shadows (`ST_RectAlignment`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RectAlign {
    #[default]
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl RectAlign {
    /// Parses an OOXML `ST_TileFlipMode` attribute value.
    pub fn from_xml(s: Option<&str>) -> Self {
        match s {
            Some("t") => Self::Top,
            Some("tr") => Self::TopRight,
            Some("l") => Self::Left,
            Some("ctr") => Self::Center,
            Some("r") => Self::Right,
            Some("bl") => Self::BottomLeft,
            Some("b") => Self::Bottom,
            Some("br") => Self::BottomRight,
            _ => Self::TopLeft,
        }
    }

    /// Returns normalized `(x, y)` anchor fractions in `0.0..=1.0` for this alignment.
    pub fn anchor_factors(self) -> (f64, f64) {
        match self {
            Self::TopLeft => (0.0, 0.0),
            Self::Top => (0.5, 0.0),
            Self::TopRight => (1.0, 0.0),
            Self::Left => (0.0, 0.5),
            Self::Center => (0.5, 0.5),
            Self::Right => (1.0, 0.5),
            Self::BottomLeft => (0.0, 1.0),
            Self::Bottom => (0.5, 1.0),
            Self::BottomRight => (1.0, 1.0),
        }
    }
}

/// Offset, scale, flip, and alignment parameters for tiled image fills (`a:tile`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlipTileSpec {
    pub tx: Emu,
    pub ty: Emu,
    pub sx_100k: i32,
    pub sy_100k: i32,
    pub flip: TileFlipMode,
    pub algn: RectAlign,
}

/// Color adjustment modifiers (luminance, contrast, grayscale, duotone, alpha) on an image blip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BlipColorEffects {
    pub lum_bright_100k: i32,
    pub lum_contrast_100k: i32,
    pub grayscale: bool,
    pub bi_level_100k: Option<i32>,
    pub duotone: Option<(RgbColor, RgbColor)>,
}

impl BlipColorEffects {
    /// Returns `true` when all four crop margins are zero.
    pub fn is_identity(&self) -> bool {
        self.lum_bright_100k == 0
            && self.lum_contrast_100k == 0
            && !self.grayscale
            && self.bi_level_100k.is_none()
            && self.duotone.is_none()
    }
}

/// Resolved image fill descriptor referencing an OPC relationship ID, crop, tiling, and filter chain.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BlipFillSpec {
    pub rel_id: String,
    pub svg_rel_id: Option<String>,
    pub crop: CropRectPct,
    pub fill_rect: CropRectPct,
    pub tile: Option<BlipTileSpec>,
    pub effects: BlipColorEffects,
    pub filter_chain: Vec<BlipFilter>,
    pub alpha: u8,
    pub dpi: u32,
}

/// DrawingML shape or text fill variant (`noFill`, solid, gradient, blip, pattern, or group inherit).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FillStyle {
    None,
    GroupInherited,
    Solid {
        color: RgbColor,
        alpha: u8,
    },
    Gradient {
        stops: Vec<GradientStop>,
        kind: GradientKind,
    },
    Pattern {
        bitboard_8x8: u64,
        fg: RgbColor,
        bg: RgbColor,
        preset: String,
    },
    Blip(BlipFillSpec),
}

impl FillStyle {
    /// Constructs a fully opaque solid fill from an RGB color.
    #[inline]
    pub const fn solid_opaque(color: RgbColor) -> Self {
        Self::Solid { color, alpha: 255 }
    }

    /// Prefixes any embedded OPC relationship ID when merging master/layout shapes into a slide.
    pub fn prefix_rel_ids(&mut self, prefix: &str) {
        if let Self::Blip(ref mut b) = self {
            if !b.rel_id.is_empty() && !b.rel_id.contains("::") {
                b.rel_id = format!("{}::{}", prefix, b.rel_id);
            }
            if let Some(ref mut srid) = b.svg_rel_id {
                if !srid.is_empty() && !srid.contains("::") {
                    *srid = format!("{}::{}", prefix, srid);
                }
            }
        }
    }
}

/// Stroke compound line multiplicity (`sng`, `dbl`, `thickThin`, `thinThick`, `tri`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompoundLineKind {
    Single,
    Double,
    ThickThin,
    ThinThick,
    Triple,
}

impl CompoundLineKind {
    /// Parses an OOXML `ST_TileFlipMode` attribute value.
    pub fn from_xml(s: Option<&str>) -> Self {
        match s {
            Some("dbl") => Self::Double,
            Some("thickThin") => Self::ThickThin,
            Some("thinThick") => Self::ThinThick,
            Some("tri") => Self::Triple,
            _ => Self::Single,
        }
    }
}

/// DrawingML preset stroke dash pattern (`ST_PresetLineDashVal`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DashPreset {
    Solid,
    Dot,
    Dash,
    LgDash,
    DashDot,
    LgDashDot,
    LgDashDotDot,
    SysDot,
    SysDash,
    SysDashDot,
    SysDashDotDot,
    Custom([(u16, u16); 4], u8),
    Compound(CompoundLineKind),
}

impl DashPreset {
    pub fn from_xml(val: Option<&str>) -> Self {
        match val {
            Some("dot") => Self::Dot,
            Some("dash") => Self::Dash,
            Some("lgDash") => Self::LgDash,
            Some("dashDot") => Self::DashDot,
            Some("lgDashDot") => Self::LgDashDot,
            Some("lgDashDotDot") => Self::LgDashDotDot,
            Some("sysDot") => Self::SysDot,
            Some("sysDash") => Self::SysDash,
            Some("sysDashDot") => Self::SysDashDot,
            Some("sysDashDotDot") => Self::SysDashDotDot,
            _ => Self::Solid,
        }
    }

    /// Returns dash/gap length multipliers in units of stroke width.
    pub fn multipliers(self) -> &'static [f64] {
        match self {
            Self::Solid | Self::Compound(_) | Self::Custom(_, _) => &[],
            Self::Dot => &[1.0, 3.0],
            Self::SysDot => &[1.0, 1.0],
            Self::SysDash => &[3.0, 1.0],
            Self::SysDashDot => &[3.0, 1.0, 1.0, 1.0],
            Self::SysDashDotDot => &[3.0, 1.0, 1.0, 1.0, 1.0, 1.0],
            Self::Dash => &[4.0, 3.0],
            Self::LgDash => &[8.0, 3.0],
            Self::DashDot => &[4.0, 3.0, 1.0, 3.0],
            Self::LgDashDot => &[8.0, 3.0, 1.0, 3.0],
            Self::LgDashDotDot => &[8.0, 3.0, 1.0, 3.0, 1.0, 3.0],
        }
    }

    /// Writes dash/gap length multipliers into a caller-provided stack buffer.
    pub fn dynamic_multipliers(self, buf: &mut [f64; 8]) -> &[f64] {
        if let Self::Custom(pairs, cnt) = self {
            let n = (cnt as usize).min(4);
            for i in 0..n {
                buf[i * 2] = ((pairs[i].0 as f64) / 1000.0).max(0.25);
                buf[i * 2 + 1] = ((pairs[i].1 as f64) / 1000.0).max(0.25);
            }
            &buf[..n * 2]
        } else {
            self.multipliers()
        }
    }

    /// Formats this dash preset as an SVG `stroke-dasharray` string for the given pixel width.
    pub fn svg_dasharray(self, width_px: f64) -> Option<String> {
        let mut buf = [0.0f64; 8];
        let m = self.dynamic_multipliers(&mut buf);
        if m.is_empty() {
            return None;
        }
        let w = width_px.max(1.0);
        let parts: Vec<String> = m.iter().map(|k| format!("{:.2}", k * w)).collect();
        Some(parts.join(","))
    }
}

/// Line-end arrow width or length size tier (`sm`, `med`, `lg`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowEndSize {
    Sm,
    Med,
    Lg,
}

impl ArrowEndSize {
    /// Parses an OOXML `ST_TileFlipMode` attribute value.
    pub fn from_xml(s: Option<&str>) -> Self {
        match s {
            Some("sm") => Self::Sm,
            Some("lg") => Self::Lg,
            _ => Self::Med,
        }
    }

    /// Returns the stroke-width scaling factor corresponding to this arrow size tier.
    pub fn multiplier(self) -> f64 {
        match self {
            Self::Sm => 2.2,
            Self::Med => 3.2,
            Self::Lg => 5.0,
        }
    }
}

/// Geometric silhouette of a DrawingML line-end arrowhead (`ST_LineEndType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowShape {
    Triangle,
    Stealth,
    Diamond,
    Oval,
    OpenArrow,
}

/// Resolved arrowhead shape combined with its width and length size tiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowEndKind {
    None,
    Triangle,
    Stealth,
    Diamond,
    Oval,
    OpenArrow,
    Sized {
        shape: ArrowShape,
        w: ArrowEndSize,
        len: ArrowEndSize,
    },
}

impl ArrowEndKind {
    pub fn from_xml(val: Option<&str>) -> Self {
        match val {
            Some("triangle") => Self::Triangle,
            Some("stealth") => Self::Stealth,
            Some("diamond") => Self::Diamond,
            Some("oval") => Self::Oval,
            Some("arrow") => Self::OpenArrow,
            _ => Self::None,
        }
    }

    /// Parses an `a:headEnd` or `a:tailEnd` XML element into an `ArrowEndKind`.
    pub fn from_element(el: Option<&XmlElement>) -> Self {
        let e = match el {
            Some(x) => x,
            None => return Self::None,
        };
        let shape = match e.attr("type") {
            Some("triangle") => ArrowShape::Triangle,
            Some("stealth") => ArrowShape::Stealth,
            Some("diamond") => ArrowShape::Diamond,
            Some("oval") => ArrowShape::Oval,
            Some("arrow") => ArrowShape::OpenArrow,
            _ => return Self::None,
        };
        let w = ArrowEndSize::from_xml(e.attr("w"));
        let len = ArrowEndSize::from_xml(e.attr("len"));
        if w == ArrowEndSize::Med && len == ArrowEndSize::Med {
            match shape {
                ArrowShape::Triangle => Self::Triangle,
                ArrowShape::Stealth => Self::Stealth,
                ArrowShape::Diamond => Self::Diamond,
                ArrowShape::Oval => Self::Oval,
                ArrowShape::OpenArrow => Self::OpenArrow,
            }
        } else {
            Self::Sized { shape, w, len }
        }
    }

    /// Unpacks a non-empty arrowhead into `(shape, width_mult, length_mult)`.
    pub fn unpack(self) -> Option<(ArrowShape, f64, f64)> {
        match self {
            Self::None => None,
            Self::Triangle => Some((ArrowShape::Triangle, 3.2, 3.2)),
            Self::Stealth => Some((ArrowShape::Stealth, 3.2, 3.2)),
            Self::Diamond => Some((ArrowShape::Diamond, 3.2, 3.2)),
            Self::Oval => Some((ArrowShape::Oval, 3.2, 3.2)),
            Self::OpenArrow => Some((ArrowShape::OpenArrow, 3.2, 3.2)),
            Self::Sized { shape, w, len } => Some((shape, w.multiplier(), len.multiplier())),
        }
    }
}

/// Resolved DrawingML outline stroke specification (`a:ln`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StrokeStyle {
    pub color: RgbColor,
    pub alpha: u8,
    pub width: Emu,
    pub dash: DashPreset,
    pub head_end: ArrowEndKind,
    pub tail_end: ArrowEndKind,
}

impl Default for StrokeStyle {
    fn default() -> Self {
        Self::solid(RgbColor::BLACK, Emu(12_700))
    }
}

impl StrokeStyle {
    /// Constructs a solid opaque single-line stroke with the given color and EMU width.
    pub fn solid(color: RgbColor, width: Emu) -> Self {
        Self {
            color,
            alpha: 255,
            width,
            dash: DashPreset::Solid,
            head_end: ArrowEndKind::None,
            tail_end: ArrowEndKind::None,
        }
    }
}

/// All 54 ECMA-376 preset pattern fill names (`ST_PresetPatternVal`).
pub const ALL_54_PRESET_PATTERNS: [&str; 54] = [
    "pct5",
    "pct10",
    "pct20",
    "pct25",
    "pct30",
    "pct40",
    "pct50",
    "pct60",
    "pct70",
    "pct75",
    "pct80",
    "pct90",
    "horz",
    "vert",
    "ltHorz",
    "ltVert",
    "dkHorz",
    "dkVert",
    "narHorz",
    "narVert",
    "dashHorz",
    "dashVert",
    "cross",
    "dnDiag",
    "upDiag",
    "ltDnDiag",
    "ltUpDiag",
    "dkDnDiag",
    "dkUpDiag",
    "wdDnDiag",
    "wdUpDiag",
    "dashDnDiag",
    "dashUpDiag",
    "diagCross",
    "smCheck",
    "lgCheck",
    "smGrid",
    "lgGrid",
    "dotGrid",
    "smConfetti",
    "lgConfetti",
    "horzBrick",
    "diagBrick",
    "solidDmnd",
    "openDmnd",
    "dotDmnd",
    "plaid",
    "sphere",
    "weave",
    "divot",
    "shingle",
    "wave",
    "trellis",
    "zigZag",
];

/// Returns the canonical 8x8 foreground bitboard for an ECMA-376 preset pattern name.
pub fn pattern_bitboard_8x8(prst: &str) -> u64 {
    match prst.trim() {
        "pct5" => 0x0000_0008_0000_0080,
        "pct10" => 0x0020_0002_0020_0002,
        "pct15" => 0x0022_0088_0022_0088,
        "pct20" => 0x2200_8800_2200_8800,
        "pct25" => 0x2288_2288_2288_2288,
        "pct30" => 0x5522_5588_5522_5588,
        "pct35" => 0x552A_558A_552A_558A,
        "pct40" => 0x55AA_5500_55AA_5500,
        "pct45" => 0x55AA_5522_55AA_5588,
        "pct50" => 0x55AA_55AA_55AA_55AA,
        "pct55" => 0xD5AA_55BA_D5AA_55BA,
        "pct60" => 0xFFAA_55AA_FFAA_55AA,
        "pct65" => 0xFFAA_D5AA_FFAA_75AA,
        "pct70" => 0xFFDD_AA77_FFDD_AA77,
        "pct75" => 0xDD77_DD77_DD77_DD77,
        "pct80" => 0xDDFF_77FF_DDFF_77FF,
        "pct85" => 0xFDFF_7FFF_DDFF_77FF,
        "pct90" => 0xFFDF_FFFD_FFDF_FFFD,
        "pct95" => 0xFFFF_FFF7_FFFF_FF7F,
        "horz" => 0xFF00_0000_FF00_0000,
        "vert" => 0x1111_1111_1111_1111,
        "ltHorz" => 0x0000_00FF_0000_00FF,
        "ltVert" => 0x1111_1111_1111_1111,
        "dkHorz" | "wdHorz" => 0xFFFF_0000_FFFF_0000,
        "dkVert" | "wdVert" => 0x3333_3333_3333_3333,
        "narHorz" => 0x00FF_00FF_00FF_00FF,
        "narVert" => 0xAAAA_AAAA_AAAA_AAAA,
        "dashHorz" => 0x0000_0F00_0000_F000,
        "dashVert" => 0x0101_0101_1010_1010,
        "cross" => 0xFF11_1111_FF11_1111,
        "dnDiag" => 0x8040_2010_0804_0201,
        "upDiag" => 0x0102_0408_1020_4080,
        "ltDnDiag" => 0x8844_2211_8844_2211,
        "ltUpDiag" => 0x1122_4488_1122_4488,
        "dkDnDiag" => 0xCC66_3399_CC66_3399,
        "dkUpDiag" => 0x9933_66CC_9933_66CC,
        "wdDnDiag" => 0xC060_3018_0C06_0381,
        "wdUpDiag" => 0x8103_060C_1830_60C0,
        "dashDnDiag" => 0x8040_2010_0000_0000,
        "dashUpDiag" => 0x0000_0000_1020_4080,
        "diagCross" => 0x8142_2418_1824_4281,
        "smCheck" => 0x3333_CCCC_3333_CCCC,
        "lgCheck" => 0x0F0F_0F0F_F0F0_F0F0,
        "smGrid" => 0xFF11_1111_FF11_1111,
        "lgGrid" => 0xFF01_0101_0101_0101,
        "dotGrid" => 0x5500_0100_5500_0100,
        "smConfetti" => 0x0220_0801_4004_1080,
        "lgConfetti" => 0x0C30_30C0_030C_C003,
        "horzBrick" => 0xFF01_0101_FF10_1010,
        "diagBrick" => 0x8142_2418_0804_0201,
        "solidDmnd" => 0x183C_7EFF_7E3C_1800,
        "openDmnd" => 0x1824_4281_8142_2418,
        "dotDmnd" => 0x1000_4400_1000_0100,
        "plaid" => 0xFF55_FF55_0F0F_0F0F,
        "sphere" => 0x77BB_DDEE_EEBB_7700,
        "weave" => 0x8854_2245_8814_2251,
        "divot" => 0x0020_5020_0002_0502,
        "shingle" => 0x8040_201C_0304_0870,
        "wave" => 0x0036_4980_0036_4980,
        "trellis" => 0xFF66_FF99_FF66_FF99,
        "zigZag" => 0x1824_4281_0018_2442,
        _ => 0x55AA_55AA_55AA_55AA,
    }
}

/// Samples whether pixel `(x mod 8, y mod 8)` uses the foreground color in an 8x8 pattern bitboard.
#[inline(always)]
pub const fn sample_pattern_bit(bitboard: u64, x: u32, y: u32) -> bool {
    let bit_idx = ((y & 7) << 3) | (x & 7);
    ((bitboard >> bit_idx) & 1) != 0
}

fn find_svg_blip_rel_id(blip: &XmlElement) -> Option<String> {
    let ext_lst = blip.find_child("extLst")?;
    for ext in ext_lst.child_elements() {
        if ext.local_name() == "ext" {
            for child in ext.child_elements() {
                if child.local_name() == "svgBlip" {
                    if let Some(rid) = child.attr("r:embed").or_else(|| child.attr("embed")) {
                        if !rid.is_empty() {
                            return Some(rid.to_string());
                        }
                    }
                }
            }
        }
    }
    None
}

/// Parses a single fill element (`solidFill`, `gradFill`, `blipFill`, `pattFill`, `noFill`, `grpFill`) with placeholder color substitution.
pub fn parse_single_fill_element_with_ph(
    el: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
    ph_color: Option<(RgbColor, u8)>,
) -> Option<FillStyle> {
    match el.local_name() {
        "noFill" => Some(FillStyle::None),
        "grpFill" => Some(FillStyle::GroupInherited),
        "solidFill" => {
            let (color, alpha) = resolve_color_with_ph(el, theme, color_map, ph_color)?;
            Some(FillStyle::Solid { color, alpha })
        }
        "gradFill" => {
            let mut stops = Vec::new();
            if let Some(gs_lst) = el.find_child("gsLst") {
                for gs in gs_lst.child_elements() {
                    if gs.local_name() == "gs" {
                        let pos = gs.attr_i32("pos").unwrap_or(0).clamp(0, 100_000);
                        if let Some((color, alpha)) =
                            resolve_color_with_ph(gs, theme, color_map, ph_color)
                        {
                            stops.push(GradientStop {
                                pos_100k: pos,
                                color,
                                alpha,
                            });
                        }
                    }
                }
            }
            stops.sort_by_key(|s| s.pos_100k);
            if stops.is_empty() {
                return None;
            }
            let tile_rect = el
                .find_child("tileRect")
                .map(CropRectPct::from_xml)
                .unwrap_or_default();
            let flip = TileFlipMode::from_xml(el.attr("flip"));
            let has_tile = !tile_rect.is_identity() || flip != TileFlipMode::None;

            let kind = if let Some(lin) = el.find_child("lin") {
                let angle_60k = lin.attr_i32("ang").unwrap_or(0);
                let scaled = lin.attr_bool("scaled").unwrap_or(false);
                if has_tile {
                    GradientKind::TiledLinear {
                        angle_60k,
                        scaled,
                        tile_rect,
                        flip,
                    }
                } else {
                    GradientKind::Linear { angle_60k, scaled }
                }
            } else if let Some(path) = el.find_child("path") {
                let ptype = path.attr("path").unwrap_or("circle");
                let fill_to_rect = path
                    .find_child("fillToRect")
                    .map(CropRectPct::from_xml)
                    .unwrap_or(CropRectPct {
                        left_100k: 50_000,
                        top_100k: 50_000,
                        right_100k: 50_000,
                        bottom_100k: 50_000,
                    });
                if ptype == "rect" || ptype == "shape" {
                    if has_tile {
                        GradientKind::TiledPathRect {
                            fill_to_rect,
                            tile_rect,
                            flip,
                        }
                    } else {
                        GradientKind::PathRect {
                            left_100k: fill_to_rect.left_100k,
                            top_100k: fill_to_rect.top_100k,
                            right_100k: fill_to_rect.right_100k,
                            bottom_100k: fill_to_rect.bottom_100k,
                        }
                    }
                } else if has_tile {
                    GradientKind::FocalCircle {
                        fill_to_rect,
                        tile_rect,
                        flip,
                    }
                } else {
                    GradientKind::Radial {
                        center_x_100k: (fill_to_rect.left_100k
                            + (100_000 - fill_to_rect.right_100k))
                            / 2,
                        center_y_100k: (fill_to_rect.top_100k
                            + (100_000 - fill_to_rect.bottom_100k))
                            / 2,
                    }
                }
            } else if has_tile {
                GradientKind::TiledLinear {
                    angle_60k: 5_400_000,
                    scaled: false,
                    tile_rect,
                    flip,
                }
            } else {
                GradientKind::Linear {
                    angle_60k: 5_400_000,
                    scaled: false,
                }
            };
            Some(FillStyle::Gradient { stops, kind })
        }
        "pattFill" => {
            let prst = el.attr("prst").unwrap_or("pct50").to_string();
            let fg = el
                .find_child("fgClr")
                .and_then(|e| resolve_color_with_ph(e, theme, color_map, ph_color))
                .map(|(c, _)| c)
                .unwrap_or(RgbColor::BLACK);
            let bg = el
                .find_child("bgClr")
                .and_then(|e| resolve_color_with_ph(e, theme, color_map, ph_color))
                .map(|(c, _)| c)
                .unwrap_or(RgbColor::WHITE);
            Some(FillStyle::Pattern {
                bitboard_8x8: pattern_bitboard_8x8(&prst),
                fg,
                bg,
                preset: prst,
            })
        }
        "blipFill" => {
            let blip = el.find_child("blip")?;
            let raster_rid = blip
                .attr("r:embed")
                .or_else(|| blip.attr("embed"))
                .unwrap_or("")
                .to_string();
            let svg_rel_id = find_svg_blip_rel_id(blip);
            if raster_rid.is_empty() && svg_rel_id.is_none() {
                return None;
            }
            let rel_id = if !raster_rid.is_empty() {
                raster_rid
            } else {
                svg_rel_id.clone().unwrap_or_default()
            };
            let crop = el
                .find_child("srcRect")
                .map(CropRectPct::from_xml)
                .unwrap_or_default();
            let fill_rect = el
                .find_child("stretch")
                .and_then(|st| st.find_child("fillRect"))
                .map(CropRectPct::from_xml)
                .unwrap_or_default();
            let tile = el.find_child("tile").map(|tl| BlipTileSpec {
                tx: Emu(tl.attr_i64("tx").unwrap_or(0)),
                ty: Emu(tl.attr_i64("ty").unwrap_or(0)),
                sx_100k: tl.attr_i32("sx").unwrap_or(100_000),
                sy_100k: tl.attr_i32("sy").unwrap_or(100_000),
                flip: TileFlipMode::from_xml(tl.attr("flip")),
                algn: RectAlign::from_xml(tl.attr("algn")),
            });
            let alpha = blip
                .find_child("alphaModFix")
                .and_then(|a| a.attr_i32("amt"))
                .map(|amt| ((amt.clamp(0, 100_000) as i64 * 255) / 100_000) as u8)
                .unwrap_or(255);
            let mut effects = BlipColorEffects::default();
            if let Some(lum) = blip.find_child("lum") {
                effects.lum_bright_100k = lum.attr_i32("bright").unwrap_or(0);
                effects.lum_contrast_100k = lum.attr_i32("contrast").unwrap_or(0);
            }
            if blip.find_child("grayscl").is_some() {
                effects.grayscale = true;
            }
            if let Some(bl) = blip.find_child("biLevel") {
                effects.bi_level_100k = Some(bl.attr_i32("thresh").unwrap_or(50_000));
            }
            if let Some(dt) = blip.find_child("duotone") {
                let mut cols = Vec::new();
                for ch in dt.child_elements() {
                    let wrap = XmlElement {
                        name: "wrap".to_string(),
                        attrs: Vec::new(),
                        children: vec![pptx5_xml::XmlNode::Element(ch.clone())],
                    };
                    if let Some((c, _)) = resolve_color_with_ph(&wrap, theme, color_map, ph_color) {
                        cols.push(c);
                    }
                }
                if cols.len() >= 2 {
                    effects.duotone = Some((cols[0], cols[1]));
                }
            }
            let filter_chain = parse_blip_filter_chain(blip, theme, color_map, ph_color);
            let alpha_already_in_chain = filter_chain
                .iter()
                .any(|f| matches!(f, BlipFilter::AlphaModFix { .. }));
            let eff_alpha = if alpha_already_in_chain { 255 } else { alpha };
            let dpi = el.attr_u32("dpi").unwrap_or(0);
            Some(FillStyle::Blip(BlipFillSpec {
                rel_id,
                svg_rel_id,
                crop,
                fill_rect,
                tile,
                effects,
                filter_chain,
                alpha: eff_alpha,
                dpi,
            }))
        }
        _ => None,
    }
}

/// Finds and parses the first DrawingML fill child inside a container element with placeholder color substitution.
pub fn parse_fill_from_container_with_ph(
    container: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
    ph_color: Option<(RgbColor, u8)>,
) -> Option<FillStyle> {
    for tag in [
        "noFill",
        "grpFill",
        "solidFill",
        "gradFill",
        "pattFill",
        "blipFill",
    ] {
        if let Some(el) = container.find_child(tag) {
            if let Some(parsed) = parse_single_fill_element_with_ph(el, theme, color_map, ph_color)
            {
                return Some(parsed);
            }
        }
    }
    None
}

/// Finds and parses the first DrawingML fill child inside a container element.
pub fn parse_fill_from_container(
    container: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<FillStyle> {
    parse_fill_from_container_with_ph(container, theme, color_map, None)
}

/// Parses an `a:ln` outline element with optional placeholder color substitution.
pub fn parse_stroke_element_with_ph(
    ln: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
    ph_color: Option<(RgbColor, u8)>,
) -> Option<StrokeStyle> {
    if ln.find_child("noFill").is_some() {
        return None;
    }
    let width = Emu(ln.attr_i64("w").unwrap_or(12_700).max(0));
    let (color, alpha) = if let Some(sf) = ln.find_child("solidFill") {
        resolve_color_with_ph(sf, theme, color_map, ph_color)?
    } else if let Some(gf) = ln.find_child("gradFill") {
        let fill = parse_single_fill_element_with_ph(gf, theme, color_map, ph_color)?;
        match fill {
            FillStyle::Gradient { stops, .. } if !stops.is_empty() => {
                (stops[0].color, stops[0].alpha)
            }
            _ => return None,
        }
    } else {
        ph_color?
    };

    let cmpd = CompoundLineKind::from_xml(ln.attr("cmpd"));
    let dash = if cmpd != CompoundLineKind::Single {
        DashPreset::Compound(cmpd)
    } else if let Some(cd) = ln.find_child("custDash") {
        let mut pairs = [(0u16, 0u16); 4];
        let mut cnt = 0usize;
        for ds in cd.child_elements() {
            if ds.local_name() == "ds" && cnt < 4 {
                let d_val = ds.attr_i32("d").unwrap_or(100_000).max(10_000);
                let sp_val = ds.attr_i32("sp").unwrap_or(100_000).max(10_000);
                pairs[cnt] = (
                    ((d_val / 100) as u32).min(65_000) as u16,
                    ((sp_val / 100) as u32).min(65_000) as u16,
                );
                cnt += 1;
            }
        }
        if cnt > 0 {
            DashPreset::Custom(pairs, cnt as u8)
        } else {
            DashPreset::Solid
        }
    } else {
        DashPreset::from_xml(ln.find_child("prstDash").and_then(|d| d.attr("val")))
    };

    let head_end = ArrowEndKind::from_element(ln.find_child("headEnd"));
    let tail_end = ArrowEndKind::from_element(ln.find_child("tailEnd"));
    Some(StrokeStyle {
        color,
        alpha,
        width,
        dash,
        head_end,
        tail_end,
    })
}

/// Parses an `a:ln` outline element against a theme and color map.
pub fn parse_stroke_element(
    ln: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<StrokeStyle> {
    parse_stroke_element_with_ph(ln, theme, color_map, None)
}
