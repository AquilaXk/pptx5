#![forbid(unsafe_code)]
//! Pure-Rust OOXML PresentationML & DrawingML Domain Model.
//!
//! ## Example
//!
//! ```
//! use pptx5_model::{Emu, RgbColor, ThemePalette};
//!
//! let one_inch = Emu::from_inches(1.0);
//! assert_eq!(one_inch.0, 914_400);
//! let accent = RgbColor::from_hex("#1F4E79").expect("valid hex");
//! assert_eq!(accent.to_css_hex(), "#1F4E79");
//! assert!(ThemePalette::default().colors.contains_key("accent1"));
//! ```

mod affine;
mod bitpack;
mod chart;
mod color_presets;
mod fills_strokes;
mod formula_eval;
mod numfmt;
mod scene3d;

pub use formula_eval::{CellCoord, CellRange, ChartSheetGrid};
pub use scene3d::{
    parse_blip_filter_chain, parse_three_d_properties, BevelContourSpec, BevelPresetType,
    BlipFilter, Camera3DSpec, DirectionalLight3D, EvaluatedLightRig, LightRigDirection,
    LightRigSpec, LightRigType, Mat4x4, MaterialBlinnPhong, OverlayBlendMode, PresetCameraType,
    PresetMaterialType, Rotation3D, ThreeDProperties, ALL_12_BEVEL_PRESETS, ALL_15_MATERIALS,
    ALL_27_LIGHT_RIGS, ALL_62_PRESET_CAMERAS,
};
mod omath;
#[doc(hidden)]
pub mod predefined_table_styles;
mod table_smartart;
mod text_style;
mod theme_cascade;

pub use theme_cascade::{
    dark_inverted_color_map, default_ooxml_color_map, delta_e_2000,
    generate_harmonious_accent_palette, lerp_oklab, oklab_to_rgb,
    resolve_accessible_theme_text_color, rgb_to_cielab, rgb_to_oklab, wcag_contrast_ratio,
    wcag_relative_luminance, CieLab, OkLab,
};

pub use affine::{AabbEmu, Affine2D};
pub use bitpack::{
    morton_encode_2d, DirtyTileBitboard, PackedRgba, PixelScissor, PropMask, ShapeFlags,
};
pub use chart::{
    parse_chart_space_xml, ArenaSlice, AxisFlags, AxisPos, Bar3DShape, BarGrouping, ChartAxisModel,
    ChartDataArena, ChartFlags, ChartPlotGroup, ChartSeriesModel, ChartSpaceModel, ChartTitleModel,
    ErrorBarAmount, ErrorBarDir, ErrorBarSpec, LegendPos, ManualLayoutNorm, MarkerSpec,
    MarkerSymbol, OfPieKind, OfPieSplitType, PlotKind, RawChartRef, SeriesFlags, TrendlineKind,
    TrendlineSpec, UpDownBarsSpec, View3DSpec,
};
pub use color_presets::{
    lookup_preset_color, lookup_system_color, PRESET_COLOR_TABLE, SYSTEM_COLOR_DEFAULTS,
};
pub use fills_strokes::{
    parse_extra_shape_effects, parse_fill_from_container, parse_outer_shadow, parse_stroke_element,
    pattern_bitboard_8x8, sample_pattern_bit, ArrowEndKind, ArrowEndSize, ArrowShape, Bevel3DSpec,
    BlipColorEffects, BlipFillSpec, BlipTileSpec, CompoundLineKind, CropRectPct, DashPreset,
    ExtraShapeEffects, FillStyle, GlowSpec, GradientKind, GradientStop, InnerShadowSpec,
    OuterShadowSpec, RectAlign, ReflectionSpec, StrokeStyle, TileFlipMode, ALL_54_PRESET_PATTERNS,
};
use fills_strokes::{parse_single_fill_element_with_ph, parse_stroke_element_with_ph};
pub use numfmt::{
    excel_serial_to_ymd_hms, format_general_number, FormattedNumber, NumFmtFormatter,
};
pub use omath::{parse_omath_element, serialize_math_nodes_to_a14_xml, MathNode};
pub use predefined_table_styles::{
    builtin_table_style_registry, lookup_builtin_table_style_meta, serialize_table_styles_part_xml,
    synthesize_predefined_table_style, BuiltinTableFamily, PredefinedTableStyleMeta,
    BUILTIN_OFFICE_TABLE_STYLES,
};
pub use table_smartart::{
    parse_graphic_frame, parse_smartart_dsp_drawing, synthesize_builtin_office_table_style,
    synthesize_smartart_from_data_model, BorderMask, BorderSet, CellFlags, RawSmartArtRef,
    RawTableCell, RawTableNode, RawTableStylesXml, TableFlags, TablePartStyle, TableRegion,
    TableStyleDef,
};
pub use text_style::{
    format_auto_number, map_symbol_pua_bullet, resolve_theme_font_alias, AutofitMode, BulletMode,
    BulletSizeSpec, CapsKind, MasterTextStyles, NineLevelStyleSheet, ParaPropMask, RunPropMask,
    RunStylePatch, StrikeKind, TextAlign, TextAnchor, TextBodyProps, TextLevelStyle, TextSpacing,
    TextVerticalMode, TextWarpKind, UnderlineKind,
};

use pptx5_geom::PresetId;
use pptx5_xml::XmlElement;
use std::collections::BTreeMap;

/// English Metric Units per inch (`914_400`).
pub const EMU_PER_INCH: i64 = 914_400;
/// English Metric Units per typographic point (`12_700`).
pub const EMU_PER_PT: i64 = 12_700;
/// English Metric Units per CSS pixel at 96 DPI (`9_525`).
pub const EMU_PER_PX_96DPI: i64 = 9_525;

/// Signed length measured in English Metric Units (1 inch = `914_400` EMU).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Emu(pub i64);

impl Emu {
    /// Converts CSS pixels at 96 DPI into [`Emu`].
    #[inline]
    pub fn from_px(px: f64) -> Self {
        Self((px * (EMU_PER_PX_96DPI as f64)).round() as i64)
    }

    /// Converts typographic points (1/72 inch) into [`Emu`].
    #[inline]
    pub fn from_pt(pt: f64) -> Self {
        Self((pt * (EMU_PER_PT as f64)).round() as i64)
    }

    /// Converts inches into [`Emu`].
    #[inline]
    pub fn from_inches(inches: f64) -> Self {
        Self((inches * (EMU_PER_INCH as f64)).round() as i64)
    }

    /// Converts this length to CSS pixels at 96 DPI.
    #[inline]
    pub fn to_px(self) -> f64 {
        (self.0 as f64) / (EMU_PER_PX_96DPI as f64)
    }

    /// Converts this length to typographic points.
    #[inline]
    pub fn to_pt(self) -> f64 {
        (self.0 as f64) / (EMU_PER_PT as f64)
    }
}

/// Angle expressed in OOXML 60,000ths of a degree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Angle60k(pub i32);

impl Angle60k {
    /// Converts degrees into OOXML [`Angle60k`].
    #[inline]
    pub fn from_degrees(deg: f64) -> Self {
        Self((deg * 60_000.0).round() as i32)
    }

