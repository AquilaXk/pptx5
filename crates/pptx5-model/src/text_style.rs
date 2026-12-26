//! Phase 3 Bit-Packed 9-Level Rich Text Style Cascade, Bullets & Auto-Numbering,
//! Paragraph Spacing/Indents, Wingdings/Symbol PUA Mapping, and Body Autofit Properties.

use crate::{
    parse_fill_from_container, parse_stroke_element, resolve_color_container, Angle60k, Emu,
    FillStyle, RgbColor, StrokeStyle, ThemePalette,
};
use pptx5_geom::{TextWarpPreset, TextWarpSpec};
use pptx5_xml::XmlElement;
use std::collections::BTreeMap;

/// Bitmask tracking explicitly specified run-level text properties (`a:rPr`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct RunPropMask(pub u16);

impl RunPropMask {
    /// Font size (`sz`) bit.
    pub const FONT_SIZE: u16 = 1 << 0;
    /// Bold weight (`b`) bit.
    pub const BOLD: u16 = 1 << 1;
    /// Italic slant (`i`) bit.
    pub const ITALIC: u16 = 1 << 2;
    /// Underline style (`u`) bit.
    pub const UNDERLINE: u16 = 1 << 3;
    /// Strikethrough (`strike`) bit.
    pub const STRIKE: u16 = 1 << 4;
    /// Capitalization (`cap`) bit.
    pub const CAPS: u16 = 1 << 5;
    /// Solid foreground text color bit.
    pub const COLOR: u16 = 1 << 6;
    /// Text highlight background (`a:highlight`) bit.
    pub const HIGHLIGHT: u16 = 1 << 7;
    /// Latin typeface (`a:latin`) bit.
    pub const LATIN_FONT: u16 = 1 << 8;
    /// East Asian typeface (`a:ea`) bit.
    pub const EA_FONT: u16 = 1 << 9;
    /// Symbol typeface (`a:sym`) bit.
    pub const SYM_FONT: u16 = 1 << 10;
    /// Character spacing (`spc`) bit.
    pub const CHAR_SPACING: u16 = 1 << 11;
    /// Baseline shift (`baseline`, superscript/subscript) bit.
    pub const BASELINE: u16 = 1 << 12;
    /// Rich text fill (solid, gradient, pattern, picture) bit.
    pub const TEXT_FILL: u16 = 1 << 13;
    /// Text outline stroke (`a:ln`) bit.
    pub const TEXT_STROKE: u16 = 1 << 14;
    /// Mask of all 15 run property bits.
    pub const ALL: u16 = 0x7FFF;

    /// Returns `true` if run property `bit` is set.
    #[inline(always)]
    pub const fn has(self, bit: u16) -> bool {
        (self.0 & bit) != 0
    }

    /// Marks run property `bit` as explicitly set.
    #[inline(always)]
    pub fn set(&mut self, bit: u16) {
        self.0 |= bit;
    }

    /// Returns `true` if all 15 run property bits are resolved.
    #[inline(always)]
    pub const fn is_complete(self) -> bool {
        (Self::ALL & !self.0) == 0
    }
}

/// Bitmask tracking explicitly specified paragraph-level properties (`a:pPr`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct ParaPropMask(pub u16);

impl ParaPropMask {
    /// Horizontal alignment (`algn`) bit.
    pub const ALIGN: u16 = 1 << 0;
    /// Left margin (`marL`) bit.
    pub const MAR_L: u16 = 1 << 1;
    /// Right margin (`marR`) bit.
    pub const MAR_R: u16 = 1 << 2;
    /// First-line hanging indent (`indent`) bit.
    pub const INDENT: u16 = 1 << 3;
    /// Line spacing (`a:lnSpc`) bit.
    pub const LN_SPC: u16 = 1 << 4;
    /// Space before paragraph (`a:spcBef`) bit.
    pub const SPC_BEF: u16 = 1 << 5;
    /// Space after paragraph (`a:spcAft`) bit.
    pub const SPC_AFT: u16 = 1 << 6;
    /// Bullet mode (none, char, auto-num, picture) bit.
    pub const BULLET_MODE: u16 = 1 << 7;
    /// Explicit bullet color (`a:buClr`) bit.
    pub const BULLET_COLOR: u16 = 1 << 8;
    /// Explicit bullet size (`a:buSzPct` / `a:buSzPts`) bit.
    pub const BULLET_SIZE: u16 = 1 << 9;
    /// Explicit bullet typeface (`a:buFont`) bit.
    pub const BULLET_FONT: u16 = 1 << 10;
    /// Default tab size (`defTabSz`) bit.
    pub const DEF_TAB_SZ: u16 = 1 << 11;
    /// Right-to-left paragraph direction (`rtl`) bit.
    pub const RTL: u16 = 1 << 12;
    /// Mask of all 13 paragraph property bits.
    pub const ALL: u16 = 0x1FFF;

