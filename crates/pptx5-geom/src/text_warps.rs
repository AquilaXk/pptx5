use crate::{ArenaPathRef, CmdOpcode, PathArena, SubpathFlags};
use std::f64::consts::PI;

/// All 41 ECMA-376 `ST_TextShapeType` WordArt text warp presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TextWarpPreset {
    #[default]
    TextNoShape,
    TextPlain,
    TextStop,
    TextTriangle,
    TextTriangleInverted,
    TextChevron,
    TextChevronInverted,
    TextRingInside,
    TextRingOutside,
    TextArchUp,
    TextArchDown,
    TextCircle,
    TextButton,
    TextArchUpPour,
    TextArchDownPour,
    TextCirclePour,
    TextButtonPour,
    TextCurveUp,
    TextCurveDown,
    TextCanUp,
    TextCanDown,
    TextWave1,
    TextWave2,
    TextDoubleWave1,
    TextWave4,
    TextInflate,
    TextDeflate,
    TextInflateBottom,
    TextDeflateBottom,
    TextInflateTop,
    TextDeflateTop,
    TextDeflateInflate,
    TextDeflateInflateDeflate,
    TextFadeRight,
    TextFadeLeft,
    TextFadeUp,
    TextFadeDown,
    TextSlantUp,
    TextSlantDown,
    TextCascadeUp,
    TextCascadeDown,
}

/// Exhaustive array of all 41 ECMA-376 WordArt text warp presets.
pub const ALL_41_TEXT_WARP_PRESETS: [TextWarpPreset; 41] = [
    TextWarpPreset::TextNoShape,
    TextWarpPreset::TextPlain,
    TextWarpPreset::TextStop,
    TextWarpPreset::TextTriangle,
    TextWarpPreset::TextTriangleInverted,
    TextWarpPreset::TextChevron,
    TextWarpPreset::TextChevronInverted,
    TextWarpPreset::TextRingInside,
    TextWarpPreset::TextRingOutside,
    TextWarpPreset::TextArchUp,
    TextWarpPreset::TextArchDown,
    TextWarpPreset::TextCircle,
    TextWarpPreset::TextButton,
    TextWarpPreset::TextArchUpPour,
    TextWarpPreset::TextArchDownPour,
    TextWarpPreset::TextCirclePour,
    TextWarpPreset::TextButtonPour,
    TextWarpPreset::TextCurveUp,
    TextWarpPreset::TextCurveDown,
    TextWarpPreset::TextCanUp,
    TextWarpPreset::TextCanDown,
    TextWarpPreset::TextWave1,
    TextWarpPreset::TextWave2,
    TextWarpPreset::TextDoubleWave1,
    TextWarpPreset::TextWave4,
    TextWarpPreset::TextInflate,
    TextWarpPreset::TextDeflate,
    TextWarpPreset::TextInflateBottom,
    TextWarpPreset::TextDeflateBottom,
    TextWarpPreset::TextInflateTop,
    TextWarpPreset::TextDeflateTop,
    TextWarpPreset::TextDeflateInflate,
    TextWarpPreset::TextDeflateInflateDeflate,
    TextWarpPreset::TextFadeRight,
    TextWarpPreset::TextFadeLeft,
    TextWarpPreset::TextFadeUp,
    TextWarpPreset::TextFadeDown,
    TextWarpPreset::TextSlantUp,
    TextWarpPreset::TextSlantDown,
    TextWarpPreset::TextCascadeUp,
    TextWarpPreset::TextCascadeDown,
];

/// Geometric mapping topology class for a WordArt warp preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextWarpTopology {
    Identity,
    PolarSingleGuide,
    PolarDualBand,
    DualEnvelope,
    DualButtonBand,
}

/// Named adjustment guide constraint `(name, default_val, min_val, max_val)` for a warp preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarpGuideConstraint {
    pub name: &'static str,
    pub default_val: i32,
    pub min_val: i32,
    pub max_val: i32,
}

impl TextWarpPreset {
    /// Parses an OOXML `a:prstTxWarp/@prst` attribute value.
    pub fn from_xml(prst: &str) -> Self {
        match prst.trim() {
            "" | "textNoShape" => Self::TextNoShape,
            "textPlain" => Self::TextPlain,
            "textStop" => Self::TextStop,
            "textTriangle" => Self::TextTriangle,
            "textTriangleInverted" => Self::TextTriangleInverted,
            "textChevron" => Self::TextChevron,
            "textChevronInverted" => Self::TextChevronInverted,
            "textRingInside" => Self::TextRingInside,
            "textRingOutside" => Self::TextRingOutside,
            "textArchUp" => Self::TextArchUp,
            "textArchDown" => Self::TextArchDown,
            "textCircle" => Self::TextCircle,
            "textButton" => Self::TextButton,
            "textArchUpPour" => Self::TextArchUpPour,
            "textArchDownPour" => Self::TextArchDownPour,
            "textCirclePour" => Self::TextCirclePour,
            "textButtonPour" => Self::TextButtonPour,
            "textCurveUp" => Self::TextCurveUp,
            "textCurveDown" => Self::TextCurveDown,
            "textCanUp" => Self::TextCanUp,
            "textCanDown" => Self::TextCanDown,
            "textWave1" => Self::TextWave1,
            "textWave2" => Self::TextWave2,
            "textDoubleWave1" | "textWave3" => Self::TextDoubleWave1,
            "textWave4" | "textDoubleWave2" => Self::TextWave4,
            "textInflate" => Self::TextInflate,
            "textDeflate" => Self::TextDeflate,
            "textInflateBottom" => Self::TextInflateBottom,
            "textDeflateBottom" => Self::TextDeflateBottom,
            "textInflateTop" => Self::TextInflateTop,
            "textDeflateTop" => Self::TextDeflateTop,
            "textDeflateInflate" => Self::TextDeflateInflate,
            "textDeflateInflateDeflate" => Self::TextDeflateInflateDeflate,
            "textFadeRight" => Self::TextFadeRight,
            "textFadeLeft" => Self::TextFadeLeft,
            "textFadeUp" => Self::TextFadeUp,
            "textFadeDown" => Self::TextFadeDown,
            "textSlantUp" => Self::TextSlantUp,
            "textSlantDown" => Self::TextSlantDown,
            "textCascadeUp" => Self::TextCascadeUp,
            "textCascadeDown" => Self::TextCascadeDown,
            _ => Self::TextNoShape,
        }
    }