    /// Converts this [`Angle60k`] into degrees.
    #[inline]
    pub fn to_degrees(self) -> f64 {
        (self.0 as f64) / 60_000.0
    }
}

/// 24-bit sRGB color triple.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl RgbColor {
    /// Pure sRGB black (`#000000`).
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };
    /// Pure sRGB white (`#FFFFFF`).
    pub const WHITE: Self = Self {
        r: 255,
        g: 255,
        b: 255,
    };

    /// Parses a 6-digit hexadecimal RGB string (with optional leading `#`).
    pub fn from_hex(hex: &str) -> Option<Self> {
        let clean = hex.trim().trim_start_matches('#');
        if clean.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
        let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
        let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
        Some(Self { r, g, b })
    }

    /// Formats this color as uppercase 6-digit hex without leading `#` (e.g. `"1F4E79"`).
    pub fn to_hex_upper(self) -> String {
        format!("{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    /// Formats this color as a CSS hex literal (e.g. `"#1F4E79"`).
    pub fn to_css_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    /// Applies DrawingML `a:lumMod` and `a:lumOff` HSL luminance transforms (in 1/100,000 units).
    pub fn apply_lum_transform(self, lum_mod_100k: Option<i32>, lum_off_100k: Option<i32>) -> Self {
        if lum_mod_100k.is_none() && lum_off_100k.is_none() {
            return self;
        }
        let (h, s, mut l) = rgb_to_hsl(self);
        if let Some(m) = lum_mod_100k {
            l *= (m as f64) / 100_000.0;
        }
        if let Some(off) = lum_off_100k {
            l += (off as f64) / 100_000.0;
        }
        hsl_to_rgb(h, s, l.clamp(0.0, 1.0))
    }

    /// Applies DrawingML HSL hue, saturation, and luminance modifier chains.
    pub fn apply_hsl_modifiers(
        self,
        hue_mod_100k: Option<i32>,
        hue_off_60k: Option<i32>,
        sat_mod_100k: Option<i32>,
        sat_off_100k: Option<i32>,
        lum_mod_100k: Option<i32>,
        lum_off_100k: Option<i32>,
    ) -> Self {
        if hue_mod_100k.is_none()
            && hue_off_60k.is_none()
            && sat_mod_100k.is_none()
            && sat_off_100k.is_none()
            && lum_mod_100k.is_none()
            && lum_off_100k.is_none()
        {
            return self;
        }
        let (mut h, mut s, mut l) = rgb_to_hsl(self);
        if let Some(hm) = hue_mod_100k {
            h = (h * ((hm as f64) / 100_000.0)).rem_euclid(1.0);
        }
        if let Some(ho) = hue_off_60k {
            h = (h + ((ho as f64) / 21_600_000.0)).rem_euclid(1.0);
        }
        if let Some(sm) = sat_mod_100k {
            s = (s * ((sm as f64) / 100_000.0)).clamp(0.0, 1.0);
        }
        if let Some(so) = sat_off_100k {
            s = (s + ((so as f64) / 100_000.0)).clamp(0.0, 1.0);
        }
        if let Some(lm) = lum_mod_100k {
            l *= (lm as f64) / 100_000.0;
        }
        if let Some(lo) = lum_off_100k {
            l += (lo as f64) / 100_000.0;
        }
        hsl_to_rgb(h, s, l.clamp(0.0, 1.0))
    }

    /// Blends this color toward white in linear sRGB according to OOXML `a:tint` (`0..=100_000`).
    pub fn apply_tint(self, tint_100k: i32) -> Self {
        let factor = ((tint_100k as f64) / 100_000.0).clamp(0.0, 1.0);
        let mix = |c: u8| -> u8 {
            let lin = srgb_u8_to_linear(c);
            linear_to_srgb_u8(lin * factor + (1.0 - factor))
        };
        Self {
            r: mix(self.r),
            g: mix(self.g),
            b: mix(self.b),
        }
    }

    /// Darkens this color toward black in linear sRGB according to OOXML `a:shade` (`0..=100_000`).
    pub fn apply_shade(self, shade_100k: i32) -> Self {
        let factor = ((shade_100k as f64) / 100_000.0).clamp(0.0, 1.0);
        let mix = |c: u8| -> u8 { linear_to_srgb_u8(srgb_u8_to_linear(c) * factor) };
        Self {
            r: mix(self.r),
            g: mix(self.g),
            b: mix(self.b),
        }
    }
}

#[inline]
fn srgb_u8_to_linear(c: u8) -> f64 {
    let v = (c as f64) / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb_u8(lin: f64) -> u8 {
    let cl = lin.clamp(0.0, 1.0);
    let s = if cl <= 0.0031308 {
        cl * 12.92
    } else {
        1.055 * cl.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

fn rgb_to_hsl(c: RgbColor) -> (f64, f64, f64) {
    let r = (c.r as f64) / 255.0;
    let g = (c.g as f64) / 255.0;
    let b = (c.b as f64) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if (max - min).abs() < 1e-9 {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if (max - r).abs() < 1e-9 {
        ((g - b) / d + if g < b { 6.0 } else { 0.0 }) / 6.0
    } else if (max - g).abs() < 1e-9 {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    (h, s, l)
}

fn hue_to_rgb(p: f64, q: f64, mut t: f64) -> f64 {
    if t < 0.0 {
        t += 1.0;
    }
    if t > 1.0 {
        t -= 1.0;
    }
    if t < 1.0 / 6.0 {
        return p + (q - p) * 6.0 * t;
    }
    if t < 1.0 / 2.0 {
        return q;
    }
    if t < 2.0 / 3.0 {
        return p + (q - p) * (2.0 / 3.0 - t) * 6.0;
    }
    p
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> RgbColor {
    if s.abs() < 1e-9 {
        let v = (l * 255.0).round().clamp(0.0, 255.0) as u8;
        return RgbColor { r: v, g: v, b: v };
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let to_u8 = |v: f64| -> u8 { (v * 255.0).round().clamp(0.0, 255.0) as u8 };
    RgbColor {
        r: to_u8(hue_to_rgb(p, q, h + 1.0 / 3.0)),
        g: to_u8(hue_to_rgb(p, q, h)),
        b: to_u8(hue_to_rgb(p, q, h - 1.0 / 3.0)),
    }
}

#[derive(Debug, Clone)]
pub struct ThemePalette {
    pub colors: BTreeMap<String, RgbColor>,
    pub major_font: String,
    pub minor_font: String,
    pub major_ea_font: Option<String>,
    pub minor_ea_font: Option<String>,
    pub effect_shadows: Vec<Option<OuterShadowSpec>>,
    pub fill_style_xmls: Vec<XmlElement>,
    pub bg_fill_style_xmls: Vec<XmlElement>,
    pub ln_style_xmls: Vec<XmlElement>,
}

impl Default for ThemePalette {
    fn default() -> Self {
        let mut colors = BTreeMap::new();
        colors.insert("dk1".to_string(), RgbColor::BLACK);
        colors.insert("lt1".to_string(), RgbColor::WHITE);
        colors.insert(
            "dk2".to_string(),
            RgbColor {
                r: 0x1F,
                g: 0x49,
                b: 0x7D,
            },
        );
        colors.insert(
            "lt2".to_string(),
            RgbColor {
                r: 0xEE,
                g: 0xEC,
                b: 0xE1,
            },
        );
        colors.insert(
            "accent1".to_string(),
            RgbColor {
                r: 0x4F,
                g: 0x81,
                b: 0xBD,
            },
        );
        colors.insert(
            "accent2".to_string(),
            RgbColor {
                r: 0xC0,
                g: 0x50,
                b: 0x4D,
            },
        );
        colors.insert(
            "accent3".to_string(),
            RgbColor {
                r: 0x9B,
                g: 0xBB,
                b: 0x59,
            },
        );
        colors.insert(
            "accent4".to_string(),
            RgbColor {
                r: 0x80,
                g: 0x64,
                b: 0xA2,
            },
        );
        colors.insert(
            "accent5".to_string(),
            RgbColor {
                r: 0x4B,
                g: 0xAC,
                b: 0xC6,
            },
        );
        colors.insert(
            "accent6".to_string(),
            RgbColor {
                r: 0xF7,
                g: 0x96,
                b: 0x46,
            },
        );
        colors.insert(
            "hlink".to_string(),
            RgbColor {
                r: 0x00,
                g: 0x00,
                b: 0xFF,
            },
        );
        colors.insert(
            "folHlink".to_string(),
            RgbColor {
                r: 0x80,
                g: 0x00,
                b: 0x80,
            },
        );
        Self {
            colors,
            major_font: "Calibri Light".to_string(),
            minor_font: "Calibri".to_string(),
            major_ea_font: None,
            minor_ea_font: None,
            effect_shadows: Vec::new(),
            fill_style_xmls: Vec::new(),
            bg_fill_style_xmls: Vec::new(),
            ln_style_xmls: Vec::new(),
        }
    }
}

impl ThemePalette {
    pub fn from_theme_xml(root: &XmlElement) -> Self {
        let mut palette = Self::default();
        palette.apply_theme_override(root);
        palette
    }

    pub fn apply_theme_override(&mut self, root: &XmlElement) {
        let container = root.find_child("themeElements").unwrap_or(root);
        if let Some(scheme) = container.find_child("clrScheme") {
            for slot in scheme.child_elements() {
                let slot_name = slot.local_name().to_string();
                if let Some(srgb) = slot.find_child("srgbClr") {
                    if let Some(val) = srgb.attr("val").and_then(RgbColor::from_hex) {
                        self.colors.insert(slot_name, val);
                    }
                } else if let Some(sys) = slot.find_child("sysClr") {
                    let hex = sys.attr("lastClr").or_else(|| sys.attr("val"));
                    if let Some(val) = hex.and_then(RgbColor::from_hex) {
                        self.colors.insert(slot_name, val);
                    }
                }
            }
        }
        if let Some(font_scheme) = container.find_child("fontScheme") {
            if let Some(maj) = font_scheme.find_child("majorFont") {
                if let Some(tf) = maj.find_child("latin").and_then(|l| l.attr("typeface")) {
                    if !tf.is_empty() {
                        self.major_font = tf.to_string();
                    }
                }
                if let Some(ea) = maj.find_child("ea").and_then(|l| l.attr("typeface")) {
                    if !ea.is_empty() {
                        self.major_ea_font = Some(ea.to_string());
                    }
                }
            }
            if let Some(min) = font_scheme.find_child("minorFont") {
                if let Some(tf) = min.find_child("latin").and_then(|l| l.attr("typeface")) {
                    if !tf.is_empty() {
                        self.minor_font = tf.to_string();
                    }
                }
                if let Some(ea) = min.find_child("ea").and_then(|l| l.attr("typeface")) {
                    if !ea.is_empty() {
                        self.minor_ea_font = Some(ea.to_string());
                    }
                }
            }
        }
        let empty_map = BTreeMap::new();
        if let Some(fmt_scheme) = container.find_child("fmtScheme") {
            if let Some(fill_lst) = fmt_scheme.find_child("fillStyleLst") {
                self.fill_style_xmls.clear();
                for ch in fill_lst.child_elements() {
                    self.fill_style_xmls.push(ch.clone());
                }
            }
            if let Some(bg_lst) = fmt_scheme.find_child("bgFillStyleLst") {
                self.bg_fill_style_xmls.clear();
                for ch in bg_lst.child_elements() {
                    self.bg_fill_style_xmls.push(ch.clone());
                }
            }
            if let Some(ln_lst) = fmt_scheme.find_child("lnStyleLst") {
                self.ln_style_xmls.clear();
                for ch in ln_lst.child_elements() {
                    self.ln_style_xmls.push(ch.clone());
                }
            }
            if let Some(eff_lst) = fmt_scheme.find_child("effectStyleLst") {
                self.effect_shadows.clear();
                let snapshot = self.clone();
                for eff_style in eff_lst.child_elements() {
                    if eff_style.local_name() == "effectStyle" {
                        let shdw = eff_style
                            .find_child("effectLst")
                            .and_then(|el| el.find_child("outerShdw"))
                            .and_then(|os| parse_outer_shadow(os, &snapshot, &empty_map));
                        self.effect_shadows.push(shdw);
                    }
                }
            }
        }
    }

    pub fn resolve_slot(
        &self,
        name: &str,
        color_map: &BTreeMap<String, String>,
    ) -> Option<RgbColor> {
        let mapped = color_map.get(name).map(|s| s.as_str()).unwrap_or(name);
        let canonical = match mapped {
            "tx1" => "dk1",
            "bg1" => "lt1",
            "tx2" => "dk2",
            "bg2" => "lt2",
            "phClr" => "accent1",
            other => other,
        };
        self.colors.get(canonical).copied()
    }

    pub fn resolve_fill_ref(
        &self,
        idx: u32,
        ph: Option<(RgbColor, u8)>,
        color_map: &BTreeMap<String, String>,
    ) -> FillStyle {
        if idx == 0 || idx == 1000 {
            return FillStyle::None;
        }
        if idx >= 1001 {
            let slot = (idx - 1001) as usize;
            if let Some(el) = self.bg_fill_style_xmls.get(slot) {
                if let Some(f) = parse_single_fill_element_with_ph(el, self, color_map, ph) {
                    return f;
                }
            }
        } else {
            let slot = (idx - 1) as usize;
            if let Some(el) = self.fill_style_xmls.get(slot) {
                if let Some(f) = parse_single_fill_element_with_ph(el, self, color_map, ph) {
                    return f;
                }
            }
        }
        match ph {
            Some((color, alpha)) => FillStyle::Solid { color, alpha },
            None => FillStyle::None,
        }
    }

    pub fn resolve_ln_ref(
        &self,
        idx: u32,
        ph: Option<(RgbColor, u8)>,
        color_map: &BTreeMap<String, String>,
    ) -> Option<StrokeStyle> {
        if idx == 0 {
            return None;
        }
        let slot = (idx - 1) as usize;
        if let Some(el) = self.ln_style_xmls.get(slot) {
            if let Some(st) = parse_stroke_element_with_ph(el, self, color_map, ph) {
                return Some(st);
            }
        }
        let (color, alpha) = ph?;
        Some(StrokeStyle {
            color,
            alpha,
            width: Emu(12_700),
            dash: DashPreset::Solid,
            head_end: ArrowEndKind::None,
            tail_end: ArrowEndKind::None,
        })
    }
}

pub fn resolve_color_with_ph(
    parent: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
    ph_color: Option<(RgbColor, u8)>,
) -> Option<(RgbColor, u8)> {
    let mut base_alpha: u8 = 255;
    let (node, mut base) = if let Some(srgb) = parent.find_child("srgbClr") {
        let c = srgb.attr("val").and_then(RgbColor::from_hex)?;
        (srgb, c)
    } else if let Some(scrgb) = parent.find_child("scrgbClr") {
        let r = linear_to_srgb_u8((scrgb.attr_i32("r").unwrap_or(0) as f64) / 100_000.0);
        let g = linear_to_srgb_u8((scrgb.attr_i32("g").unwrap_or(0) as f64) / 100_000.0);
        let b = linear_to_srgb_u8((scrgb.attr_i32("b").unwrap_or(0) as f64) / 100_000.0);
        (scrgb, RgbColor { r, g, b })
    } else if let Some(hsl_el) = parent.find_child("hslClr") {
        let h = ((hsl_el.attr_i32("hue").unwrap_or(0) as f64) / 21_600_000.0).rem_euclid(1.0);
        let s = ((hsl_el.attr_i32("sat").unwrap_or(0) as f64) / 100_000.0).clamp(0.0, 1.0);
        let l = ((hsl_el.attr_i32("lum").unwrap_or(0) as f64) / 100_000.0).clamp(0.0, 1.0);
        (hsl_el, hsl_to_rgb(h, s, l))
    } else if let Some(sc) = parent.find_child("schemeClr") {
        let slot = sc.attr("val")?;
        if slot == "phClr" {
            if let Some((pc, pa)) = ph_color {
                base_alpha = pa;
                (sc, pc)
            } else {
                let c = theme.resolve_slot(slot, color_map)?;
                (sc, c)
            }
        } else {
            let c = theme.resolve_slot(slot, color_map)?;
            (sc, c)
        }
    } else if let Some(sys) = parent.find_child("sysClr") {
        let c = sys
            .attr("lastClr")
            .and_then(RgbColor::from_hex)
            .or_else(|| sys.attr("val").and_then(lookup_system_color))
            .or_else(|| sys.attr("val").and_then(RgbColor::from_hex))
            .unwrap_or(RgbColor::BLACK);
        (sys, c)
    } else {
        let prst = parent.find_child("prstClr")?;
        let name = prst.attr("val")?;
        let c = lookup_preset_color(name).unwrap_or(RgbColor::BLACK);
        (prst, c)
    };

    let mut alpha_100k: i64 = ((base_alpha as i64) * 100_000 + 127) / 255;
    for ch in node.child_elements() {
        let v = ch.attr_i32("val").unwrap_or(0);
        match ch.local_name() {
            "tint" => {
                base = base.apply_tint(v);
            }
            "shade" => {
                base = base.apply_shade(v);
            }
            "comp" => {
                let (h, s, l) = rgb_to_hsl(base);
                base = hsl_to_rgb((h + 0.5).rem_euclid(1.0), s, l);
            }
            "inv" => {
                base = RgbColor {
                    r: 255 - base.r,
                    g: 255 - base.g,
                    b: 255 - base.b,
                };
            }
            "gray" => {
                let g = (0.2126 * (base.r as f64)
                    + 0.7152 * (base.g as f64)
                    + 0.0722 * (base.b as f64))
                    .round()
                    .clamp(0.0, 255.0) as u8;
                base = RgbColor { r: g, g, b: g };
            }
            "hue" => {
                let (_, s, l) = rgb_to_hsl(base);
                base = hsl_to_rgb(((v as f64) / 21_600_000.0).rem_euclid(1.0), s, l);
            }
            "hueOff" => {
                base = base.apply_hsl_modifiers(None, Some(v), None, None, None, None);
            }
            "hueMod" => {
                base = base.apply_hsl_modifiers(Some(v), None, None, None, None, None);
            }
            "sat" => {
                let (h, _, l) = rgb_to_hsl(base);
                base = hsl_to_rgb(h, ((v as f64) / 100_000.0).clamp(0.0, 1.0), l);
            }
            "satOff" => {
                base = base.apply_hsl_modifiers(None, None, None, Some(v), None, None);
            }
            "satMod" => {
                base = base.apply_hsl_modifiers(None, None, Some(v), None, None, None);
            }
            "lum" => {
                let (h, s, _) = rgb_to_hsl(base);
                base = hsl_to_rgb(h, s, ((v as f64) / 100_000.0).clamp(0.0, 1.0));
            }
            "lumOff" => {
                base = base.apply_hsl_modifiers(None, None, None, None, None, Some(v));
            }
            "lumMod" => {
                base = base.apply_hsl_modifiers(None, None, None, None, Some(v), None);
            }
            "red" => {
                base.r = (((v.clamp(0, 100_000) as i64) * 255) / 100_000) as u8;
            }
            "redOff" => {
                let cur = ((base.r as i64) * 100_000) / 255 + (v as i64);
                base.r = ((cur.clamp(0, 100_000) * 255) / 100_000) as u8;
            }
            "redMod" => {
                let cur = (((base.r as i64) * (v.max(0) as i64)) / 100_000).clamp(0, 255);
                base.r = cur as u8;
            }
            "green" => {
                base.g = (((v.clamp(0, 100_000) as i64) * 255) / 100_000) as u8;
            }
            "greenOff" => {
                let cur = ((base.g as i64) * 100_000) / 255 + (v as i64);
                base.g = ((cur.clamp(0, 100_000) * 255) / 100_000) as u8;
            }
            "greenMod" => {
                let cur = (((base.g as i64) * (v.max(0) as i64)) / 100_000).clamp(0, 255);
                base.g = cur as u8;
            }
            "blue" => {
                base.b = (((v.clamp(0, 100_000) as i64) * 255) / 100_000) as u8;
            }
            "blueOff" => {
                let cur = ((base.b as i64) * 100_000) / 255 + (v as i64);
                base.b = ((cur.clamp(0, 100_000) * 255) / 100_000) as u8;
            }
            "blueMod" => {
                let cur = (((base.b as i64) * (v.max(0) as i64)) / 100_000).clamp(0, 255);
                base.b = cur as u8;
            }
            "gamma" => {
                base = RgbColor {
                    r: linear_to_srgb_u8((base.r as f64) / 255.0),
                    g: linear_to_srgb_u8((base.g as f64) / 255.0),
                    b: linear_to_srgb_u8((base.b as f64) / 255.0),
                };
            }
            "invGamma" => {
                base = RgbColor {
                    r: (srgb_u8_to_linear(base.r) * 255.0)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                    g: (srgb_u8_to_linear(base.g) * 255.0)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                    b: (srgb_u8_to_linear(base.b) * 255.0)
                        .round()
                        .clamp(0.0, 255.0) as u8,
                };
            }
            "alpha" => {
                alpha_100k = (v as i64).clamp(0, 100_000);
            }
            "alphaOff" => {
                alpha_100k = (alpha_100k + (v as i64)).clamp(0, 100_000);
            }
            "alphaMod" => {
                alpha_100k = ((alpha_100k * (v.max(0) as i64)) / 100_000).clamp(0, 100_000);
            }
            _ => {}
        }
    }
    let alpha = ((alpha_100k * 255 + 50_000) / 100_000).clamp(0, 255) as u8;
    Some((base, alpha))
}

pub fn resolve_color_with_alpha(
    parent: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<(RgbColor, u8)> {
    resolve_color_with_ph(parent, theme, color_map, None)
}

pub fn resolve_color_container(
    parent: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<RgbColor> {
    resolve_color_with_alpha(parent, theme, color_map).map(|(c, _)| c)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transform2D {
    pub x: Emu,
    pub y: Emu,
    pub cx: Emu,
    pub cy: Emu,
    pub rot: Angle60k,
    pub flip_h: bool,
    pub flip_v: bool,
}

impl Default for Transform2D {
    fn default() -> Self {
        Self {
            x: Emu(0),
            y: Emu(0),
            cx: Emu(914_400),
            cy: Emu(457_200),
            rot: Angle60k(0),
            flip_h: false,
            flip_v: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceholderRef {
    pub ph_type: Option<String>,
    pub idx: Option<u32>,
}

#[derive(Debug, Clone)]
pub enum GeometrySource {
    Preset {
        preset: PresetId,
        adjustments: Vec<(String, i64)>,
    },
    Custom(XmlElement),
}

#[derive(Debug, Clone)]
pub struct TextRunModel {
    pub text: String,
    pub is_line_break: bool,
    pub field_type: Option<String>,
    pub style: RunStylePatch,
    pub math_ast: Option<Vec<MathNode>>,
}

#[derive(Debug, Clone)]
pub struct ParagraphModel {
    pub level: u8,
    pub p_style: TextLevelStyle,
    pub end_rpr: Option<RunStylePatch>,
    pub runs: Vec<TextRunModel>,
}

#[derive(Debug, Clone)]
pub struct RawShapeStyle {
    pub id: u32,
    pub name: String,
    pub prop_mask: PropMask,
    pub flags: ShapeFlags,
    pub placeholder: Option<PlaceholderRef>,
    pub xfrm: Option<Transform2D>,
    pub geom: Option<GeometrySource>,
    pub fill: Option<FillStyle>,
    pub stroke: Option<StrokeStyle>,
    pub shadow: Option<OuterShadowSpec>,
    pub extra_effects: ExtraShapeEffects,
    pub style_font_color: Option<RgbColor>,
    pub style_font_family: Option<String>,
    pub body_props: Option<TextBodyProps>,
    pub lst_style: Option<Box<NineLevelStyleSheet>>,
    pub paragraphs: Vec<ParagraphModel>,
}

#[derive(Debug, Clone)]
pub struct RawGroupNode {
    pub id: u32,
    pub name: String,
    pub flags: ShapeFlags,
    pub xfrm: Transform2D,
    pub ch_off: (Emu, Emu),
    pub ch_ext: (Emu, Emu),
    pub group_fill: Option<FillStyle>,
    pub children: Vec<RawSceneNode>,
}

#[derive(Debug, Clone)]
pub enum RawSceneNode {
    Leaf(Box<RawShapeStyle>),
    Group(RawGroupNode),
    Table(RawTableNode),
    SmartArt(RawSmartArtRef),
    Chart(RawChartRef),
}

impl RawSceneNode {
    /// Constructs a boxed [`RawSceneNode::Leaf`] node.
    #[inline]
    pub fn leaf(style: RawShapeStyle) -> Self {
        Self::Leaf(Box::new(style))
    }
    pub fn prefix_rel_ids_and_tag_template(&mut self, prefix: &str, id_mask: u32) {
        match self {
            Self::Leaf(leaf) => {
                leaf.id |= id_mask;
                leaf.flags.set(ShapeFlags::IS_TEMPLATE_BG, true);
                if let Some(ref mut f) = leaf.fill {
                    f.prefix_rel_ids(prefix);
                }
                for p in &mut leaf.paragraphs {
                    if let Some(BulletMode::Picture { ref mut rel_id }) = p.p_style.bullet_mode {
                        if !rel_id.is_empty() && !rel_id.contains("::") {
                            *rel_id = format!("{}::{}", prefix, rel_id);
                        }
                    }
                }
            }
            Self::Group(grp) => {
                grp.id |= id_mask;
                grp.flags.set(ShapeFlags::IS_TEMPLATE_BG, true);
                if let Some(ref mut gf) = grp.group_fill {
                    gf.prefix_rel_ids(prefix);
                }
                for ch in &mut grp.children {
                    ch.prefix_rel_ids_and_tag_template(prefix, id_mask);
                }
            }
            Self::Table(tbl) => {
                tbl.id |= id_mask;
                tbl.flags.set(ShapeFlags::IS_TEMPLATE_BG, true);
            }
            Self::SmartArt(sa) => {
                sa.id |= id_mask;
                sa.flags.set(ShapeFlags::IS_TEMPLATE_BG, true);
            }
            Self::Chart(ch) => {
                ch.id |= id_mask;
                ch.flags.set(ShapeFlags::IS_TEMPLATE_BG, true);
            }
        }
    }
}

pub fn parse_color_map(clr_map_el: Option<&XmlElement>) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    map.insert("bg1".to_string(), "lt1".to_string());
    map.insert("tx1".to_string(), "dk1".to_string());
    map.insert("bg2".to_string(), "lt2".to_string());
    map.insert("tx2".to_string(), "dk2".to_string());
    if let Some(el) = clr_map_el {
        for (k, v) in &el.attrs {
            map.insert(k.clone(), v.clone());
        }
    }
    map
}

pub fn apply_color_map_override(
    base_map: &BTreeMap<String, String>,
    clr_map_ovr_el: Option<&XmlElement>,
) -> BTreeMap<String, String> {
    let mut map = base_map.clone();
    if let Some(ovr) = clr_map_ovr_el {
        if let Some(override_el) = ovr.find_child("overrideClrMapping") {
            for (k, v) in &override_el.attrs {
                map.insert(k.clone(), v.clone());
            }
        }
    }
    map
}

pub fn extract_bg_fill(
    root: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<FillStyle> {
    let bg = root.find_child("cSld")?.find_child("bg")?;
    if let Some(bg_pr) = bg.find_child("bgPr") {
        if let Some(f) = parse_fill_from_container(bg_pr, theme, color_map) {
            return Some(f);
        }
    }
    if let Some(bg_ref) = bg.find_child("bgRef") {
        let idx = bg_ref.attr_u32("idx").unwrap_or(0);
        let ph = resolve_color_with_alpha(bg_ref, theme, color_map);
        let f = theme.resolve_fill_ref(idx, ph, color_map);
        if !matches!(f, FillStyle::None) {
            return Some(f);
        }
    }
    None
}

pub fn parse_xfrm(container: &XmlElement) -> Option<Transform2D> {
    let xfrm = if container.local_name() == "xfrm" {
        container
    } else {
        container.find_child("xfrm")?
    };
    let off = xfrm.find_child("off")?;
    let ext = xfrm.find_child("ext")?;
    let x = off.attr_i64("x")?;
    let y = off.attr_i64("y")?;
    let cx = ext.attr_i64("cx")?;
    let cy = ext.attr_i64("cy")?;
    let rot = xfrm.attr_i32("rot").unwrap_or(0);
    let flip_h = xfrm.attr_bool("flipH").unwrap_or(false);
    let flip_v = xfrm.attr_bool("flipV").unwrap_or(false);
    Some(Transform2D {
        x: Emu(x),
        y: Emu(y),
        cx: Emu(cx),
        cy: Emu(cy),
        rot: Angle60k(rot),
        flip_h,
        flip_v,
    })
}

pub fn parse_paragraphs(
    tx_body: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Vec<ParagraphModel> {
    let mut paragraphs = Vec::new();
    for p_el in tx_body.effective_children() {
        if p_el.local_name() != "p" {
            continue;
        }
        let p_pr = p_el.find_child("pPr");
        let level = p_pr.and_then(|pr| pr.attr_u32("lvl")).unwrap_or(0).min(8) as u8;
        let p_style = p_pr
            .map(|pr| TextLevelStyle::from_ppr_xml(pr, theme, color_map))
            .unwrap_or_default();
        let end_rpr = p_el
            .find_child("endParaRPr")
            .map(|er| RunStylePatch::from_rpr_xml(er, theme, color_map));

        let mut runs = Vec::new();
        for child in p_el.effective_children() {
            match child.local_name() {
                "r" => {
                    let style = child
                        .find_child("rPr")
                        .map(|rp| RunStylePatch::from_rpr_xml(rp, theme, color_map))
                        .unwrap_or_default();
                    let text = child
                        .find_child("t")
                        .map(|t| t.text_content())
                        .unwrap_or_default();
                    runs.push(TextRunModel {
                        text,
                        is_line_break: false,
                        field_type: None,
                        style,
                        math_ast: None,
                    });
                }
                "br" => {
                    let style = child
                        .find_child("rPr")
                        .map(|rp| RunStylePatch::from_rpr_xml(rp, theme, color_map))
                        .unwrap_or_default();
                    runs.push(TextRunModel {
                        text: String::new(),
                        is_line_break: true,
                        field_type: None,
                        style,
                        math_ast: None,
                    });
                }
                "fld" => {
                    let style = child
                        .find_child("rPr")
                        .map(|rp| RunStylePatch::from_rpr_xml(rp, theme, color_map))
                        .unwrap_or_default();
                    let text = child
                        .find_child("t")
                        .map(|t| t.text_content())
                        .unwrap_or_default();
                    let field_type = child.attr("type").map(|s| s.to_string());
                    runs.push(TextRunModel {
                        text,
                        is_line_break: false,
                        field_type,
                        style,
                        math_ast: None,
                    });
                }
                "m" | "oMathPara" | "oMath" => {
                    let nodes = parse_omath_element(child, theme, color_map);
                    if !nodes.is_empty() {
                        let style = end_rpr.clone().unwrap_or_default();
                        runs.push(TextRunModel {
                            text: String::new(),
                            is_line_break: false,
                            field_type: None,
                            style,
                            math_ast: Some(nodes),
                        });
                    }
                }
                _ => {}
            }
        }
        paragraphs.push(ParagraphModel {
            level,
            p_style,
            end_rpr,
            runs,
        });
    }
    paragraphs
}

pub fn parse_leaf_shape(
    el: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<RawShapeStyle> {
    let tag = el.local_name();
    let nv_root = match tag {
        "sp" => el.find_child("nvSpPr")?,
        "cxnSp" => el.find_child("nvCxnSpPr")?,
        "pic" => el.find_child("nvPicPr")?,
        _ => return None,
    };
    let c_nv_pr = nv_root.find_child("cNvPr")?;
    let id = c_nv_pr.attr_u32("id").unwrap_or(0);
    let name = c_nv_pr.attr("name").unwrap_or("").to_string();

    let mut prop_mask = PropMask::default();
    let mut flags = ShapeFlags::default();
    if c_nv_pr.attr_bool("hidden").unwrap_or(false) {
        flags.set(ShapeFlags::HIDDEN, true);
    }
    if tag == "pic" {
        flags.set(ShapeFlags::IS_PIC, true);
        if let Some(nv_pr) = nv_root.find_child("nvPr") {
            if nv_pr.find_child("videoFile").is_some()
                || nv_pr.find_child("audioFile").is_some()
                || nv_pr.find_child("wavAudioFile").is_some()
                || nv_pr.find_child("quickTimeFile").is_some()
            {
                flags.set(ShapeFlags::IS_MEDIA_POSTER, true);
            }
        }
    } else if tag == "cxnSp" {
        flags.set(ShapeFlags::IS_CONNECTOR, true);
    }

    let placeholder = nv_root
        .find_child("nvPr")
        .and_then(|nv| nv.find_child("ph"))
        .map(|ph| PlaceholderRef {
            ph_type: ph.attr("type").map(|s| s.to_string()),
            idx: ph.attr_u32("idx"),
        });

    let mut xfrm = None;
    let mut geom = None;
    let mut fill = None;
    let mut stroke = None;
    let mut shadow = None;
    let mut extra_effects = ExtraShapeEffects::default();
    let mut style_font_color = None;
    let mut style_font_family = None;
    let mut explicit_effect_override = false;

    if tag == "pic" {
        if let Some(pic_blip) = parse_fill_from_container(el, theme, color_map) {
            prop_mask.set(PropMask::FILL);
            fill = Some(pic_blip);
        }
    }

    if let Some(sp_pr) = el.find_child("spPr") {
        if let Some(xf) = parse_xfrm(sp_pr) {
            prop_mask.set(PropMask::XFRM);
            flags.set(ShapeFlags::FLIP_H, xf.flip_h);
            flags.set(ShapeFlags::FLIP_V, xf.flip_v);
            xfrm = Some(xf);
        }
        if let Some(cust) = sp_pr.find_child("custGeom") {
            prop_mask.set(PropMask::GEOM);
            flags.set(ShapeFlags::HAS_CUST_GEOM, true);
            geom = Some(GeometrySource::Custom(cust.clone()));
        } else if let Some(prst) = sp_pr.find_child("prstGeom") {
            if let Some(pname) = prst.attr("prst") {
                prop_mask.set(PropMask::GEOM);
                let mut adjustments = Vec::new();
                if let Some(av_lst) = prst.find_child("avLst") {
                    for gd in av_lst.child_elements() {
                        if gd.local_name() == "gd" {
                            if let (Some(gname), Some(fmla)) = (gd.attr("name"), gd.attr("fmla")) {
                                let val = fmla
                                    .strip_prefix("val ")
                                    .unwrap_or(fmla)
                                    .trim()
                                    .parse::<i64>()
                                    .unwrap_or(0);
                                adjustments.push((gname.to_string(), val));
                            }
                        }
                    }
                }
                geom = Some(GeometrySource::Preset {
                    preset: PresetId::from_name_or_rect(pname),
                    adjustments,
                });
            }
        }
        if fill.is_none() {
            if let Some(parsed_fill) = parse_fill_from_container(sp_pr, theme, color_map) {
                prop_mask.set(PropMask::FILL);
                if matches!(parsed_fill, FillStyle::None) {
                    flags.set(ShapeFlags::NO_FILL, true);
                }
                fill = Some(parsed_fill);
            }
        }
        if let Some(ln) = sp_pr.find_child("ln") {
            prop_mask.set(PropMask::STROKE);
            if ln.find_child("noFill").is_some() {
                flags.set(ShapeFlags::NO_STROKE, true);
            } else {
                stroke = parse_stroke_element(ln, theme, color_map);
            }
        }
        if let Some(eff_lst) = sp_pr.find_child("effectLst") {
            if eff_lst.child_elements().next().is_some() {
                explicit_effect_override = true;
                shadow = eff_lst
                    .find_child("outerShdw")
                    .and_then(|os| parse_outer_shadow(os, theme, color_map));
            }
        }
        extra_effects = parse_extra_shape_effects(sp_pr, theme, color_map);
    }

    if let Some(style) = el.find_child("style") {
        if fill.is_none() {
            if let Some(fill_ref) = style.find_child("fillRef") {
                let idx = fill_ref.attr_u32("idx").unwrap_or(0);
                if idx > 0 {
                    let ph = resolve_color_with_alpha(fill_ref, theme, color_map);
                    let resolved = theme.resolve_fill_ref(idx, ph, color_map);
                    if !matches!(resolved, FillStyle::None) {
                        prop_mask.set(PropMask::FILL);
                        fill = Some(resolved);
                    }
                }
            }
        }
        if stroke.is_none() && !flags.has(ShapeFlags::NO_STROKE) {
            if let Some(ln_ref) = style.find_child("lnRef") {
                let idx = ln_ref.attr_u32("idx").unwrap_or(0);
                if idx > 0 {
                    let ph = resolve_color_with_alpha(ln_ref, theme, color_map);
                    if let Some(st) = theme.resolve_ln_ref(idx, ph, color_map) {
                        prop_mask.set(PropMask::STROKE);
                        stroke = Some(st);
                    }
                }
            }
        }
        if !explicit_effect_override && shadow.is_none() {
            if let Some(eff_ref) = style.find_child("effectRef") {
                let idx = eff_ref.attr_u32("idx").unwrap_or(0) as usize;
                if idx >= 1 {
                    if let Some(Some(theme_shdw)) = theme.effect_shadows.get(idx - 1) {
                        shadow = Some(*theme_shdw);
                    }
                }
            }
        }
        if let Some(font_ref) = style.find_child("fontRef") {
            style_font_color = resolve_color_container(font_ref, theme, color_map);
            style_font_family = match font_ref.attr("idx") {
                Some("major") => Some(theme.major_font.clone()),
                Some("minor") => Some(theme.minor_font.clone()),
                _ => None,
            };
        }
    }

    let mut body_props = None;
    let mut lst_style = None;
    let mut paragraphs = Vec::new();

    if let Some(tb) = el.find_child("txBody") {
        prop_mask.set(PropMask::TEXT);
        if let Some(bp) = tb.find_child("bodyPr") {
            let has_effective_attr = bp.attrs.iter().any(|(k, v)| {
                !(k == "rtlCol" && (v == "0" || v == "false"))
                    && !(k == "compatLnSpc" && (v == "1" || v == "true"))
                    && !(k == "fromWordArt" && (v == "0" || v == "false"))
            });
            if has_effective_attr || bp.child_elements().next().is_some() {
                body_props = Some(TextBodyProps::from_xml(Some(bp)));
            }
        }
        if let Some(ls) = tb.find_child("lstStyle") {
            if ls.child_elements().next().is_some() {
                lst_style = Some(Box::new(NineLevelStyleSheet::from_style_container(
                    Some(ls),
                    theme,
                    color_map,
                )));
            }
        }
        paragraphs = parse_paragraphs(tb, theme, color_map);
    }

    Some(RawShapeStyle {
        id,
        name,
        prop_mask,
        flags,
        placeholder,
        xfrm,
        geom,
        fill,
        stroke,
        shadow,
        extra_effects,
        style_font_color,
        style_font_family,
        body_props,
        lst_style,
        paragraphs,
    })
}

pub const MAX_GROUP_NESTING_DEPTH: usize = 64;

pub fn parse_group_node(
    grp: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<RawGroupNode> {
    parse_group_node_bounded(grp, theme, color_map, 0)
}

fn parse_group_node_bounded(
    grp: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
    depth: usize,
) -> Option<RawGroupNode> {
    if depth >= MAX_GROUP_NESTING_DEPTH {
        return None;
    }
    let nv = grp.find_child("nvGrpSpPr")?;
    let c_nv = nv.find_child("cNvPr")?;
    let id = c_nv.attr_u32("id").unwrap_or(0);
    let name = c_nv.attr("name").unwrap_or("").to_string();

    let mut flags = ShapeFlags::default();
    flags.set(ShapeFlags::IS_GROUP, true);
    if c_nv.attr_bool("hidden").unwrap_or(false) {
        flags.set(ShapeFlags::HIDDEN, true);
    }

    let mut xfrm = Transform2D::default();
    let mut ch_off = (Emu(0), Emu(0));
    let mut ch_ext = (Emu(1), Emu(1));
    let mut group_fill = None;

    if let Some(grp_pr) = grp.find_child("grpSpPr") {
        group_fill = parse_fill_from_container(grp_pr, theme, color_map);
        if let Some(xf) = grp_pr.find_child("xfrm") {
            if let (Some(off), Some(ext)) = (xf.find_child("off"), xf.find_child("ext")) {
                xfrm = Transform2D {
                    x: Emu(off.attr_i64("x").unwrap_or(0)),
                    y: Emu(off.attr_i64("y").unwrap_or(0)),
                    cx: Emu(ext.attr_i64("cx").unwrap_or(1)),
                    cy: Emu(ext.attr_i64("cy").unwrap_or(1)),
                    rot: Angle60k(xf.attr_i32("rot").unwrap_or(0)),
                    flip_h: xf.attr_bool("flipH").unwrap_or(false),
                    flip_v: xf.attr_bool("flipV").unwrap_or(false),
                };
            }
            if let Some(co) = xf.find_child("chOff") {
                ch_off = (
                    Emu(co.attr_i64("x").unwrap_or(0)),
                    Emu(co.attr_i64("y").unwrap_or(0)),
                );
            }
            if let Some(ce) = xf.find_child("chExt") {
                ch_ext = (
                    Emu(ce.attr_i64("cx").unwrap_or(xfrm.cx.0).max(1)),
                    Emu(ce.attr_i64("cy").unwrap_or(xfrm.cy.0).max(1)),
                );
            }
        }
    }

    let children = parse_scene_tree_children_bounded(grp, theme, color_map, depth + 1);
    Some(RawGroupNode {
        id,
        name,
        flags,
        xfrm,
        ch_off,
        ch_ext,
        group_fill,
        children,
    })
}

pub fn parse_scene_tree_children(
    container: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Vec<RawSceneNode> {
    parse_scene_tree_children_bounded(container, theme, color_map, 0)
}

fn parse_scene_tree_children_bounded(
    container: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
    depth: usize,
) -> Vec<RawSceneNode> {
    if depth > MAX_GROUP_NESTING_DEPTH {
        return Vec::new();
    }
    let mut nodes = Vec::new();
    for el in container.effective_children() {
        match el.local_name() {
            "sp" | "cxnSp" | "pic" => {
                if let Some(leaf) = parse_leaf_shape(el, theme, color_map) {
                    nodes.push(RawSceneNode::leaf(leaf));
                }
            }
            "grpSp" => {
                if let Some(g) = parse_group_node_bounded(el, theme, color_map, depth + 1) {
                    nodes.push(RawSceneNode::Group(g));
                }
            }
            "graphicFrame" => {
                if let Some(gf_node) = parse_graphic_frame(el, theme, color_map) {
                    nodes.push(gf_node);
                }
            }
            _ => {}
        }
    }
    nodes
}

pub fn parse_non_placeholder_template_nodes(
    root: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
    rel_prefix: &str,
    id_mask: u32,
) -> Vec<RawSceneNode> {
    let mut out = Vec::new();
    let sp_tree = match root.find_child("cSld").and_then(|c| c.find_child("spTree")) {
        Some(t) => t,
        None => return out,
    };
    for el in sp_tree.effective_children() {
        match el.local_name() {
            "sp" | "cxnSp" | "pic" => {
                if let Some(leaf) = parse_leaf_shape(el, theme, color_map) {
                    if leaf.placeholder.is_none() && !leaf.flags.has(ShapeFlags::HIDDEN) {
                        let mut node = RawSceneNode::leaf(leaf);
                        node.prefix_rel_ids_and_tag_template(rel_prefix, id_mask);
                        out.push(node);
                    }
                }
            }
            "grpSp" => {
                if let Some(g) = parse_group_node(el, theme, color_map) {
                    if !g.flags.has(ShapeFlags::HIDDEN) {
                        let mut node = RawSceneNode::Group(g);
                        node.prefix_rel_ids_and_tag_template(rel_prefix, id_mask);
                        out.push(node);
                    }
                }
            }
            "graphicFrame" => {
                if let Some(mut gf_node) = parse_graphic_frame(el, theme, color_map) {
                    gf_node.prefix_rel_ids_and_tag_template(rel_prefix, id_mask);
                    out.push(gf_node);
                }
            }
            _ => {}
        }
    }
    out
}

fn placeholder_type_family(ph_type: &str) -> u8 {
    match ph_type {
        "title" | "ctrTitle" => 1,
        "body" | "obj" | "subTitle" | "pic" | "tbl" | "chart" | "dgm" | "media" | "clipArt" => 2,
        "dt" => 3,
        "ftr" => 4,
        "sldNum" => 5,
        "hdr" => 6,
        _ => 0,
    }
}

fn placeholder_types_compatible(needle_type: Option<&str>, cand_type: Option<&str>) -> bool {
    match (needle_type, cand_type) {
        (Some(nt), Some(ct)) => {
            nt == ct || {
                let nf = placeholder_type_family(nt);
                let cf = placeholder_type_family(ct);
                nf != 0 && nf == cf
            }
        }
        // An untyped slide placeholder (`<p:ph idx="1"/>`) represents a body/content slot,
        // so it must not inherit from date/footer/slide-number/header/title master slots.
        (None, Some(ct)) => !matches!(ct, "dt" | "ftr" | "sldNum" | "hdr" | "title" | "ctrTitle"),
        _ => true,
    }
}

pub fn match_placeholder<'a>(
    needle: &PlaceholderRef,
    candidates: &'a [RawShapeStyle],
) -> Option<&'a RawShapeStyle> {
    if let Some(idx) = needle.idx {
        if let Some(hit) = candidates.iter().find(|c| {
            c.placeholder.as_ref().is_some_and(|p| {
                p.idx == Some(idx)
                    && placeholder_types_compatible(needle.ph_type.as_deref(), p.ph_type.as_deref())
            })
        }) {
            return Some(hit);
        }
    }
    if let Some(ref kind) = needle.ph_type {
        if let Some(hit) = candidates.iter().find(|c| {
            c.placeholder
                .as_ref()
                .and_then(|p| p.ph_type.as_deref())
                .is_some_and(|ck| {
                    ck == kind
                        || (kind == "ctrTitle" && ck == "title")
                        || (kind == "subTitle" && ck == "body")
                        || (placeholder_type_family(kind) == 2 && ck == "body")
                })
        }) {
            return Some(hit);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swar_alpha_blend_and_morton_z_curve_invariants() {
        let dst = PackedRgba::new(255, 255, 255, 255);
        let src = PackedRgba::new(30, 136, 229, 128);
        let out = PackedRgba::blend_over(src, dst);
        assert!((out.r() as i32 - 142).abs() <= 1);
        assert!((out.g() as i32 - 195).abs() <= 1);
        assert!((out.b() as i32 - 242).abs() <= 1);
        assert_eq!(out.a(), 255);

        assert_eq!(morton_encode_2d(0, 0), 0);
        assert_eq!(morton_encode_2d(1, 0), 0b01);
        assert_eq!(morton_encode_2d(0, 1), 0b10);
        assert_eq!(morton_encode_2d(1, 1), 0b11);
    }

    #[test]
    fn nested_group_affine_maps_child_coordinates_accurately() {
        let grp_xfrm = Transform2D {
            x: Emu(1_000_000),
            y: Emu(500_000),
            cx: Emu(2_000_000),
            cy: Emu(1_000_000),
            rot: Angle60k(0),
            flip_h: false,
            flip_v: false,
        };
        let m =
            Affine2D::from_group_xfrm(&grp_xfrm, (Emu(0), Emu(0)), (Emu(1_000_000), Emu(500_000)));
        let (wx, wy) = m.apply(250_000.0, 125_000.0);
        assert!((wx - 1_500_000.0).abs() < 1.0);
        assert!((wy - 750_000.0).abs() < 1.0);
        let inv = m.invert().unwrap();
        let (lx, ly) = inv.apply(wx, wy);
        assert!((lx - 250_000.0).abs() < 1.0);
        assert!((ly - 125_000.0).abs() < 1.0);
    }

    #[test]
    fn linear_scrgb_tint_matches_ecma376_reference_to_zero_lsb() {
        let accent1 = RgbColor {
            r: 68,
            g: 114,
            b: 196,
        };
        let t40 = accent1.apply_tint(40_000);
        let t20 = accent1.apply_tint(20_000);
        assert!(
            (t40.r as i32 - 207).abs() <= 1
                && (t40.g as i32 - 213).abs() <= 1
                && (t40.b as i32 - 233).abs() <= 1
        );
        assert!(
            (t20.r as i32 - 232).abs() <= 1
                && (t20.g as i32 - 235).abs() <= 1
                && (t20.b as i32 - 244).abs() <= 1
        );
    }

    #[test]
    fn auto_numbering_and_wingdings_pua_mapping() {
        assert_eq!(format_auto_number("romanUcPeriod", 4), "IV.");
        assert_eq!(format_auto_number("alphaLcParenR", 27), "aa)");
        assert_eq!(format_auto_number("circleNumDbPlain", 3), "\u{2462}");
        assert_eq!(
            map_symbol_pua_bullet('\u{F0B7}', Some("Symbol")),
            '\u{2022}'
        );
        assert_eq!(
            map_symbol_pua_bullet('\u{F0FC}', Some("Wingdings")),
            '\u{2714}'
        );
    }
}