    /// Returns `true` if paragraph property `bit` is set.
    #[inline(always)]
    pub const fn has(self, bit: u16) -> bool {
        (self.0 & bit) != 0
    }

    /// Marks paragraph property `bit` as explicitly set.
    #[inline(always)]
    pub fn set(&mut self, bit: u16) {
        self.0 |= bit;
    }
}

/// Horizontal paragraph alignment (`a:pPr/@algn`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
    Justify,
    Distributed,
}

impl TextAlign {
    /// Parses an OOXML `algn` attribute into [`TextAlign`].
    pub fn from_xml(s: &str) -> Self {
        match s {
            "ctr" => Self::Center,
            "r" => Self::Right,
            "just" | "justLow" => Self::Justify,
            "dist" | "thaiDist" => Self::Distributed,
            _ => Self::Left,
        }
    }
}

/// Text underline decoration style (`a:rPr/@u`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UnderlineKind {
    #[default]
    None,
    Single,
    Double,
    Heavy,
    Dotted,
    Dash,
    Wavy,
}

impl UnderlineKind {
    /// Parses an OOXML `algn` attribute into [`TextAlign`].
    pub fn from_xml(s: &str) -> Self {
        match s {
            "none" => Self::None,
            "dbl" => Self::Double,
            "heavy" => Self::Heavy,
            "dotted" | "dottedHeavy" => Self::Dotted,
            "dash" | "dashHeavy" | "dashLong" => Self::Dash,
            "wavy" | "wavyHeavy" | "wavyDbl" => Self::Wavy,
            _ => Self::Single,
        }
    }
}

/// Text strikethrough style (`a:rPr/@strike`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StrikeKind {
    #[default]
    None,
    Single,
    Double,
}

impl StrikeKind {
    /// Parses an OOXML `algn` attribute into [`TextAlign`].
    pub fn from_xml(s: &str) -> Self {
        match s {
            "sngStrike" => Self::Single,
            "dblStrike" => Self::Double,
            _ => Self::None,
        }
    }
}

/// Text capitalization transform (`a:rPr/@cap`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CapsKind {
    #[default]
    None,
    All,
    Small,
}

/// Line or paragraph spacing expressed as percentage (100,000ths) or hundredths of a point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextSpacing {
    Percent100k(i32),
    PointsHundredths(i32),
}

/// Paragraph bullet specification (none, character, auto-numbering, or picture blip).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BulletMode {
    None,
    Picture { rel_id: String },
    Char(char),
    AutoNum { scheme: String, start_at: u32 },
}

/// Paragraph bullet glyph size specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BulletSizeSpec {
    Percent100k(i32),
    PointsHundredths(u32),
}

/// Vertical anchor alignment inside a shape text box (`a:bodyPr/@anchor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAnchor {
    #[default]
    Top,
    Middle,
    Bottom,
}

/// Vertical text flow orientation (`a:bodyPr/@vert`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextVerticalMode {
    #[default]
    Horz,
    Vert90,
    Vert270,
    EaVert,
    WordArtVert,
}

/// Text box autofit mode (`a:noAutofit`, `a:spAutoFit`, or `a:normAutofit`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AutofitMode {
    #[default]
    NoAutofit,
    ShapeAutofit,
    Normal {
        font_scale_100k: i32,
        ln_spc_reduction_100k: i32,
    },
}

/// Coarse WordArt warp family derived from `a:prstTxWarp/@prst`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextWarpKind {
    #[default]
    None,
    Plain,
    ArchUp,
    ArchDown,
    Circle,
    Wave,
    Inflate,
    Deflate,
    SlantUp,
    SlantDown,
    Triangle,
    Chevron,
    FadeRight,
    FadeLeft,
    CascadeUp,
    CascadeDown,
}