    /// Returns the canonical OOXML `ST_TextShapeType` string for this preset.
    pub fn xml_name(self) -> &'static str {
        match self {
            Self::TextNoShape => "textNoShape",
            Self::TextPlain => "textPlain",
            Self::TextStop => "textStop",
            Self::TextTriangle => "textTriangle",
            Self::TextTriangleInverted => "textTriangleInverted",
            Self::TextChevron => "textChevron",
            Self::TextChevronInverted => "textChevronInverted",
            Self::TextRingInside => "textRingInside",
            Self::TextRingOutside => "textRingOutside",
            Self::TextArchUp => "textArchUp",
            Self::TextArchDown => "textArchDown",
            Self::TextCircle => "textCircle",
            Self::TextButton => "textButton",
            Self::TextArchUpPour => "textArchUpPour",
            Self::TextArchDownPour => "textArchDownPour",
            Self::TextCirclePour => "textCirclePour",
            Self::TextButtonPour => "textButtonPour",
            Self::TextCurveUp => "textCurveUp",
            Self::TextCurveDown => "textCurveDown",
            Self::TextCanUp => "textCanUp",
            Self::TextCanDown => "textCanDown",
            Self::TextWave1 => "textWave1",
            Self::TextWave2 => "textWave2",
            Self::TextDoubleWave1 => "textDoubleWave1",
            Self::TextWave4 => "textWave4",
            Self::TextInflate => "textInflate",
            Self::TextDeflate => "textDeflate",
            Self::TextInflateBottom => "textInflateBottom",
            Self::TextDeflateBottom => "textDeflateBottom",
            Self::TextInflateTop => "textInflateTop",
            Self::TextDeflateTop => "textDeflateTop",
            Self::TextDeflateInflate => "textDeflateInflate",
            Self::TextDeflateInflateDeflate => "textDeflateInflateDeflate",
            Self::TextFadeRight => "textFadeRight",
            Self::TextFadeLeft => "textFadeLeft",
            Self::TextFadeUp => "textFadeUp",
            Self::TextFadeDown => "textFadeDown",
            Self::TextSlantUp => "textSlantUp",
            Self::TextSlantDown => "textSlantDown",
            Self::TextCascadeUp => "textCascadeUp",
            Self::TextCascadeDown => "textCascadeDown",
        }
    }

    /// Returns `true` when this preset applies a non-identity deformation.
    #[inline]
    pub fn is_active(self) -> bool {
        self != Self::TextNoShape
    }

    /// Returns the geometric mapping topology class for this warp preset.
    #[inline]
    pub fn topology(self) -> TextWarpTopology {
        match self {
            Self::TextNoShape => TextWarpTopology::Identity,
            Self::TextArchUp | Self::TextArchDown | Self::TextCircle => {
                TextWarpTopology::PolarSingleGuide
            }
            Self::TextButton => TextWarpTopology::DualButtonBand,
            Self::TextArchUpPour
            | Self::TextArchDownPour
            | Self::TextCirclePour
            | Self::TextButtonPour => TextWarpTopology::PolarDualBand,
            _ => TextWarpTopology::DualEnvelope,
        }
    }

    /// Returns `true` when the preset maps text along a circular or elliptical polar path.
    #[inline]
    pub fn is_polar_path(self) -> bool {
        matches!(
            self.topology(),
            TextWarpTopology::PolarSingleGuide
                | TextWarpTopology::PolarDualBand
                | TextWarpTopology::DualButtonBand
        )
    }

    /// Returns `true` when the preset uses a single polar arc guide rather than a dual-band ring.
    #[inline]
    pub fn is_polar_single_guide(self) -> bool {
        matches!(
            self,
            Self::TextArchUp | Self::TextArchDown | Self::TextCircle | Self::TextButton
        )
    }

    /// Returns the ECMA-376 adjustment guide constraints for this preset.
    pub fn guide_constraints(self) -> &'static [WarpGuideConstraint] {
        match self {
            Self::TextNoShape | Self::TextPlain => &[],
            Self::TextStop => &[WarpGuideConstraint {
                name: "adj",
                default_val: 25_000,
                min_val: 6_250,
                max_val: 50_000,
            }],
            Self::TextTriangle | Self::TextTriangleInverted => &[WarpGuideConstraint {
                name: "adj",
                default_val: 50_000,
                min_val: 0,
                max_val: 100_000,
            }],
            Self::TextChevron | Self::TextChevronInverted => &[WarpGuideConstraint {
                name: "adj",
                default_val: 25_000,
                min_val: 0,
                max_val: 100_000,
            }],
            Self::TextRingInside | Self::TextRingOutside => &[WarpGuideConstraint {
                name: "adj",
                default_val: 25_000,
                min_val: 10_000,
                max_val: 75_000,
            }],
            Self::TextArchUp => &[WarpGuideConstraint {
                name: "adj",
                default_val: 10_800_000,
                min_val: 0,
                max_val: 21_599_999,
            }],
            Self::TextArchDown => &[WarpGuideConstraint {
                name: "adj",
                default_val: 0,
                min_val: 0,
                max_val: 21_599_999,
            }],
            Self::TextCircle => &[WarpGuideConstraint {
                name: "adj",
                default_val: 0,
                min_val: 0,
                max_val: 21_599_999,
            }],
            Self::TextButton => &[WarpGuideConstraint {
                name: "adj",
                default_val: 10_800_000,
                min_val: 0,
                max_val: 21_599_999,
            }],
            Self::TextArchUpPour | Self::TextCirclePour | Self::TextButtonPour => &[
                WarpGuideConstraint {
                    name: "adj1",
                    default_val: 10_800_000,
                    min_val: 0,
                    max_val: 21_599_999,
                },
                WarpGuideConstraint {
                    name: "adj2",
                    default_val: 50_000,
                    min_val: 15_000,
                    max_val: 85_000,
                },
            ],
            Self::TextArchDownPour => &[
                WarpGuideConstraint {
                    name: "adj1",
                    default_val: 0,
                    min_val: 0,
                    max_val: 21_599_999,
                },
                WarpGuideConstraint {
                    name: "adj2",
                    default_val: 50_000,
                    min_val: 15_000,
                    max_val: 85_000,
                },
            ],
            Self::TextCurveUp | Self::TextCurveDown => &[WarpGuideConstraint {
                name: "adj",
                default_val: 45_977,
                min_val: 0,
                max_val: 91_954,
            }],
            Self::TextCanUp => &[WarpGuideConstraint {
                name: "adj",
                default_val: 18_519,
                min_val: 0,
                max_val: 50_000,
            }],
            Self::TextCanDown => &[WarpGuideConstraint {
                name: "adj",
                default_val: 81_481,
                min_val: 50_000,
                max_val: 100_000,
            }],
            Self::TextWave1 | Self::TextWave2 => &[
                WarpGuideConstraint {
                    name: "adj1",
                    default_val: 12_500,
                    min_val: 0,
                    max_val: 38_793,
                },
                WarpGuideConstraint {
                    name: "adj2",
                    default_val: 0,
                    min_val: -38_793,
                    max_val: 38_793,
                },
            ],
            Self::TextDoubleWave1 | Self::TextWave4 => &[
                WarpGuideConstraint {
                    name: "adj1",
                    default_val: 6_250,
                    min_val: 0,
                    max_val: 19_397,
                },
                WarpGuideConstraint {
                    name: "adj2",
                    default_val: 0,
                    min_val: -19_397,
                    max_val: 19_397,
                },
            ],
            Self::TextInflate | Self::TextDeflate => &[WarpGuideConstraint {
                name: "adj",
                default_val: 18_750,
                min_val: 0,
                max_val: 46_875,
            }],
            Self::TextInflateBottom | Self::TextDeflateBottom => &[WarpGuideConstraint {
                name: "adj",
                default_val: 62_500,
                min_val: 6_250,
                max_val: 100_000,
            }],
            Self::TextInflateTop | Self::TextDeflateTop => &[WarpGuideConstraint {
                name: "adj",
                default_val: 37_500,
                min_val: 0,
                max_val: 93_750,
            }],
            Self::TextDeflateInflate => &[WarpGuideConstraint {
                name: "adj",
                default_val: 24_074,
                min_val: 5_556,
                max_val: 94_444,
            }],
            Self::TextDeflateInflateDeflate => &[WarpGuideConstraint {
                name: "adj",
                default_val: 16_667,
                min_val: 3_704,
                max_val: 48_148,
            }],
            Self::TextFadeRight | Self::TextFadeLeft | Self::TextFadeUp | Self::TextFadeDown => {
                &[WarpGuideConstraint {
                    name: "adj",
                    default_val: 33_333,
                    min_val: 0,
                    max_val: 50_000,
                }]
            }
            Self::TextSlantUp => &[WarpGuideConstraint {
                name: "adj",
                default_val: 55_556,
                min_val: 0,
                max_val: 100_000,
            }],
            Self::TextSlantDown => &[WarpGuideConstraint {
                name: "adj",
                default_val: 44_444,
                min_val: 0,
                max_val: 100_000,
            }],
            Self::TextCascadeUp | Self::TextCascadeDown => &[WarpGuideConstraint {
                name: "adj",
                default_val: 44_444,
                min_val: 5_556,
                max_val: 100_000,
            }],
        }
    }

    /// Returns the default `(adj1, adj2)` guide values in 1/100,000th units.
    pub fn default_adjustments(self) -> (i32, i32) {
        let g = self.guide_constraints();
        let a1 = g.first().map(|c| c.default_val).unwrap_or(0);
        let a2 = g.get(1).map(|c| c.default_val).unwrap_or(0);
        (a1, a2)
    }
}

/// WordArt warp preset paired with up to two optional user adjustment overrides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextWarpSpec {
    pub preset: TextWarpPreset,
    pub adj1: Option<i32>,
    pub adj2: Option<i32>,
}

impl TextWarpSpec {
    /// Identity warp specification (`textNoShape`, no adjustments).
    pub const NONE: Self = Self {
        preset: TextWarpPreset::TextNoShape,
        adj1: None,
        adj2: None,
    };

    /// Creates a warp specification using default adjustments for `preset`.
    pub fn from_preset(preset: TextWarpPreset) -> Self {
        Self {
            preset,
            adj1: None,
            adj2: None,
        }
    }

    /// Creates a warp specification with explicit optional `adj1` and `adj2` overrides.
    pub fn with_adjustments(preset: TextWarpPreset, adj1: Option<i32>, adj2: Option<i32>) -> Self {
        Self { preset, adj1, adj2 }
    }

    /// Returns `true` when this warp specification deforms glyph geometry.
    #[inline]
    pub fn is_active(&self) -> bool {
        self.preset.is_active()
    }

    /// Returns clamped `(adj1, adj2)` values falling back to preset defaults.
    pub fn resolved_adjustments(&self) -> (i32, i32) {
        let g = self.preset.guide_constraints();
        let a1 = match g.first() {
            Some(c) => self
                .adj1
                .unwrap_or(c.default_val)
                .clamp(c.min_val, c.max_val),
            None => self.adj1.unwrap_or(0),
        };
        let a2 = match g.get(1) {
            Some(c) => self
                .adj2
                .unwrap_or(c.default_val)
                .clamp(c.min_val, c.max_val),
            None => self.adj2.unwrap_or(0),
        };
        (a1, a2)
    }

    /// Parses `a:prstTxWarp/@prst` and child `a:gd` name/formula pairs into a `TextWarpSpec`.
    pub fn parse_guides(prst_attr: &str, guides: &[(&str, &str)]) -> Self {
        let preset = TextWarpPreset::from_xml(prst_attr);
        let mut adj1 = None;
        let mut adj2 = None;
        for &(gname, fmla) in guides {
            let trimmed = fmla.trim();
            let val_str = trimmed.strip_prefix("val ").unwrap_or(trimmed).trim();
            if let Ok(parsed) = val_str.parse::<i32>() {
                match gname.trim() {
                    "adj" | "adj1" => adj1 = Some(parsed),
                    "adj2" => adj2 = Some(parsed),
                    _ => {
                        if adj1.is_none() {
                            adj1 = Some(parsed);
                        } else if adj2.is_none() {
                            adj2 = Some(parsed);
                        }
                    }
                }
            }
        }
        Self { preset, adj1, adj2 }
    }

    /// Returns the active guide `(name, value)` pairs for OOXML round-trip serialization.
    pub fn serialized_guides(&self) -> Vec<(&'static str, i32)> {
        let constraints = self.preset.guide_constraints();
        let mut out = Vec::new();
        if let Some(c0) = constraints.first() {
            if let Some(v1) = self.adj1 {
                out.push((c0.name, v1.clamp(c0.min_val, c0.max_val)));
            }
        }
        if let Some(c1) = constraints.get(1) {
            if let Some(v2) = self.adj2 {
                out.push((c1.name, v2.clamp(c1.min_val, c1.max_val)));
            }
        }
        out
    }

    /// Serializes this warp specification to an `<a:prstTxWarp>` XML fragment.
    pub fn to_ooxml_fragment(&self) -> String {
        if !self.is_active() {
            return "<a:prstTxWarp prst=\"textNoShape\"/>".to_string();
        }
        let guides = self.serialized_guides();
        if guides.is_empty() {
            return format!(
                "<a:prstTxWarp prst=\"{}\"><a:avLst/></a:prstTxWarp>",
                self.preset.xml_name()
            );
        }
        let mut xml = format!(
            "<a:prstTxWarp prst=\"{}\"><a:avLst>",
            self.preset.xml_name()
        );
        for (name, val) in guides {
            xml.push_str(&format!("<a:gd name=\"{}\" fmla=\"val {}\"/>", name, val));
        }
        xml.push_str("</a:avLst></a:prstTxWarp>");
        xml
    }
}

/// Local 2D tangent/normal frame `(pos, tangent, normal, scale)` sampled along a warp curve.
#[derive(Debug, Clone, Copy)]
pub struct WarpFrame2D {
    pub origin_x: f64,
    pub origin_y: f64,
    pub tangent_x: f64,
    pub tangent_y: f64,
    pub normal_x: f64,
    pub normal_y: f64,
    pub band_height: f64,
}

/// Arc-length parameterized 129-sample lookup table for constant-speed glyph placement along a warp.
#[derive(Debug, Clone)]
pub struct WarpGuideLut {
    pub spec: TextWarpSpec,
    pub frame_w: f64,
    pub frame_h: f64,
    samples_u: [f64; 65],
    cum_top_len: [f64; 65],
    cum_mid_len: [f64; 65],
    cum_bot_len: [f64; 65],
}