impl TextWarpKind {
    pub fn from_xml(prst: &str) -> Self {
        match prst {
            "" | "textNoShape" => Self::None,
            "textPlain" => Self::Plain,
            "textArchUp" | "textArchUpPour" | "textButton" | "textButtonPour" | "textCurveUp"
            | "textCanUp" => Self::ArchUp,
            "textArchDown" | "textArchDownPour" | "textCurveDown" | "textCanDown" => Self::ArchDown,
            "textCircle" | "textCirclePour" | "textRingInside" | "textRingOutside" => Self::Circle,
            "textWave1" | "textWave2" | "textWave4" | "textDoubleWave1" => Self::Wave,
            "textInflate" | "textInflateBottom" | "textInflateTop" | "textStop" => Self::Inflate,
            "textDeflate" | "textDeflateBottom" | "textDeflateTop" | "textDeflateInflate" => {
                Self::Deflate
            }
            "textSlantUp" => Self::SlantUp,
            "textSlantDown" => Self::SlantDown,
            "textTriangle" | "textTriangleInverted" => Self::Triangle,
            "textChevron" | "textChevronInverted" => Self::Chevron,
            "textFadeRight" | "textFadeUp" => Self::FadeRight,
            "textFadeLeft" | "textFadeDown" => Self::FadeLeft,
            "textCascadeUp" => Self::CascadeUp,
            "textCascadeDown" => Self::CascadeDown,
            _ => Self::Plain,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextBodyProps {
    pub l_ins: Emu,
    pub t_ins: Emu,
    pub r_ins: Emu,
    pub b_ins: Emu,
    pub anchor: TextAnchor,
    pub anchor_ctr: bool,
    pub wrap: bool,
    pub vert: TextVerticalMode,
    pub rot: Angle60k,
    pub num_col: u8,
    pub rtl_col: bool,
    pub spc_col: Emu,
    pub autofit: AutofitMode,
    pub warp: TextWarpKind,
    pub warp_spec: TextWarpSpec,
}

impl Default for TextBodyProps {
    fn default() -> Self {
        Self {
            l_ins: Emu(91_440),
            t_ins: Emu(45_720),
            r_ins: Emu(91_440),
            b_ins: Emu(45_720),
            anchor: TextAnchor::Top,
            anchor_ctr: false,
            wrap: true,
            vert: TextVerticalMode::Horz,
            rot: Angle60k(0),
            num_col: 1,
            rtl_col: false,
            spc_col: Emu(0),
            autofit: AutofitMode::NoAutofit,
            warp: TextWarpKind::None,
            warp_spec: TextWarpSpec::NONE,
        }
    }
}

impl TextBodyProps {
    pub fn from_xml(body_pr: Option<&XmlElement>) -> Self {
        let mut out = Self::default();
        let bp = match body_pr {
            Some(b) => b,
            None => return out,
        };
        if let Some(v) = bp.attr_i64("lIns") {
            out.l_ins = Emu(v.max(0));
        }
        if let Some(v) = bp.attr_i64("tIns") {
            out.t_ins = Emu(v.max(0));
        }
        if let Some(v) = bp.attr_i64("rIns") {
            out.r_ins = Emu(v.max(0));
        }
        if let Some(v) = bp.attr_i64("bIns") {
            out.b_ins = Emu(v.max(0));
        }
        if let Some(anc) = bp.attr("anchor") {
            out.anchor = match anc {
                "ctr" => TextAnchor::Middle,
                "b" => TextAnchor::Bottom,
                _ => TextAnchor::Top,
            };
        }
        out.anchor_ctr = bp.attr_bool("anchorCtr").unwrap_or(false);
        if let Some(w) = bp.attr("wrap") {
            out.wrap = w != "none";
        }
        if let Some(vert) = bp.attr("vert") {
            out.vert = match vert {
                "vert" => TextVerticalMode::Vert90,
                "vert270" => TextVerticalMode::Vert270,
                "eaVert" => TextVerticalMode::EaVert,
                "wordArtVert" | "wordArtVertRtl" => TextVerticalMode::WordArtVert,
                _ => TextVerticalMode::Horz,
            };
        }
        if let Some(r) = bp.attr_i32("rot") {
            out.rot = Angle60k(r);
        }
        if let Some(nc) = bp.attr_u32("numCol") {
            out.num_col = (nc.clamp(1, 16)) as u8;
        }
        out.rtl_col = bp.attr_bool("rtlCol").unwrap_or(false);
        if let Some(sc) = bp.attr_i64("spcCol") {
            out.spc_col = Emu(sc.max(0));
        }
        if let Some(naf) = bp.find_child("normAutofit") {
            out.autofit = AutofitMode::Normal {
                font_scale_100k: naf
                    .attr_i32("fontScale")
                    .unwrap_or(100_000)
                    .clamp(10_000, 100_000),
                ln_spc_reduction_100k: naf.attr_i32("lnSpcReduction").unwrap_or(0).clamp(0, 90_000),
            };
        } else if bp.find_child("spAutoFit").is_some() {
            out.autofit = AutofitMode::ShapeAutofit;
        } else if bp.find_child("noAutofit").is_some() {
            out.autofit = AutofitMode::NoAutofit;
        }
        if let Some(tw_el) = bp.find_child("prstTxWarp") {
            if let Some(tw) = tw_el.attr("prst") {
                out.warp = TextWarpKind::from_xml(tw);
                let preset = TextWarpPreset::from_xml(tw);
                let mut adj1 = None;
                let mut adj2 = None;
                if let Some(av) = tw_el.find_child("avLst") {
                    for gd in av.child_elements() {
                        if gd.local_name() == "gd" {
                            let val = gd
                                .attr("fmla")
                                .and_then(|f| f.strip_prefix("val "))
                                .and_then(|s| s.trim().parse::<i32>().ok());
                            match gd.attr("name") {
                                Some("adj") | Some("adj1") => adj1 = val,
                                Some("adj2") => adj2 = val,
                                _ => {}
                            }
                        }
                    }
                }
                out.warp_spec = TextWarpSpec { preset, adj1, adj2 };
            }
        }
        out
    }
}

#[derive(Debug, Clone, Default)]
pub struct RunStylePatch {
    pub mask: RunPropMask,
    pub font_size_hundredths_pt: u32,
    pub bold: bool,
    pub italic: bool,
    pub underline: UnderlineKind,
    pub strike: StrikeKind,
    pub caps: CapsKind,
    pub color: Option<RgbColor>,
    pub text_fill: Option<FillStyle>,
    pub text_stroke: Option<StrokeStyle>,
    pub highlight: Option<RgbColor>,
    pub latin_font: Option<String>,
    pub ea_font: Option<String>,
    pub sym_font: Option<String>,
    pub char_spacing_hundredths_pt: i32,
    pub baseline_100k: i32,
    pub hyperlink_rel_id: Option<String>,
    pub hyperlink_action: Option<String>,
}

impl RunStylePatch {
    pub fn from_rpr_xml(
        r_pr: &XmlElement,
        theme: &ThemePalette,
        color_map: &BTreeMap<String, String>,
    ) -> Self {
        let mut p = Self::default();
        if let Some(sz) = r_pr.attr_u32("sz") {
            p.font_size_hundredths_pt = sz.clamp(100, 400_000);
            p.mask.set(RunPropMask::FONT_SIZE);
        }
        if let Some(b) = r_pr.attr_bool("b") {
            p.bold = b;
            p.mask.set(RunPropMask::BOLD);
        }
        if let Some(i) = r_pr.attr_bool("i") {
            p.italic = i;
            p.mask.set(RunPropMask::ITALIC);
        }
        if let Some(u) = r_pr.attr("u") {
            p.underline = UnderlineKind::from_xml(u);
            p.mask.set(RunPropMask::UNDERLINE);
        }
        if let Some(st) = r_pr.attr("strike") {
            p.strike = StrikeKind::from_xml(st);
            p.mask.set(RunPropMask::STRIKE);
        }
        if let Some(cap) = r_pr.attr("cap") {
            p.caps = match cap {
                "all" => CapsKind::All,
                "small" => CapsKind::Small,
                _ => CapsKind::None,
            };
            p.mask.set(RunPropMask::CAPS);
        }
        if let Some(spc) = r_pr.attr_i32("spc") {
            p.char_spacing_hundredths_pt = spc;
            p.mask.set(RunPropMask::CHAR_SPACING);
        }
        if let Some(bl) = r_pr.attr_i32("baseline") {
            p.baseline_100k = bl;
            p.mask.set(RunPropMask::BASELINE);
        }
        if let Some(parsed_fill) = parse_fill_from_container(r_pr, theme, color_map) {
            match &parsed_fill {
                FillStyle::Solid { color, .. } => {
                    p.color = Some(*color);
                    p.mask.set(RunPropMask::COLOR);
                }
                FillStyle::Gradient { stops, .. } => {
                    if let Some(s0) = stops.first() {
                        p.color = Some(s0.color);
                        p.mask.set(RunPropMask::COLOR);
                    }
                }
                FillStyle::Pattern { fg, .. } => {
                    p.color = Some(*fg);
                    p.mask.set(RunPropMask::COLOR);
                }
                FillStyle::None | FillStyle::GroupInherited | FillStyle::Blip(_) => {}
            }
            p.text_fill = Some(parsed_fill);
            p.mask.set(RunPropMask::TEXT_FILL);
        }
        if let Some(ln) = r_pr.find_child("ln") {
            if let Some(st) = parse_stroke_element(ln, theme, color_map) {
                p.text_stroke = Some(st);
                p.mask.set(RunPropMask::TEXT_STROKE);
            }
        }
        if let Some(hl) = r_pr.find_child("highlight") {
            if let Some(c) = resolve_color_container(hl, theme, color_map) {
                p.highlight = Some(c);
                p.mask.set(RunPropMask::HIGHLIGHT);
            }
        }
        if let Some(lat) = r_pr.find_child("latin").and_then(|l| l.attr("typeface")) {
            p.latin_font = Some(resolve_theme_font_alias(lat, theme));
            p.mask.set(RunPropMask::LATIN_FONT);
        }
        if let Some(ea) = r_pr.find_child("ea").and_then(|l| l.attr("typeface")) {
            p.ea_font = Some(resolve_theme_font_alias(ea, theme));
            p.mask.set(RunPropMask::EA_FONT);
        }
        if let Some(sym) = r_pr.find_child("sym").and_then(|l| l.attr("typeface")) {
            p.sym_font = Some(sym.to_string());
            p.mask.set(RunPropMask::SYM_FONT);
        }
        if let Some(hc) = r_pr.find_child("hlinkClick") {
            p.hyperlink_rel_id = hc
                .attr("r:id")
                .or_else(|| hc.attr("id"))
                .map(|s| s.to_string());
            p.hyperlink_action = hc.attr("action").map(|s| s.to_string());
            if !p.mask.has(RunPropMask::UNDERLINE) {
                p.underline = UnderlineKind::Single;
                p.mask.set(RunPropMask::UNDERLINE);
            }
            if !p.mask.has(RunPropMask::COLOR) {
                if let Some(hc_clr) = theme.resolve_slot("hlink", color_map) {
                    p.color = Some(hc_clr);
                    p.mask.set(RunPropMask::COLOR);
                    if !p.mask.has(RunPropMask::TEXT_FILL) {
                        p.text_fill = Some(FillStyle::solid_opaque(hc_clr));
                        p.mask.set(RunPropMask::TEXT_FILL);
                    }
                }
            }
        }
        p
    }

    #[inline]
    pub fn coalesce_from(&mut self, parent: &Self) {
        let missing = parent.mask.0 & !self.mask.0;
        if missing == 0 {
            return;
        }
        if (missing & RunPropMask::FONT_SIZE) != 0 {
            self.font_size_hundredths_pt = parent.font_size_hundredths_pt;
        }
        if (missing & RunPropMask::BOLD) != 0 {
            self.bold = parent.bold;
        }
        if (missing & RunPropMask::ITALIC) != 0 {
            self.italic = parent.italic;
        }
        if (missing & RunPropMask::UNDERLINE) != 0 {
            self.underline = parent.underline;
        }
        if (missing & RunPropMask::STRIKE) != 0 {
            self.strike = parent.strike;
        }
        if (missing & RunPropMask::CAPS) != 0 {
            self.caps = parent.caps;
        }
        if (missing & RunPropMask::COLOR) != 0 {
            self.color = parent.color;
        }
        if (missing & RunPropMask::HIGHLIGHT) != 0 {
            self.highlight = parent.highlight;
        }
        if (missing & RunPropMask::LATIN_FONT) != 0 {
            self.latin_font = parent.latin_font.clone();
        }
        if (missing & RunPropMask::EA_FONT) != 0 {
            self.ea_font = parent.ea_font.clone();
        }
        if (missing & RunPropMask::SYM_FONT) != 0 {
            self.sym_font = parent.sym_font.clone();
        }
        if (missing & RunPropMask::CHAR_SPACING) != 0 {
            self.char_spacing_hundredths_pt = parent.char_spacing_hundredths_pt;
        }
        if (missing & RunPropMask::BASELINE) != 0 {
            self.baseline_100k = parent.baseline_100k;
        }
        if (missing & RunPropMask::TEXT_FILL) != 0 {
            self.text_fill = parent.text_fill.clone();
        }
        if (missing & RunPropMask::TEXT_STROKE) != 0 {
            self.text_stroke = parent.text_stroke;
        }
        self.mask.0 |= missing;
    }
}

pub fn resolve_theme_font_alias(typeface: &str, theme: &ThemePalette) -> String {
    if typeface.starts_with("+mj-") {
        theme.major_font.clone()
    } else if typeface.starts_with("+mn-") {
        theme.minor_font.clone()
    } else {
        typeface.to_string()
    }
}

fn parse_text_spacing(container: &XmlElement) -> Option<TextSpacing> {
    if let Some(pct) = container
        .find_child("spcPct")
        .and_then(|e| e.attr_i32("val"))
    {
        Some(TextSpacing::Percent100k(pct))
    } else {
        container
            .find_child("spcPts")
            .and_then(|e| e.attr_i32("val"))
            .map(TextSpacing::PointsHundredths)
    }
}

#[derive(Debug, Clone, Default)]
pub struct TextLevelStyle {
    pub p_mask: ParaPropMask,
    pub align: TextAlign,
    pub mar_l: Emu,
    pub mar_r: Emu,
    pub indent: Emu,
    pub line_spacing: Option<TextSpacing>,
    pub space_before: Option<TextSpacing>,
    pub space_after: Option<TextSpacing>,
    pub bullet_mode: Option<BulletMode>,
    pub bullet_color: Option<RgbColor>,
    pub bullet_size: Option<BulletSizeSpec>,
    pub bullet_font: Option<String>,
    pub def_tab_sz: Emu,
    pub rtl: bool,
    pub tab_stops: Vec<(Emu, TextAlign)>,
    pub def_rpr: RunStylePatch,
}

impl TextLevelStyle {
    pub fn from_ppr_xml(
        p_pr: &XmlElement,
        theme: &ThemePalette,
        color_map: &BTreeMap<String, String>,
    ) -> Self {
        let mut s = Self::default();
        if let Some(algn) = p_pr.attr("algn") {
            s.align = TextAlign::from_xml(algn);
            s.p_mask.set(ParaPropMask::ALIGN);
        }
        if let Some(ml) = p_pr.attr_i64("marL") {
            s.mar_l = Emu(ml.max(0));
            s.p_mask.set(ParaPropMask::MAR_L);
        }
        if let Some(mr) = p_pr.attr_i64("marR") {
            s.mar_r = Emu(mr.max(0));
            s.p_mask.set(ParaPropMask::MAR_R);
        }
        if let Some(ind) = p_pr.attr_i64("indent") {
            s.indent = Emu(ind);
            s.p_mask.set(ParaPropMask::INDENT);
        }
        if let Some(dt) = p_pr.attr_i64("defTabSz") {
            s.def_tab_sz = Emu(dt.max(91_440));
            s.p_mask.set(ParaPropMask::DEF_TAB_SZ);
        }
        if let Some(rtl) = p_pr.attr_bool("rtl") {
            s.rtl = rtl;
            s.p_mask.set(ParaPropMask::RTL);
        }
        if let Some(ls) = p_pr.find_child("lnSpc").and_then(parse_text_spacing) {
            s.line_spacing = Some(ls);
            s.p_mask.set(ParaPropMask::LN_SPC);
        }
        if let Some(sb) = p_pr.find_child("spcBef").and_then(parse_text_spacing) {
            s.space_before = Some(sb);
            s.p_mask.set(ParaPropMask::SPC_BEF);
        }
        if let Some(sa) = p_pr.find_child("spcAft").and_then(parse_text_spacing) {
            s.space_after = Some(sa);
            s.p_mask.set(ParaPropMask::SPC_AFT);
        }
        if let Some(bf) = p_pr.find_child("buFont").and_then(|e| e.attr("typeface")) {
            s.bullet_font = Some(resolve_theme_font_alias(bf, theme));
            s.p_mask.set(ParaPropMask::BULLET_FONT);
        }
        if let Some(bb) = p_pr.find_child("buBlip") {
            if let Some(blip) = bb.find_child("blip") {
                if let Some(rid) = blip.attr("r:embed").or_else(|| blip.attr("embed")) {
                    s.bullet_mode = Some(BulletMode::Picture {
                        rel_id: rid.to_string(),
                    });
                    s.p_mask.set(ParaPropMask::BULLET_MODE);
                }
            }
        }
        if p_pr.find_child("buNone").is_some() {
            s.bullet_mode = Some(BulletMode::None);
            s.p_mask.set(ParaPropMask::BULLET_MODE);
        } else if let Some(bc) = p_pr.find_child("buChar").and_then(|e| e.attr("char")) {
            if let Some(raw_ch) = bc.chars().next() {
                let mapped = map_symbol_pua_bullet(raw_ch, s.bullet_font.as_deref());
                s.bullet_mode = Some(BulletMode::Char(mapped));
                s.p_mask.set(ParaPropMask::BULLET_MODE);
            }
        } else if let Some(ban) = p_pr.find_child("buAutoNum") {
            let scheme = ban.attr("type").unwrap_or("arabicPeriod").to_string();
            let start_at = ban.attr_u32("startAt").unwrap_or(1).max(1);
            s.bullet_mode = Some(BulletMode::AutoNum { scheme, start_at });
            s.p_mask.set(ParaPropMask::BULLET_MODE);
        }
        if let Some(bclr) = p_pr
            .find_child("buClr")
            .and_then(|e| resolve_color_container(e, theme, color_map))
        {
            s.bullet_color = Some(bclr);
            s.p_mask.set(ParaPropMask::BULLET_COLOR);
        }
        if let Some(bpct) = p_pr.find_child("buSzPct").and_then(|e| e.attr_i32("val")) {
            s.bullet_size = Some(BulletSizeSpec::Percent100k(bpct.clamp(25_000, 400_000)));
            s.p_mask.set(ParaPropMask::BULLET_SIZE);
        } else if let Some(bpts) = p_pr.find_child("buSzPts").and_then(|e| e.attr_u32("val")) {
            s.bullet_size = Some(BulletSizeSpec::PointsHundredths(bpts));
            s.p_mask.set(ParaPropMask::BULLET_SIZE);
        }
        if let Some(tl) = p_pr.find_child("tabLst") {
            for tab in tl.child_elements() {
                if tab.local_name() == "tab" {
                    if let Some(pos) = tab.attr_i64("pos") {
                        let algn = tab
                            .attr("algn")
                            .map(TextAlign::from_xml)
                            .unwrap_or(TextAlign::Left);
                        s.tab_stops.push((Emu(pos), algn));
                    }
                }
            }
        }
        if let Some(dr) = p_pr.find_child("defRPr") {
            s.def_rpr = RunStylePatch::from_rpr_xml(dr, theme, color_map);
        }
        s
    }

    pub fn coalesce_from(&mut self, parent: &Self) {
        let missing = parent.p_mask.0 & !self.p_mask.0;
        if missing != 0 {
            if (missing & ParaPropMask::ALIGN) != 0 {
                self.align = parent.align;
            }
            if (missing & ParaPropMask::MAR_L) != 0 {
                self.mar_l = parent.mar_l;
            }
            if (missing & ParaPropMask::MAR_R) != 0 {
                self.mar_r = parent.mar_r;
            }
            if (missing & ParaPropMask::INDENT) != 0 {
                self.indent = parent.indent;
            }
            if (missing & ParaPropMask::LN_SPC) != 0 {
                self.line_spacing = parent.line_spacing;
            }
            if (missing & ParaPropMask::SPC_BEF) != 0 {
                self.space_before = parent.space_before;
            }
            if (missing & ParaPropMask::SPC_AFT) != 0 {
                self.space_after = parent.space_after;
            }
            if (missing & ParaPropMask::BULLET_MODE) != 0 {
                self.bullet_mode = parent.bullet_mode.clone();
            }
            if (missing & ParaPropMask::BULLET_COLOR) != 0 {
                self.bullet_color = parent.bullet_color;
            }
            if (missing & ParaPropMask::BULLET_SIZE) != 0 {
                self.bullet_size = parent.bullet_size;
            }
            if (missing & ParaPropMask::BULLET_FONT) != 0 {
                self.bullet_font = parent.bullet_font.clone();
            }
            if (missing & ParaPropMask::DEF_TAB_SZ) != 0 {
                self.def_tab_sz = parent.def_tab_sz;
            }
            if (missing & ParaPropMask::RTL) != 0 {
                self.rtl = parent.rtl;
            }
            self.p_mask.0 |= missing;
        }
        if self.tab_stops.is_empty() && !parent.tab_stops.is_empty() {
            self.tab_stops = parent.tab_stops.clone();
        }
        self.def_rpr.coalesce_from(&parent.def_rpr);
    }
}

#[derive(Debug, Clone, Default)]
pub struct NineLevelStyleSheet {
    pub levels: [TextLevelStyle; 9],
}

impl NineLevelStyleSheet {
    pub fn from_style_container(
        container: Option<&XmlElement>,
        theme: &ThemePalette,
        color_map: &BTreeMap<String, String>,
    ) -> Self {
        let mut sheet = Self::default();
        let el = match container {
            Some(c) => c,
            None => return sheet,
        };
        if let Some(def_p) = el.find_child("defPPr") {
            let base = TextLevelStyle::from_ppr_xml(def_p, theme, color_map);
            for lvl in &mut sheet.levels {
                lvl.coalesce_from(&base);
            }
        }
        const TAGS: [&str; 9] = [
            "lvl1pPr", "lvl2pPr", "lvl3pPr", "lvl4pPr", "lvl5pPr", "lvl6pPr", "lvl7pPr", "lvl8pPr",
            "lvl9pPr",
        ];
        for (idx, tag) in TAGS.iter().enumerate() {
            if let Some(lp) = el.find_child(tag) {
                let parsed = TextLevelStyle::from_ppr_xml(lp, theme, color_map);
                let mut merged = parsed;
                merged.coalesce_from(&sheet.levels[idx]);
                sheet.levels[idx] = merged;
            }
        }
        sheet
    }

    #[inline]
    pub fn level(&self, lvl: u8) -> &TextLevelStyle {
        &self.levels[(lvl.min(8)) as usize]
    }
}

#[derive(Debug, Clone, Default)]
pub struct MasterTextStyles {
    pub title_style: NineLevelStyleSheet,
    pub body_style: NineLevelStyleSheet,
    pub other_style: NineLevelStyleSheet,
}

impl MasterTextStyles {
    pub fn from_master_xml(
        master_root: &XmlElement,
        theme: &ThemePalette,
        color_map: &BTreeMap<String, String>,
    ) -> Self {
        let tx = master_root.find_child("txStyles");
        Self {
            title_style: NineLevelStyleSheet::from_style_container(
                tx.and_then(|t| t.find_child("titleStyle")),
                theme,
                color_map,
            ),
            body_style: NineLevelStyleSheet::from_style_container(
                tx.and_then(|t| t.find_child("bodyStyle")),
                theme,
                color_map,
            ),
            other_style: NineLevelStyleSheet::from_style_container(
                tx.and_then(|t| t.find_child("otherStyle")),
                theme,
                color_map,
            ),
        }
    }

    pub fn select_for_placeholder(
        &self,
        ph_type: Option<&str>,
        is_placeholder: bool,
    ) -> &NineLevelStyleSheet {
        if !is_placeholder {
            return &self.other_style;
        }
        match ph_type {
            Some("title") | Some("ctrTitle") => &self.title_style,
            Some("dt") | Some("ftr") | Some("sldNum") => &self.other_style,
            _ => &self.body_style,
        }
    }
}

/// Maps Wingdings / Symbol Private-Use Area (`U+F020..U+F0FF`) and legacy single-byte
/// symbol bullet characters to standard Unicode glyphs.
pub fn map_symbol_pua_bullet(ch: char, bullet_font: Option<&str>) -> char {
    let code = ch as u32;
    let is_sym_font = bullet_font.is_some_and(|f| {
        let fl = f.to_ascii_lowercase();
        fl.contains("wingding") || fl.contains("symbol") || fl.contains("webding")
    });
    let low = if (0xF020..=0xF0FF).contains(&code) {
        Some((code & 0xFF) as u8)
    } else if is_sym_font && (0x20..=0xFF).contains(&code) {
        Some(code as u8)
    } else {
        None
    };

    match low {
        Some(0x6C) | Some(0xB7) | Some(0x9F) => '\u{2022}',
        Some(0x6E) | Some(0xA7) | Some(0xA8) => '\u{25AA}',
        Some(0x6F) | Some(0x70) | Some(0x71) => '\u{25AB}',
        Some(0x75) | Some(0x76) | Some(0x77) => '\u{25C6}',
        Some(0xD8) | Some(0xE0) | Some(0xE8) => '\u{27A2}',
        Some(0xFC) => '\u{2714}',
        Some(0xFB) => '\u{2718}',
        Some(0xAB) | Some(0xAC) => '\u{2605}',
        Some(_) => '\u{2022}',
        None => ch,
    }
}

pub fn format_auto_number(scheme: &str, seq: u32) -> String {
    let n = seq.max(1);
    match scheme {
        "arabicParenR" => format!("{})", n),
        "arabicParenBoth" => format!("({})", n),
        "arabicPlain" => format!("{}", n),
        "alphaLcPeriod" => format!("{}.", to_alpha(n, false)),
        "alphaUcPeriod" => format!("{}.", to_alpha(n, true)),
        "alphaLcParenR" => format!("{})", to_alpha(n, false)),
        "alphaUcParenR" => format!("{})", to_alpha(n, true)),
        "alphaLcParenBoth" => format!("({})", to_alpha(n, false)),
        "romanLcPeriod" => format!("{}.", to_roman(n, false)),
        "romanUcPeriod" => format!("{}.", to_roman(n, true)),
        "romanLcParenR" => format!("{})", to_roman(n, false)),
        "romanUcParenR" => format!("{})", to_roman(n, true)),
        "circleNumDbPlain" | "circleNumWdBlackPlain" | "circleNumWdWhitePlain" => {
            if (1..=20).contains(&n) {
                char::from_u32(0x2460 + (n - 1)).unwrap_or('1').to_string()
            } else {
                format!("({})", n)
            }
        }
        _ => format!("{}.", n),
    }
}

fn to_alpha(mut n: u32, upper: bool) -> String {
    let base = if upper { b'A' } else { b'a' };
    let mut chars = Vec::new();
    while n > 0 {
        let rem = ((n - 1) % 26) as u8;
        chars.push((base + rem) as char);
        n = (n - 1) / 26;
    }
    chars.iter().rev().collect()
}

fn to_roman(mut n: u32, upper: bool) -> String {
    let table = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    n = n.min(3999);
    for &(val, sym) in &table {
        while n >= val {
            out.push_str(sym);
            n -= val;
        }
    }
    if upper {
        out
    } else {
        out.to_ascii_lowercase()
    }
}