impl WarpGuideLut {
    /// Builds a 129-sample arc-length lookup table for `spec` inside a `(frame_w, frame_h)` box.
    pub fn build(spec: TextWarpSpec, frame_w: f64, frame_h: f64) -> Self {
        let mut samples_u = [0.0f64; 65];
        let mut cum_top_len = [0.0f64; 65];
        let mut cum_mid_len = [0.0f64; 65];
        let mut cum_bot_len = [0.0f64; 65];

        let mut prev_top = evaluate_warp_point(spec, 0.0, 0.0, frame_w, frame_h);
        let mut prev_mid = evaluate_warp_point(spec, 0.0, 0.5, frame_w, frame_h);
        let mut prev_bot = evaluate_warp_point(spec, 0.0, 1.0, frame_w, frame_h);

        for i in 1..=64 {
            let u = (i as f64) / 64.0;
            samples_u[i] = u;
            let cur_top = evaluate_warp_point(spec, u, 0.0, frame_w, frame_h);
            let cur_mid = evaluate_warp_point(spec, u, 0.5, frame_w, frame_h);
            let cur_bot = evaluate_warp_point(spec, u, 1.0, frame_w, frame_h);

            cum_top_len[i] =
                cum_top_len[i - 1] + (cur_top.0 - prev_top.0).hypot(cur_top.1 - prev_top.1);
            cum_mid_len[i] =
                cum_mid_len[i - 1] + (cur_mid.0 - prev_mid.0).hypot(cur_mid.1 - prev_mid.1);
            cum_bot_len[i] =
                cum_bot_len[i - 1] + (cur_bot.0 - prev_bot.0).hypot(cur_bot.1 - prev_bot.1);

            prev_top = cur_top;
            prev_mid = cur_mid;
            prev_bot = cur_bot;
        }

        Self {
            spec,
            frame_w,
            frame_h,
            samples_u,
            cum_top_len,
            cum_mid_len,
            cum_bot_len,
        }
    }

    /// Returns the total Euclidean arc length of the warp midline.
    #[inline]
    pub fn total_midline_arc_length(&self) -> f64 {
        self.cum_mid_len[64]
    }

    /// Returns the total Euclidean arc length of the warp top envelope.
    #[inline]
    pub fn total_top_arc_length(&self) -> f64 {
        self.cum_top_len[64]
    }

    /// Returns the total Euclidean arc length of the warp bottom envelope.
    #[inline]
    pub fn total_bottom_arc_length(&self) -> f64 {
        self.cum_bot_len[64]
    }

    /// Inverts arc-length fraction `frac` in `0.0..=1.0` to curve parameter `u` via binary search.
    pub fn parameter_u_for_arc_fraction(&self, frac: f64) -> f64 {
        let f = frac.clamp(0.0, 1.0);
        let total = self.cum_mid_len[64];
        if total <= 1e-6 {
            return f;
        }
        let target = f * total;
        let mut lo = 0usize;
        let mut hi = 64usize;
        while lo + 1 < hi {
            let mid = (lo + hi) / 2;
            if self.cum_mid_len[mid] < target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let seg_l = (self.cum_mid_len[hi] - self.cum_mid_len[lo]).max(1e-9);
        let alpha = ((target - self.cum_mid_len[lo]) / seg_l).clamp(0.0, 1.0);
        self.samples_u[lo] + (self.samples_u[hi] - self.samples_u[lo]) * alpha
    }

    /// Samples position, tangent, normal, and local height scale at arc fraction `frac_s` and vertical coordinate `v`.
    pub fn sample_frame_at(&self, frac_s: f64, v: f64) -> WarpFrame2D {
        let u = self.parameter_u_for_arc_fraction(frac_s);
        let eps = 0.005;
        let u0 = (u - eps).max(0.0);
        let u1 = (u + eps).min(1.0);
        let p_top = evaluate_warp_point(self.spec, u, 0.0, self.frame_w, self.frame_h);
        let p_bot = evaluate_warp_point(self.spec, u, 1.0, self.frame_w, self.frame_h);
        let p_cur = evaluate_warp_point(self.spec, u, v, self.frame_w, self.frame_h);
        let p_prev = evaluate_warp_point(self.spec, u0, v, self.frame_w, self.frame_h);
        let p_next = evaluate_warp_point(self.spec, u1, v, self.frame_w, self.frame_h);

        let dx = p_next.0 - p_prev.0;
        let dy = p_next.1 - p_prev.1;
        let d_len = dx.hypot(dy).max(1e-9);
        let tx = dx / d_len;
        let ty = dy / d_len;

        let bx = p_bot.0 - p_top.0;
        let by = p_bot.1 - p_top.1;
        let b_len = bx.hypot(by).max(1e-9);

        WarpFrame2D {
            origin_x: p_cur.0,
            origin_y: p_cur.1,
            tangent_x: tx,
            tangent_y: ty,
            normal_x: bx / b_len,
            normal_y: by / b_len,
            band_height: b_len,
        }
    }
}

#[inline]
fn eval_cubic_1d(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    let mt = 1.0 - t;
    mt * mt * mt * p0 + 3.0 * mt * mt * t * p1 + 3.0 * mt * t * t * p2 + t * t * t * p3
}

#[inline]
fn eval_quad_1d(p0: f64, p1: f64, p2: f64, t: f64) -> f64 {
    let mt = 1.0 - t;
    mt * mt * p0 + 2.0 * mt * t * p1 + t * t * p2
}

/// Evaluates normalized `(top_xy, bottom_xy)` dual-envelope points at parameter `u_in`.
pub fn evaluate_dual_envelope(spec: TextWarpSpec, u_in: f64) -> ((f64, f64), (f64, f64)) {
    let u = u_in.clamp(0.0, 1.0);
    let (a1, a2) = spec.resolved_adjustments();

    match spec.preset {
        TextWarpPreset::TextNoShape | TextWarpPreset::TextPlain => ((u, 0.0), (u, 1.0)),
        TextWarpPreset::TextStop => {
            let cut = ((a1 as f64) / 100_000.0).clamp(0.05, 0.50);
            let y_top = if u < 0.25 {
                cut * (1.0 - u / 0.25)
            } else if u > 0.75 {
                cut * ((u - 0.75) / 0.25)
            } else {
                0.0
            };
            let y_bot = 1.0 - y_top;
            ((u, y_top), (u, y_bot))
        }
        TextWarpPreset::TextTriangle => {
            let apex = ((a1 as f64) / 100_000.0).clamp(0.0, 0.90);
            let dist = (2.0 * u - 1.0).abs();
            let y_top = apex * dist;
            ((u, y_top), (u, 1.0))
        }
        TextWarpPreset::TextTriangleInverted => {
            let apex = ((a1 as f64) / 100_000.0).clamp(0.0, 0.90);
            let dist = (2.0 * u - 1.0).abs();
            let y_bot = 1.0 - apex * dist;
            ((u, 0.0), (u, y_bot))
        }
        TextWarpPreset::TextChevron => {
            let h = ((a1 as f64) / 100_000.0).clamp(0.02, 0.75);
            let dist = (2.0 * u - 1.0).abs();
            let y_top = h * dist;
            let y_bot = (1.0 - h) + h * dist;
            ((u, y_top), (u, y_bot))
        }
        TextWarpPreset::TextChevronInverted => {
            let h = ((a1 as f64) / 100_000.0).clamp(0.02, 0.75);
            let tent = 1.0 - (2.0 * u - 1.0).abs();
            let y_top = h * tent;
            let y_bot = (1.0 - h) + h * tent;
            ((u, y_top), (u, y_bot))
        }
        TextWarpPreset::TextWave1 => {
            let amp = ((a1 as f64) / 100_000.0).clamp(0.01, 0.39);
            let shift = ((a2 as f64) / 100_000.0).clamp(-0.39, 0.39);
            let wave = -(u * 2.0 * PI).sin() * amp;
            let x_top = (u + shift * (1.0 - 2.0 * u)).clamp(0.0, 1.0);
            let x_bot = (u - shift * (1.0 - 2.0 * u)).clamp(0.0, 1.0);
            let y_top = (amp + wave).clamp(0.0, 0.90);
            let y_bot = (1.0 - amp + wave).clamp(0.10, 1.0);
            ((x_top, y_top), (x_bot, y_bot))
        }
        TextWarpPreset::TextWave2 => {
            let amp = ((a1 as f64) / 100_000.0).clamp(0.01, 0.39);
            let shift = ((a2 as f64) / 100_000.0).clamp(-0.39, 0.39);
            let wave = (u * 2.0 * PI).sin() * amp;
            let x_top = (u + shift * (1.0 - 2.0 * u)).clamp(0.0, 1.0);
            let x_bot = (u - shift * (1.0 - 2.0 * u)).clamp(0.0, 1.0);
            let y_top = (amp + wave).clamp(0.0, 0.90);
            let y_bot = (1.0 - amp + wave).clamp(0.10, 1.0);
            ((x_top, y_top), (x_bot, y_bot))
        }
        TextWarpPreset::TextDoubleWave1 => {
            let amp = ((a1 as f64) / 100_000.0).clamp(0.01, 0.25);
            let shift = ((a2 as f64) / 100_000.0).clamp(-0.25, 0.25);
            let wave = -(u * 4.0 * PI).sin() * amp;
            let x_top = (u + shift * (1.0 - 2.0 * u)).clamp(0.0, 1.0);
            let x_bot = (u - shift * (1.0 - 2.0 * u)).clamp(0.0, 1.0);
            let y_top = (amp + wave).clamp(0.0, 0.90);
            let y_bot = (1.0 - amp + wave).clamp(0.10, 1.0);
            ((x_top, y_top), (x_bot, y_bot))
        }
        TextWarpPreset::TextWave4 => {
            let amp = ((a1 as f64) / 100_000.0).clamp(0.01, 0.25);
            let shift = ((a2 as f64) / 100_000.0).clamp(-0.25, 0.25);
            let wave = (u * 4.0 * PI).sin() * amp;
            let x_top = (u + shift * (1.0 - 2.0 * u)).clamp(0.0, 1.0);
            let x_bot = (u - shift * (1.0 - 2.0 * u)).clamp(0.0, 1.0);
            let y_top = (amp + wave).clamp(0.0, 0.90);
            let y_bot = (1.0 - amp + wave).clamp(0.10, 1.0);
            ((x_top, y_top), (x_bot, y_bot))
        }
        TextWarpPreset::TextInflate => {
            let pinch = ((a1 as f64) / 100_000.0).clamp(0.0, 0.47);
            let bulge = (u * PI).sin();
            let y_top = pinch * (1.0 - bulge);
            let y_bot = 1.0 - pinch * (1.0 - bulge);
            ((u, y_top), (u, y_bot))
        }
        TextWarpPreset::TextDeflate => {
            let mid_half = ((a1 as f64) / 100_000.0).clamp(0.02, 0.48);
            let pinch_depth = (0.5 - mid_half).max(0.02);
            let bow = (u * PI).sin() * pinch_depth;
            let y_top = bow;
            let y_bot = 1.0 - bow;
            ((u, y_top), (u, y_bot))
        }
        TextWarpPreset::TextInflateBottom => {
            let edge_y = ((a1 as f64) / 100_000.0).clamp(0.10, 0.95);
            let y_bot = edge_y + (1.0 - edge_y) * (u * PI).sin();
            ((u, 0.0), (u, y_bot))
        }
        TextWarpPreset::TextDeflateBottom => {
            let mid_y = ((a1 as f64) / 100_000.0).clamp(0.10, 0.95);
            let y_bot = 1.0 - (1.0 - mid_y) * (u * PI).sin();
            ((u, 0.0), (u, y_bot))
        }
        TextWarpPreset::TextInflateTop => {
            let edge_y = ((a1 as f64) / 100_000.0).clamp(0.05, 0.90);
            let y_top = edge_y * (1.0 - (u * PI).sin());
            ((u, y_top), (u, 1.0))
        }
        TextWarpPreset::TextDeflateTop => {
            let mid_y = ((a1 as f64) / 100_000.0).clamp(0.05, 0.90);
            let y_top = mid_y * (u * PI).sin();
            ((u, y_top), (u, 1.0))
        }
        TextWarpPreset::TextDeflateInflate => {
            let mid_y = ((a1 as f64) / 100_000.0).clamp(0.12, 0.88);
            let arch = (u * PI).sin();
            let y_top = 0.0;
            let y_bot = 1.0 - (1.0 - mid_y) * 0.12 * (1.0 - arch);
            ((u, y_top), (u, y_bot))
        }
        TextWarpPreset::TextDeflateInflateDeflate => {
            let amp = ((a1 as f64) / 100_000.0).clamp(0.04, 0.36);
            let lobe = (u * 3.0 * PI).sin() * amp;
            let yt = (amp * 0.6 + lobe).clamp(0.0, 0.46);
            let yb = (1.0 - amp * 0.6 - lobe).clamp(0.54, 1.0);
            ((u, yt), (u, yb))
        }
        TextWarpPreset::TextCanUp => {
            let depth = ((a1 as f64) / 100_000.0).clamp(0.04, 0.48);
            let arc = (u * PI).sin() * depth;
            let y_top = depth - arc;
            let y_bot = 1.0 - arc;
            ((u, y_top), (u, y_bot))
        }
        TextWarpPreset::TextCanDown => {
            let depth = (1.0 - (a1 as f64) / 100_000.0).clamp(0.04, 0.48);
            let arc = (u * PI).sin() * depth;
            let y_top = arc;
            let y_bot = (1.0 - depth) + arc;
            ((u, y_top), (u, y_bot))
        }
        TextWarpPreset::TextRingInside => {
            // 3D perspective ring inside: upper front arc + recessed back ellipse depth
            let band = ((a1 as f64) / 100_000.0).clamp(0.14, 0.55);
            let theta = PI + u * PI;
            let x_ring = 0.5 + 0.46 * theta.cos();
            let depth = theta.sin().abs();
            let y_top = (0.08 + 0.24 * (1.0 - depth)).clamp(0.02, 0.45);
            let y_bot = (y_top + band * (0.65 + 0.35 * depth)).clamp(y_top + 0.15, 0.96);
            ((x_ring, y_top), (x_ring, y_bot))
        }
        TextWarpPreset::TextRingOutside => {
            let band = ((a1 as f64) / 100_000.0).clamp(0.14, 0.55);
            let theta = PI + u * PI;
            let x_ring = 0.5 + 0.46 * theta.cos();
            let depth = theta.sin().abs();
            let y_bot = (0.92 - 0.24 * (1.0 - depth)).clamp(0.55, 0.98);
            let y_top = (y_bot - band * (0.65 + 0.35 * depth)).clamp(0.04, y_bot - 0.15);
            ((x_ring, y_top), (x_ring, y_bot))
        }
        TextWarpPreset::TextCurveUp => {
            let h0 = ((a1 as f64) / 100_000.0).clamp(0.10, 0.85);
            let y_top = eval_cubic_1d(h0, h0 * 0.92, h0 * 0.35, 0.0, u);
            let y_bot = eval_cubic_1d(1.0, 1.0 - h0 * 0.10, 0.88, 1.0, u);
            ((u, y_top), (u, y_bot))
        }
        TextWarpPreset::TextCurveDown => {
            let h0 = ((a1 as f64) / 100_000.0).clamp(0.10, 0.85);
            let y_top = eval_cubic_1d(0.0, h0 * 0.35, h0 * 0.92, h0, u);
            let y_bot = eval_cubic_1d(1.0, 0.88, 1.0 - h0 * 0.10, 1.0, u);
            ((u, y_top), (u, y_bot))
        }
        TextWarpPreset::TextFadeRight => {
            let taper = ((a1 as f64) / 100_000.0).clamp(0.02, 0.49);
            let y_top = u * taper;
            let y_bot = 1.0 - u * taper;
            ((u, y_top), (u, y_bot))
        }
        TextWarpPreset::TextFadeLeft => {
            let taper = ((a1 as f64) / 100_000.0).clamp(0.02, 0.49);
            let y_top = (1.0 - u) * taper;
            let y_bot = 1.0 - (1.0 - u) * taper;
            ((u, y_top), (u, y_bot))
        }
        TextWarpPreset::TextFadeUp => {
            let taper = ((a1 as f64) / 100_000.0).clamp(0.02, 0.48);
            let x_top = taper + u * (1.0 - 2.0 * taper);
            ((x_top, 0.0), (u, 1.0))
        }
        TextWarpPreset::TextFadeDown => {
            let taper = ((a1 as f64) / 100_000.0).clamp(0.02, 0.48);
            let x_bot = taper + u * (1.0 - 2.0 * taper);
            ((u, 0.0), (x_bot, 1.0))
        }
        TextWarpPreset::TextSlantUp => {
            let h = ((a1 as f64) / 100_000.0).clamp(0.10, 0.90);
            let y_top = (1.0 - u) * (1.0 - h);
            let y_bot = 1.0 - u * (1.0 - h);
            ((u, y_top), (u, y_bot))
        }
        TextWarpPreset::TextSlantDown => {
            let h = ((a1 as f64) / 100_000.0).clamp(0.10, 0.90);
            let y_top = u * h;
            let y_bot = (1.0 - h) + u * h;
            ((u, y_top), (u, y_bot))
        }
        TextWarpPreset::TextCascadeUp => {
            let ratio = ((a1 as f64) / 100_000.0).clamp(0.12, 0.88);
            let y_top = (1.0 - u) * (1.0 - ratio);
            let y_bot = y_top + (1.0 - y_top) * (1.0 - u * (1.0 - ratio) * 0.55);
            ((u, y_top), (u, y_bot.min(1.0)))
        }
        TextWarpPreset::TextCascadeDown => {
            let ratio = ((a1 as f64) / 100_000.0).clamp(0.12, 0.88);
            let y_top = u * (1.0 - ratio);
            let h_band = ratio + (1.0 - ratio) * (1.0 - u * 0.55);
            let y_bot = (y_top + h_band * (1.0 - y_top)).min(1.0);
            ((u, y_top), (u, y_bot))
        }
        _ => ((u, 0.0), (u, 1.0)),
    }
}

/// Evaluates a polar-path warp point `(x, y)` in pixel space for normalized `(u, v)`.
pub(crate) fn evaluate_polar_warp_point(
    spec: TextWarpSpec,
    u_in: f64,
    v_in: f64,
    frame_w: f64,
    frame_h: f64,
) -> (f64, f64) {
    let u = u_in.clamp(0.0, 1.0);
    let v = v_in.clamp(0.0, 1.0);
    let (a1, a2) = spec.resolved_adjustments();
    let cx = frame_w * 0.5;
    let cy = frame_h * 0.5;
    let rx_outer = frame_w * 0.48;
    let ry_outer = frame_h * 0.48;
    let adj_rad = (a1 as f64) * (PI / 10_800_000.0);

    match spec.preset {
        TextWarpPreset::TextArchUp => {
            let span = (2.0 * PI - adj_rad).abs().clamp(PI * 0.35, PI);
            let theta = -PI * 0.5 - span * 0.5 + u * span;
            let band = 0.24;
            let r_fac = 1.0 - v * band;
            (
                cx + rx_outer * r_fac * theta.cos(),
                cy + ry_outer * r_fac * theta.sin(),
            )
        }
        TextWarpPreset::TextArchDown => {
            let span = if a1 == 0 {
                PI
            } else {
                adj_rad.clamp(PI * 0.35, PI)
            };
            let theta = PI * 0.5 + span * 0.5 - u * span;
            let band = 0.24;
            let r_fac = (1.0 - band) + v * band;
            (
                cx + rx_outer * r_fac * theta.cos(),
                cy + ry_outer * r_fac * theta.sin(),
            )
        }
        TextWarpPreset::TextArchUpPour => {
            let inner_ratio = ((a2 as f64) / 100_000.0).clamp(0.18, 0.86);
            let theta = PI + u * PI;
            let r_fac = 1.0 - v * (1.0 - inner_ratio);
            (
                cx + rx_outer * r_fac * theta.cos(),
                cy + ry_outer * r_fac * theta.sin(),
            )
        }
        TextWarpPreset::TextArchDownPour => {
            let inner_ratio = ((a2 as f64) / 100_000.0).clamp(0.18, 0.86);
            let theta = PI - u * PI;
            let r_fac = inner_ratio + v * (1.0 - inner_ratio);
            (
                cx + rx_outer * r_fac * theta.cos(),
                cy + ry_outer * r_fac * theta.sin(),
            )
        }
        TextWarpPreset::TextCircle => {
            let theta = adj_rad - PI * 0.96 + u * (1.92 * PI);
            let r_fac = 1.0 - v * 0.24;
            (
                cx + rx_outer * r_fac * theta.cos(),
                cy + ry_outer * r_fac * theta.sin(),
            )
        }
        TextWarpPreset::TextCirclePour => {
            let inner_ratio = ((a2 as f64) / 100_000.0).clamp(0.20, 0.86);
            let theta = adj_rad - PI * 0.96 + u * (1.92 * PI);
            let r_fac = 1.0 - v * (1.0 - inner_ratio);
            (
                cx + rx_outer * r_fac * theta.cos(),
                cy + ry_outer * r_fac * theta.sin(),
            )
        }
        TextWarpPreset::TextButton | TextWarpPreset::TextButtonPour => {
            let inner_ratio = if spec.preset == TextWarpPreset::TextButtonPour {
                ((a2 as f64) / 100_000.0).clamp(0.22, 0.85)
            } else {
                0.72
            };
            let theta = PI + u * PI;
            let r_fac = 1.0 - v * (1.0 - inner_ratio);
            (
                cx + rx_outer * r_fac * theta.cos(),
                cy + ry_outer * r_fac * theta.sin(),
            )
        }
        _ => (u * frame_w, v * frame_h),
    }
}

/// Evaluates a WordArt warp mapping from normalized `(u, v)` in `0.0..=1.0` into `(frame_w, frame_h)` coordinates.
#[inline]
pub fn evaluate_warp_point(
    spec: TextWarpSpec,
    u: f64,
    v: f64,
    frame_w: f64,
    frame_h: f64,
) -> (f64, f64) {
    if !spec.is_active() {
        return (u * frame_w, v * frame_h);
    }
    if spec.preset.is_polar_path() {
        return evaluate_polar_warp_point(spec, u, v, frame_w, frame_h);
    }
    let ((tx, ty), (bx, by)) = evaluate_dual_envelope(spec, u);
    let vc = v.clamp(-0.15, 1.15);
    let nx = tx + (bx - tx) * vc;
    let ny = ty + (by - ty) * vc;
    (nx * frame_w, ny * frame_h)
}

/// Evaluates a multi-line band warp point for line `line_idx` of `line_count` (handling button-band topology).
pub fn evaluate_multiline_band_point(
    spec: TextWarpSpec,
    line_idx: usize,
    line_count: usize,
    u: f64,
    local_v: f64,
    frame_w: f64,
    frame_h: f64,
) -> (f64, f64) {
    let total_lines = line_count.max(1);
    if spec.preset == TextWarpPreset::TextButton || spec.preset == TextWarpPreset::TextButtonPour {
        let cx = frame_w * 0.5;
        let cy = frame_h * 0.5;
        let rx = frame_w * 0.48;
        let ry = frame_h * 0.48;
        let band_thick = 0.24;
        if total_lines == 1
            || (total_lines == 2 && line_idx == 0)
            || (total_lines >= 3 && line_idx == 0)
        {
            let theta = -PI * 0.85 + u.clamp(0.0, 1.0) * (PI * 0.70);
            let rf = 1.0 - local_v.clamp(0.0, 1.0) * band_thick;
            return (cx + rx * rf * theta.cos(), cy + ry * rf * theta.sin());
        }
        if (total_lines == 2 && line_idx == 1) || (total_lines >= 3 && line_idx + 1 == total_lines)
        {
            let theta = PI * 0.85 - u.clamp(0.0, 1.0) * (PI * 0.70);
            let rf = (1.0 - band_thick) + local_v.clamp(0.0, 1.0) * band_thick;
            return (cx + rx * rf * theta.cos(), cy + ry * rf * theta.sin());
        }
        let mid_y0 = cy - ry * 0.16;
        let mid_h = ry * 0.32;
        return (
            cx - rx * 0.70 + u.clamp(0.0, 1.0) * (rx * 1.40),
            mid_y0 + local_v.clamp(0.0, 1.0) * mid_h,
        );
    }

    let band_v0 = (line_idx as f64) / (total_lines as f64);
    let band_v1 = ((line_idx + 1) as f64) / (total_lines as f64);
    let global_v = band_v0 + (band_v1 - band_v0) * local_v.clamp(0.0, 1.0);
    evaluate_warp_point(spec, u, global_v, frame_w, frame_h)
}

/// Axis-aligned bounding box and midline length summary computed over a warped frame.
#[derive(Debug, Clone, Copy)]
pub struct WarpBoundingSummary {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub midline_arc_length: f64,
}

impl WarpBoundingSummary {
    /// Samples the warp envelope to compute its tight axis-aligned bounding summary.
    pub fn compute(spec: TextWarpSpec, frame_w: f64, frame_h: f64) -> Self {
        let lut = WarpGuideLut::build(spec, frame_w, frame_h);
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;

        for iu in 0..=32 {
            let u = (iu as f64) / 32.0;
            for &v in &[0.0, 0.5, 1.0] {
                let (x, y) = evaluate_warp_point(spec, u, v, frame_w, frame_h);
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
        Self {
            min_x,
            min_y,
            max_x,
            max_y,
            midline_arc_length: lut.total_midline_arc_length(),
        }
    }
}

/// Deforms a glyph or vector path through `TextWarpSpec` and appends the warped commands into `PathArena`.
#[allow(clippy::too_many_arguments)]
pub fn compile_warped_path_into_arena(
    arena: &mut PathArena,
    src_ref: ArenaPathRef,
    src_to_ink_fn: impl Fn(f64, f64) -> (f64, f64),
    ink_min_x: f64,
    ink_min_y: f64,
    ink_span_w: f64,
    ink_span_h: f64,
    spec: TextWarpSpec,
    frame_w: f64,
    frame_h: f64,
) -> ArenaPathRef {
    compile_custom_mapped_path_into_arena(arena, src_ref, src_to_ink_fn, ink_span_w, |ix, iy| {
        let u = (ix - ink_min_x) / ink_span_w.max(1.0);
        let v = (iy - ink_min_y) / ink_span_h.max(1.0);
        evaluate_warp_point(spec, u, v, frame_w, frame_h)
    })
}

/// Deforms a path using a caller-supplied 2D point-mapping closure and appends the result into `PathArena`.
pub fn compile_custom_mapped_path_into_arena(
    arena: &mut PathArena,
    src_ref: ArenaPathRef,
    src_to_ink_fn: impl Fn(f64, f64) -> (f64, f64),
    ink_span_w: f64,
    ink_to_warped_fn: impl Fn(f64, f64) -> (f64, f64),
) -> ArenaPathRef {
    let spans = arena.subpaths_of(src_ref).to_vec();
    type SubpathSnapshot = (SubpathFlags, Vec<(CmdOpcode, [f64; 8])>);
    let mut sub_snapshots: Vec<SubpathSnapshot> = Vec::with_capacity(spans.len());
    for sp in spans {
        let cmds = arena.cmds_of(sp);
        let mut snap = Vec::with_capacity(cmds.len());
        for cmd in cmds {
            let mut arr = [0.0f64; 8];
            let n = match cmd.opcode {
                CmdOpcode::MoveTo | CmdOpcode::LineTo => 2,
                CmdOpcode::QuadTo => 4,
                CmdOpcode::CubicTo => 6,
                CmdOpcode::DmlArcTo => 8,
                CmdOpcode::Close => 0,
            };
            if n > 0 {
                let c = arena.coords_at(cmd.coord_offset, n);
                arr[..n].copy_from_slice(c);
            }
            snap.push((cmd.opcode, arr));
        }
        sub_snapshots.push((sp.flags, snap));
    }

    let sub_start = arena.mark_shape_start();
    let max_step_u = 0.032;
    let inv_w = 1.0 / ink_span_w.max(1.0);

    let map_pt = |px: f64, py: f64| -> (f64, f64) {
        let (ix, iy) = src_to_ink_fn(px, py);
        ink_to_warped_fn(ix, iy)
    };

    for (flags, cmds) in sub_snapshots {
        if cmds.is_empty() {
            continue;
        }
        let mut b = arena.begin_subpath(flags);
        let mut cur_x = 0.0f64;
        let mut cur_y = 0.0f64;
        let mut start_x = 0.0f64;
        let mut start_y = 0.0f64;

        for (op, c) in cmds {
            match op {
                CmdOpcode::MoveTo => {
                    cur_x = c[0];
                    cur_y = c[1];
                    start_x = cur_x;
                    start_y = cur_y;
                    let (wx, wy) = map_pt(cur_x, cur_y);
                    b.move_to(wx, wy);
                }
                CmdOpcode::LineTo => {
                    let (x1, y1) = (c[0], c[1]);
                    let (ix0, _) = src_to_ink_fn(cur_x, cur_y);
                    let (ix1, _) = src_to_ink_fn(x1, y1);
                    let steps =
                        ((((ix1 - ix0) * inv_w).abs() / max_step_u).ceil() as usize).clamp(1, 18);
                    for s in 1..=steps {
                        let t = (s as f64) / (steps as f64);
                        let (wx, wy) = map_pt(cur_x + (x1 - cur_x) * t, cur_y + (y1 - cur_y) * t);
                        b.line_to(wx, wy);
                    }
                    cur_x = x1;
                    cur_y = y1;
                }
                CmdOpcode::QuadTo => {
                    let (cx, cy, x1, y1) = (c[0], c[1], c[2], c[3]);
                    for s in 1..=6 {
                        let t = (s as f64) / 6.0;
                        let qx = eval_quad_1d(cur_x, cx, x1, t);
                        let qy = eval_quad_1d(cur_y, cy, y1, t);
                        let (wx, wy) = map_pt(qx, qy);
                        b.line_to(wx, wy);
                    }
                    cur_x = x1;
                    cur_y = y1;
                }
                CmdOpcode::CubicTo => {
                    let (c1x, c1y, c2x, c2y, x1, y1) = (c[0], c[1], c[2], c[3], c[4], c[5]);
                    for s in 1..=8 {
                        let t = (s as f64) / 8.0;
                        let qx = eval_cubic_1d(cur_x, c1x, c2x, x1, t);
                        let qy = eval_cubic_1d(cur_y, c1y, c2y, y1, t);
                        let (wx, wy) = map_pt(qx, qy);
                        b.line_to(wx, wy);
                    }
                    cur_x = x1;
                    cur_y = y1;
                }
                CmdOpcode::DmlArcTo => {
                    let (rx, ry, st_deg, sw_deg, cx, cy, nx, ny) =
                        (c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]);
                    let steps = ((sw_deg.abs() / 15.0).ceil() as usize).clamp(2, 24);
                    for s in 1..=steps {
                        let ang = (st_deg + sw_deg * ((s as f64) / (steps as f64))) * (PI / 180.0);
                        let (wx, wy) = map_pt(cx + rx * ang.cos(), cy + ry * ang.sin());
                        b.line_to(wx, wy);
                    }
                    cur_x = nx;
                    cur_y = ny;
                }
                CmdOpcode::Close => {
                    if (cur_x - start_x).hypot(cur_y - start_y) > 1e-6 {
                        let (ix0, _) = src_to_ink_fn(cur_x, cur_y);
                        let (ix1, _) = src_to_ink_fn(start_x, start_y);
                        let steps = ((((ix1 - ix0) * inv_w).abs() / max_step_u).ceil() as usize)
                            .clamp(1, 18);
                        for s in 1..=steps {
                            let t = (s as f64) / (steps as f64);
                            let (wx, wy) = map_pt(
                                cur_x + (start_x - cur_x) * t,
                                cur_y + (start_y - cur_y) * t,
                            );
                            b.line_to(wx, wy);
                        }
                    }
                    b.close();
                    cur_x = start_x;
                    cur_y = start_y;
                }
            }
        }
        b.finish();
    }

    arena.finish_shape(sub_start)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_41_text_warp_presets_roundtrip_xml_and_produce_finite_envelopes() {
        assert_eq!(ALL_41_TEXT_WARP_PRESETS.len(), 41);
        for &preset in &ALL_41_TEXT_WARP_PRESETS {
            let xml = preset.xml_name();
            assert_eq!(TextWarpPreset::from_xml(xml), preset);
            let spec = TextWarpSpec::from_preset(preset);
            for iu in 0..=10 {
                for iv in 0..=4 {
                    let u = (iu as f64) / 10.0;
                    let v = (iv as f64) / 4.0;
                    let (wx, wy) = evaluate_warp_point(spec, u, v, 2_000_000.0, 1_000_000.0);
                    assert!(
                        wx.is_finite() && wy.is_finite(),
                        "non-finite warp on {}",
                        xml
                    );
                }
            }
            let summary = WarpBoundingSummary::compute(spec, 2_400_000.0, 1_200_000.0);
            assert!(summary.max_x >= summary.min_x);
            assert!(summary.max_y >= summary.min_y);
            assert!(summary.midline_arc_length > 0.0);
        }
    }

    #[test]
    fn guide_constraints_clamp_and_serialize_ooxml_fragments() {
        let parsed = TextWarpSpec::parse_guides(
            "textWave1",
            &[("adj1", "val 90000"), ("adj2", "val -15000")],
        );
        assert_eq!(parsed.preset, TextWarpPreset::TextWave1);
        let (a1, a2) = parsed.resolved_adjustments();
        assert_eq!(a1, 38_793);
        assert_eq!(a2, -15_000);
        let frag = parsed.to_ooxml_fragment();
        assert!(frag.contains("prst=\"textWave1\""));
        assert!(frag.contains("name=\"adj1\" fmla=\"val 38793\""));
        assert!(frag.contains("name=\"adj2\" fmla=\"val -15000\""));
    }

    #[test]
    fn arclength_lut_is_monotonic_and_button_multiline_separates_arcs() {
        let spec = TextWarpSpec::from_preset(TextWarpPreset::TextCanUp);
        let lut = WarpGuideLut::build(spec, 3_000_000.0, 1_200_000.0);
        let mut prev_u = 0.0;
        for step in 0..=10 {
            let u = lut.parameter_u_for_arc_fraction((step as f64) / 10.0);
            assert!(u + 1e-9 >= prev_u);
            prev_u = u;
        }
        let btn = TextWarpSpec::from_preset(TextWarpPreset::TextButton);
        let top_pt = evaluate_multiline_band_point(btn, 0, 3, 0.5, 0.5, 2_000_000.0, 2_000_000.0);
        let mid_pt = evaluate_multiline_band_point(btn, 1, 3, 0.5, 0.5, 2_000_000.0, 2_000_000.0);
        let bot_pt = evaluate_multiline_band_point(btn, 2, 3, 0.5, 0.5, 2_000_000.0, 2_000_000.0);
        assert!(top_pt.1 < mid_pt.1 && mid_pt.1 < bot_pt.1);
    }
}
