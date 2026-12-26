#![forbid(unsafe_code)]
//! Fail-Closed OASIS OpenDocument Presentation 1.2 (`.odp`) importer (`pptx5-engine`).
//!
//! Lowers `.odp` archives into a live [`PresentationSession`] with full support for:
//! - Page layouts & master pages (`styles.xml`: dimensions, master backgrounds, style inheritance)
//! - Drawing page styles (solid & gradient backgrounds, hidden flag, SMIL transitions)
//! - Shapes (`draw:frame`, `draw:rect`, `draw:ellipse`, `draw:circle`, `draw:line`,
//!   `draw:polygon`, `draw:polyline`, `draw:path`, `draw:custom-shape` + `draw:enhanced-geometry`
//!   with `draw:modifiers` / `draw:equation` evaluation, and nested `draw:g` groups with transforms)
//! - Rich text (`text:p`, `text:h`, `text:list`, `text:span`, `text:a`, `text:line-break`,
//!   `text:tab`, `text:s` with paragraph alignment, bullets, font family/size/weight/style/color)
//! - Embedded images (`Pictures/*` PNG/JPEG/GIF/BMP/SVG with Fail-Closed path/external checks)
//! - Tables (`table:table` with column widths, row heights, col/row spans, cell fills & text)
//! - Speaker notes (`presentation:notes`), animations (`anim:par`/`anim:seq` -> `<p:timing>`),
//!   named slide shows/sections (`presentation:show` -> `p14:sectionLst`), and `meta.xml` properties.

use crate::{
    CoreProperties, Emu, EngineError, OpenOptions, PartTransaction, PresentationSession, PresetId,
    RgbColor, SlideTransition52Spec, TableBuilder, TransitionDir, TransitionPreset52,
};
use pptx5_opc::{
    classify_external_target, validate_opc_entry_path, ArchiveLimits, OpcError, OpcPackage,
};
use pptx5_xml::{canonicalize_ooxml_element, parse_xml, serialize_xml, XmlElement, XmlNode};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// Maximum slide count accepted from an `.odp` archive.
pub const MAX_ODP_SLIDES: usize = 2_048;
/// Maximum shapes parsed on a single `.odp` slide.
pub const MAX_ODP_SHAPES_PER_SLIDE: usize = 4_096;
/// Maximum `draw:g` group nesting depth.
pub const MAX_ODP_GROUP_DEPTH: usize = 32;
/// Maximum table rows / columns / cells accepted from an `.odp` table.
pub const MAX_ODP_TABLE_ROWS: usize = 512;
pub const MAX_ODP_TABLE_COLS: usize = 128;
pub const MAX_ODP_TABLE_CELLS: usize = 16_384;
/// Maximum vector path commands accepted in a single SVG / enhanced path.
pub const MAX_ODP_PATH_COMMANDS: usize = 16_384;
/// Maximum cumulative decoded text bytes across an `.odp` presentation (32 MiB).
pub const MAX_ODP_TEXT_BYTES: usize = 32 * 1024 * 1024;

const EMU_PER_CM: f64 = 360_000.0;
const EMU_PER_IN: f64 = 914_400.0;
const EMU_PER_PT: f64 = 12_700.0;
const EMU_PER_PX: f64 = 9_525.0;

/// Returns `true` when `bytes` is a ZIP archive whose `mimetype` part declares an ODF
/// presentation (`application/vnd.oasis.opendocument.presentation*`).
#[must_use]
pub fn is_odp_bytes(bytes: &[u8]) -> bool {
    if bytes.len() < 30 || &bytes[0..4] != b"PK\x03\x04" {
        return false;
    }
    let window = &bytes[..bytes.len().min(256)];
    window
        .windows(b"opendocument.presentation".len())
        .any(|w| w == b"opendocument.presentation")
}

fn parse_length_emu(raw: &str) -> Option<i64> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let (num_str, factor) = if let Some(v) = s.strip_suffix("cm") {
        (v, EMU_PER_CM)
    } else if let Some(v) = s.strip_suffix("mm") {
        (v, EMU_PER_CM / 10.0)
    } else if let Some(v) = s.strip_suffix("in") {
        (v, EMU_PER_IN)
    } else if let Some(v) = s.strip_suffix("pt") {
        (v, EMU_PER_PT)
    } else if let Some(v) = s.strip_suffix("pc") {
        (v, EMU_PER_PT * 12.0)
    } else if let Some(v) = s.strip_suffix("px") {
        (v, EMU_PER_PX)
    } else {
        (s, EMU_PER_CM)
    };
    let val: f64 = num_str.trim().parse().ok()?;
    if !val.is_finite() {
        return None;
    }
    Some((val * factor).round().clamp(-100_000_000.0, 100_000_000.0) as i64)
}

fn parse_font_size_hundredths_pt(raw: &str) -> Option<u32> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let pts = if let Some(v) = s.strip_suffix("pt") {
        v.trim().parse::<f64>().ok()?
    } else if let Some(v) = s.strip_suffix("cm") {
        v.trim().parse::<f64>().ok()? * 72.0 / 2.54
    } else if let Some(v) = s.strip_suffix("mm") {
        v.trim().parse::<f64>().ok()? * 72.0 / 25.4
    } else if let Some(v) = s.strip_suffix("in") {
        v.trim().parse::<f64>().ok()? * 72.0
    } else if let Some(v) = s.strip_suffix("px") {
        v.trim().parse::<f64>().ok()? * 0.75
    } else {
        return None;
    };
    if !pts.is_finite() || pts <= 0.0 {
        return None;
    }
    Some((pts * 100.0).round().clamp(100.0, 144_000.0) as u32)
}

fn parse_hex_color(raw: &str) -> Option<RgbColor> {
    let s = raw.trim().trim_start_matches('#');
    if s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit()) {
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        return Some(RgbColor { r, g, b });
    }
    if s.len() == 3 && s.bytes().all(|b| b.is_ascii_hexdigit()) {
        let r = u8::from_str_radix(&s[0..1], 16).ok()? * 17;
        let g = u8::from_str_radix(&s[1..2], 16).ok()? * 17;
        let b = u8::from_str_radix(&s[2..3], 16).ok()? * 17;
        return Some(RgbColor { r, g, b });
    }
    None
}

fn parse_percent_u8(raw: &str) -> Option<u8> {
    let s = raw.trim().trim_end_matches('%');
    let v: f64 = s.trim().parse().ok()?;
    if !v.is_finite() {
        return None;
    }
    Some((v.clamp(0.0, 100.0) * 2.55).round() as u8)
}

#[derive(Debug, Clone)]
struct OdpGradient {
    start_color: RgbColor,
    end_color: RgbColor,
    angle_deg: f64,
}

#[derive(Debug, Clone, Default)]
struct OdpGraphicProps {
    fill_kind: Option<String>,
    fill_color: Option<RgbColor>,
    fill_gradient: Option<String>,
    opacity_u8: Option<u8>,
    stroke_kind: Option<String>,
    stroke_color: Option<RgbColor>,
    stroke_width_emu: Option<i64>,
    stroke_dash: Option<String>,
    vert_align: Option<String>,
}

#[derive(Debug, Clone, Default)]
struct OdpParaProps {
    align: Option<String>,
    margin_left_emu: Option<i64>,
    indent_emu: Option<i64>,
    space_before_emu: Option<i64>,
    space_after_emu: Option<i64>,
    rtl: Option<bool>,
}

#[derive(Debug, Clone, Default)]
struct OdpTextProps {
    font_family: Option<String>,
    font_size_100: Option<u32>,
    bold: Option<bool>,
    italic: Option<bool>,
    underline: Option<bool>,
    strike: Option<bool>,
    color: Option<RgbColor>,
    highlight: Option<RgbColor>,
}

#[derive(Debug, Clone, Default)]
struct OdpDrawingPageProps {
    fill_kind: Option<String>,
    fill_color: Option<RgbColor>,
    fill_gradient: Option<String>,
    hidden: bool,
    smil_type: Option<String>,
    smil_subtype: Option<String>,
    smil_direction: Option<String>,
    transition_speed: Option<String>,
    transition_dur_ms: Option<u32>,
    advance_after_ms: Option<u32>,
}

#[derive(Debug, Clone, Default)]
struct OdpStyleEntry {
    parent: Option<String>,
    graphic: OdpGraphicProps,
    para: OdpParaProps,
    text: OdpTextProps,
    page: OdpDrawingPageProps,
    col_width_emu: Option<i64>,
    row_height_emu: Option<i64>,
    cell_bg: Option<RgbColor>,
}

#[derive(Debug, Clone, Default)]
struct OdpMasterPage {
    page_layout_name: Option<String>,
    drawing_page_style: Option<String>,
}

#[derive(Debug, Default)]
struct OdpStyles {
    page_layouts: HashMap<String, (i64, i64)>,
    masters: HashMap<String, OdpMasterPage>,
    gradients: HashMap<String, OdpGradient>,
    styles: HashMap<String, OdpStyleEntry>,
}

impl OdpStyles {
    fn ingest_document(&mut self, root: &XmlElement) {
        for section_name in ["styles", "automatic-styles", "master-styles"] {
            if let Some(sec) = root.find_child(section_name) {
                self.ingest_container(sec);
            }
        }
    }

    fn ingest_container(&mut self, el: &XmlElement) {
        for child in el.child_elements() {
            match child.local_name() {
                "page-layout" => {
                    if let Some(name) = child.attr("name") {
                        if let Some(props) = child.find_child("page-layout-properties") {
                            let w = props
                                .attr("page-width")
                                .and_then(parse_length_emu)
                                .unwrap_or(10_058_400);
                            let h = props
                                .attr("page-height")
                                .and_then(parse_length_emu)
                                .unwrap_or(5_657_850);
                            self.page_layouts.insert(name.to_string(), (w, h));
                        }
                    }
                }
                "master-page" => {
                    if let Some(name) = child.attr("name") {
                        self.masters.insert(
                            name.to_string(),
                            OdpMasterPage {
                                page_layout_name: child.attr("page-layout-name").map(String::from),
                                drawing_page_style: child.attr("style-name").map(String::from),
                            },
                        );
                    }
                }
                "gradient" => {
                    if let Some(name) = child.attr("name") {
                        let start = child
                            .attr("start-color")
                            .and_then(parse_hex_color)
                            .unwrap_or(RgbColor::WHITE);
                        let end = child
                            .attr("end-color")
                            .and_then(parse_hex_color)
                            .unwrap_or(RgbColor::BLACK);
                        let angle_raw = child
                            .attr("angle")
                            .and_then(|a| a.trim().trim_end_matches("deg").parse::<f64>().ok())
                            .unwrap_or(0.0);
                        // ODF 1.2 draw:angle is in tenths of a degree (0..3600) unless "deg" suffix.
                        let odf_deg = if child.attr("angle").is_some_and(|a| a.ends_with("deg")) {
                            angle_raw
                        } else {
                            angle_raw / 10.0
                        };
                        let ooxml_deg = (90.0 - odf_deg).rem_euclid(360.0);
                        self.gradients.insert(
                            name.to_string(),
                            OdpGradient {
                                start_color: start,
                                end_color: end,
                                angle_deg: ooxml_deg,
                            },
                        );
                    }
                }
                "style" => {
                    if let Some(name) = child.attr("name") {
                        let entry = parse_style_entry(child);
                        self.styles.insert(name.to_string(), entry);
                    }
                }
                _ => {}
            }
        }
    }

    fn resolve_graphic(&self, name: Option<&str>) -> OdpGraphicProps {
        let mut out = OdpGraphicProps::default();
        let chain = self.parent_chain(name);
        for st in chain.into_iter().rev() {
            let g = &st.graphic;
            if g.fill_kind.is_some() {
                out.fill_kind = g.fill_kind.clone();
            }
            if g.fill_color.is_some() {
                out.fill_color = g.fill_color;
            }
            if g.fill_gradient.is_some() {
                out.fill_gradient = g.fill_gradient.clone();
            }
            if g.opacity_u8.is_some() {
                out.opacity_u8 = g.opacity_u8;
            }
            if g.stroke_kind.is_some() {
                out.stroke_kind = g.stroke_kind.clone();
            }
            if g.stroke_color.is_some() {
                out.stroke_color = g.stroke_color;
            }
            if g.stroke_width_emu.is_some() {
                out.stroke_width_emu = g.stroke_width_emu;
            }
            if g.stroke_dash.is_some() {
                out.stroke_dash = g.stroke_dash.clone();
            }
            if g.vert_align.is_some() {
                out.vert_align = g.vert_align.clone();
            }
        }
        out
    }

    fn resolve_para(&self, name: Option<&str>) -> OdpParaProps {
        let mut out = OdpParaProps::default();
        for st in self.parent_chain(name).into_iter().rev() {
            let p = &st.para;
            if p.align.is_some() {
                out.align = p.align.clone();
            }
            if p.margin_left_emu.is_some() {
                out.margin_left_emu = p.margin_left_emu;
            }
            if p.indent_emu.is_some() {
                out.indent_emu = p.indent_emu;
            }
            if p.space_before_emu.is_some() {
                out.space_before_emu = p.space_before_emu;
            }
            if p.space_after_emu.is_some() {
                out.space_after_emu = p.space_after_emu;
            }
            if p.rtl.is_some() {
                out.rtl = p.rtl;
            }
        }
        out
    }

    fn resolve_text(&self, name: Option<&str>) -> OdpTextProps {
        let mut out = OdpTextProps::default();
        for st in self.parent_chain(name).into_iter().rev() {
            let t = &st.text;
            if t.font_family.is_some() {
                out.font_family = t.font_family.clone();
            }
            if t.font_size_100.is_some() {
                out.font_size_100 = t.font_size_100;
            }
            if t.bold.is_some() {
                out.bold = t.bold;
            }
            if t.italic.is_some() {
                out.italic = t.italic;
            }
            if t.underline.is_some() {
                out.underline = t.underline;
            }
            if t.strike.is_some() {
                out.strike = t.strike;
            }
            if t.color.is_some() {
                out.color = t.color;
            }
            if t.highlight.is_some() {
                out.highlight = t.highlight;
            }
        }
        out
    }

    fn resolve_page(&self, name: Option<&str>) -> OdpDrawingPageProps {
        let mut out = OdpDrawingPageProps::default();
        for st in self.parent_chain(name).into_iter().rev() {
            let dp = &st.page;
            if dp.fill_kind.is_some() {
                out.fill_kind = dp.fill_kind.clone();
            }
            if dp.fill_color.is_some() {
                out.fill_color = dp.fill_color;
            }
            if dp.fill_gradient.is_some() {
                out.fill_gradient = dp.fill_gradient.clone();
            }
            if dp.hidden {
                out.hidden = true;
            }
            if dp.smil_type.is_some() {
                out.smil_type = dp.smil_type.clone();
            }
            if dp.smil_subtype.is_some() {
                out.smil_subtype = dp.smil_subtype.clone();
            }
            if dp.smil_direction.is_some() {
                out.smil_direction = dp.smil_direction.clone();
            }
            if dp.transition_speed.is_some() {
                out.transition_speed = dp.transition_speed.clone();
            }
            if dp.transition_dur_ms.is_some() {
                out.transition_dur_ms = dp.transition_dur_ms;
            }
            if dp.advance_after_ms.is_some() {
                out.advance_after_ms = dp.advance_after_ms;
            }
        }
        out
    }

    fn parent_chain(&self, start: Option<&str>) -> Vec<&OdpStyleEntry> {
        let mut chain = Vec::new();
        let mut cur = start;
        for _ in 0..16 {
            let Some(name) = cur else {
                break;
            };
            let Some(st) = self.styles.get(name) else {
                break;
            };
            chain.push(st);
            cur = st.parent.as_deref();
        }
        chain
    }
}

fn parse_iso_duration_ms(raw: &str) -> Option<u32> {
    let s = raw.trim();
    if let Some(secs) = s.strip_suffix("ms") {
        let v: f64 = secs.trim().parse().ok()?;
        return Some(v.clamp(0.0, 600_000.0) as u32);
    }
    if let Some(secs) = s.strip_suffix('s') {
        let stripped = secs.trim_start_matches("PT").trim_start_matches("pt");
        let v: f64 = stripped.trim().parse().ok()?;
        return Some((v * 1000.0).clamp(0.0, 600_000.0) as u32);
    }
    if let Some(rest) = s.strip_prefix("PT").or_else(|| s.strip_prefix("pt")) {
        if let Some(secs) = rest.strip_suffix('S').or_else(|| rest.strip_suffix('s')) {
            let v: f64 = secs.trim().parse().ok()?;
            return Some((v * 1000.0).clamp(0.0, 600_000.0) as u32);
        }
    }
    None
}

fn parse_style_entry(el: &XmlElement) -> OdpStyleEntry {
    let mut entry = OdpStyleEntry {
        parent: el.attr("parent-style-name").map(String::from),
        ..OdpStyleEntry::default()
    };
    for child in el.child_elements() {
        match child.local_name() {
            "graphic-properties" => {
                entry.graphic.fill_kind = child.attr("fill").map(String::from);
                entry.graphic.fill_color = child.attr("fill-color").and_then(parse_hex_color);
                entry.graphic.fill_gradient = child.attr("fill-gradient-name").map(String::from);
                entry.graphic.opacity_u8 = child.attr("opacity").and_then(parse_percent_u8);
                entry.graphic.stroke_kind = child.attr("stroke").map(String::from);
                entry.graphic.stroke_color = child.attr("stroke-color").and_then(parse_hex_color);
                entry.graphic.stroke_width_emu =
                    child.attr("stroke-width").and_then(parse_length_emu);
                entry.graphic.stroke_dash = child.attr("stroke-dash").map(String::from);
                entry.graphic.vert_align = child.attr("textarea-vertical-align").map(String::from);
            }
            "paragraph-properties" => {
                entry.para.align = child.attr("text-align").map(String::from);
                entry.para.margin_left_emu = child.attr("margin-left").and_then(parse_length_emu);
                entry.para.indent_emu = child.attr("text-indent").and_then(parse_length_emu);
                entry.para.space_before_emu = child.attr("margin-top").and_then(parse_length_emu);
                entry.para.space_after_emu = child.attr("margin-bottom").and_then(parse_length_emu);
                if let Some(wm) = child.attr("writing-mode") {
                    entry.para.rtl = Some(wm.starts_with("rl"));
                }
            }
            "text-properties" => {
                entry.text.font_family = child
                    .attr("font-name")
                    .or_else(|| child.attr("font-family"))
                    .map(|s| s.trim_matches('\'').to_string());
                entry.text.font_size_100 = child
                    .attr("font-size")
                    .and_then(parse_font_size_hundredths_pt);
                if let Some(w) = child.attr("font-weight") {
                    entry.text.bold = Some(w == "bold" || w.parse::<u32>().unwrap_or(400) >= 600);
                }
                if let Some(st) = child.attr("font-style") {
                    entry.text.italic = Some(st == "italic" || st == "oblique");
                }
                if let Some(ul) = child.attr("text-underline-style") {
                    entry.text.underline = Some(ul != "none");
                }
                if let Some(sk) = child.attr("text-line-through-style") {
                    entry.text.strike = Some(sk != "none");
                }
                entry.text.color = child.attr("color").and_then(parse_hex_color);
                entry.text.highlight = child.attr("background-color").and_then(parse_hex_color);
            }
            "drawing-page-properties" => {
                entry.page.fill_kind = child.attr("fill").map(String::from);
                entry.page.fill_color = child.attr("fill-color").and_then(parse_hex_color);
                entry.page.fill_gradient = child.attr("fill-gradient-name").map(String::from);
                if child.attr("visibility") == Some("hidden") {
                    entry.page.hidden = true;
                }
                entry.page.smil_type = child
                    .attr("type")
                    .or_else(|| child.attr("transition-type"))
                    .map(String::from);
                entry.page.smil_subtype = child.attr("subtype").map(String::from);
                entry.page.smil_direction = child.attr("direction").map(String::from);
                entry.page.transition_speed = child.attr("transition-speed").map(String::from);
                entry.page.transition_dur_ms = child.attr("dur").and_then(parse_iso_duration_ms);
                entry.page.advance_after_ms =
                    child.attr("duration").and_then(parse_iso_duration_ms);
            }
            "table-column-properties" => {
                entry.col_width_emu = child.attr("column-width").and_then(parse_length_emu);
            }
            "table-row-properties" => {
                entry.row_height_emu = child
                    .attr("row-height")
                    .or_else(|| child.attr("min-row-height"))
                    .and_then(parse_length_emu);
            }
            "table-cell-properties" => {
                entry.cell_bg = child.attr("background-color").and_then(parse_hex_color);
            }
            _ => {}
        }
    }
    entry
}

fn odf_transition_to_52(dp: &OdpDrawingPageProps) -> Option<SlideTransition52Spec> {
    let sm_type = dp.smil_type.as_deref()?;
    let sub = dp.smil_subtype.as_deref().unwrap_or("");
    let preset = match sm_type {
        "none" => return None,
        "fade" if sub == "fadeOverColor" => TransitionPreset52::FadeThroughBlack,
        "fade" => TransitionPreset52::Fade,
        "pushWipe" => TransitionPreset52::Push,
        "barWipe" => TransitionPreset52::Wipe,
        "barnDoorWipe" => TransitionPreset52::Split,
        "irisWipe" if sub == "diamond" => TransitionPreset52::ShapeDiamond,
        "irisWipe" => TransitionPreset52::ShapeCircle,
        "pinWheelWipe" | "fanWipe" => TransitionPreset52::Wheel,
        "checkerBoardWipe" => TransitionPreset52::Checker,
        "dissolve" => TransitionPreset52::Dissolve,
        "blindsWipe" => TransitionPreset52::Blinds,
        "slideWipe" => TransitionPreset52::Cover,
        "diagonalWipe" => TransitionPreset52::Strips,
        "boxWipe" => TransitionPreset52::Zoom,
        "fourBoxWipe" => TransitionPreset52::ShapePlus,
        _ => TransitionPreset52::Fade,
    };
    let direction = match sub {
        "fromRight" | "rightToLeft" => TransitionDir::Right,
        "fromTop" | "topToBottom" => TransitionDir::Down,
        "fromBottom" | "bottomToTop" => TransitionDir::Up,
        _ => TransitionDir::Left,
    };
    let duration_ms = dp
        .transition_dur_ms
        .unwrap_or(match dp.transition_speed.as_deref() {
            Some("slow") => 1000,
            Some("fast") => 400,
            _ => 700,
        });
    Some(SlideTransition52Spec {
        preset,
        direction,
        spokes: 4,
        duration_ms,
        advance_on_click: dp.advance_after_ms.is_none(),
        advance_after_ms: dp.advance_after_ms,
        sound: None,
    })
}

fn map_odf_custom_shape_type(raw: &str) -> Option<&'static str> {
    let stripped = raw.strip_prefix("ooxml-").unwrap_or(raw);
    if let Some(pid) = PresetId::from_name(stripped) {
        return Some(pid.as_str());
    }
    let mapped = match stripped {
        "rectangle" | "non-primitive" => "rect",
        "round-rectangle" => "roundRect",
        "ellipse" | "circle" => "ellipse",
        "diamond" => "diamond",
        "isosceles-triangle" => "triangle",
        "right-triangle" => "rtTriangle",
        "parallelogram" => "parallelogram",
        "trapezoid" => "trapezoid",
        "hexagon" => "hexagon",
        "octagon" => "octagon",
        "pentagon" => "pentagon",
        "cross" => "plus",
        "can" => "can",
        "cube" => "cube",
        "left-arrow" => "leftArrow",
        "right-arrow" => "rightArrow",
        "up-arrow" => "upArrow",
        "down-arrow" => "downArrow",
        "left-right-arrow" => "leftRightArrow",
        "up-down-arrow" => "upDownArrow",
        "quad-arrow" => "quadArrow",
        "star4" => "star4",
        "star5" => "star5",
        "star6" => "star6",
        "star8" => "star8",
        "heart" => "heart",
        "lightning" => "lightningBolt",
        "cloud" => "cloud",
        "sun" => "sun",
        "moon" => "moon",
        "smiley" => "smileyFace",
        "ring" | "donut" => "donut",
        "frame" => "frame",
        "chevron" => "chevron",
        "paper" | "folded-corner" => "foldedCorner",
        "rectangular-callout" => "wedgeRectCallout",
        "round-rectangular-callout" => "wedgeRoundRectCallout",
        "oval-callout" | "round-callout" => "wedgeEllipseCallout",
        "cloud-callout" => "cloudCallout",
        "flowchart-process" => "flowChartProcess",
        "flowchart-decision" => "flowChartDecision",
        "flowchart-terminator" => "flowChartTerminator",
        "flowchart-data" => "flowChartInputOutput",
        _ => return None,
    };
    Some(mapped)
}

#[derive(Debug, Clone, Copy, Default)]
struct Transform2dSimple {
    tx_emu: i64,
    ty_emu: i64,
    rot_deg: f64,
}

fn parse_draw_transform(raw: Option<&str>) -> Transform2dSimple {
    let Some(s) = raw else {
        return Transform2dSimple::default();
    };
    let mut out = Transform2dSimple::default();
    let mut rest = s.trim();
    while let Some(open) = rest.find('(') {
        let name = rest[..open].trim();
        let after = &rest[open + 1..];
        let Some(close) = after.find(')') else {
            break;
        };
        let args = &after[..close];
        let parts: Vec<&str> = args
            .split(|c: char| c == ',' || c.is_ascii_whitespace())
            .filter(|p| !p.is_empty())
            .collect();
        match name {
            "translate" => {
                if let Some(dx) = parts.first().and_then(|v| parse_length_emu(v)) {
                    out.tx_emu = out.tx_emu.saturating_add(dx);
                }
                if let Some(dy) = parts.get(1).and_then(|v| parse_length_emu(v)) {
                    out.ty_emu = out.ty_emu.saturating_add(dy);
                }
            }
            "rotate" => {
                if let Some(rad) = parts.first().and_then(|v| v.parse::<f64>().ok()) {
                    if rad.is_finite() {
                        // ODF rotate() is in radians counter-clockwise; OOXML rot is clockwise.
                        out.rot_deg -= rad.to_degrees();
                    }
                }
            }
            _ => {}
        }
        rest = after[close + 1..].trim();
    }
    out
}

/// Evaluates simple ODF `draw:equation` arithmetic (`+`, `-`, `*`, `/`, `abs`, `min`, `max`,
/// `if`, `$N` modifiers, `?fN` formulas, `left`/`top`/`right`/`bottom`/`width`/`height`).
fn eval_odf_formula(
    expr: &str,
    modifiers: &[f64],
    formulas: &HashMap<String, f64>,
    vb: (f64, f64, f64, f64),
) -> f64 {
    let tokens = tokenize_formula(expr);
    let mut idx = 0usize;
    let val = parse_formula_add(&tokens, &mut idx, modifiers, formulas, vb, 0);
    if val.is_finite() {
        val
    } else {
        0.0
    }
}

fn tokenize_formula(expr: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = expr.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if matches!(b, b'+' | b'-' | b'*' | b'/' | b'(' | b')' | b',') {
            out.push((b as char).to_string());
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && !matches!(bytes[i], b'+' | b'-' | b'*' | b'/' | b'(' | b')' | b',')
        {
            i += 1;
        }
        out.push(expr[start..i].to_string());
    }
    out
}

fn parse_formula_add(
    toks: &[String],
    idx: &mut usize,
    mods: &[f64],
    forms: &HashMap<String, f64>,
    vb: (f64, f64, f64, f64),
    depth: usize,
) -> f64 {
    if depth > 16 {
        return 0.0;
    }
    let mut acc = parse_formula_mul(toks, idx, mods, forms, vb, depth + 1);
    while let Some(op) = toks.get(*idx).map(String::as_str) {
        if op == "+" || op == "-" {
            *idx += 1;
            let rhs = parse_formula_mul(toks, idx, mods, forms, vb, depth + 1);
            acc = if op == "+" { acc + rhs } else { acc - rhs };
        } else {
            break;
        }
    }
    acc
}

fn parse_formula_mul(
    toks: &[String],
    idx: &mut usize,
    mods: &[f64],
    forms: &HashMap<String, f64>,
    vb: (f64, f64, f64, f64),
    depth: usize,
) -> f64 {
    if depth > 16 {
        return 0.0;
    }
    let mut acc = parse_formula_atom(toks, idx, mods, forms, vb, depth + 1);
    while let Some(op) = toks.get(*idx).map(String::as_str) {
        if op == "*" || op == "/" {
            *idx += 1;
            let rhs = parse_formula_atom(toks, idx, mods, forms, vb, depth + 1);
            acc = if op == "*" {
                acc * rhs
            } else if rhs.abs() > 1e-9 {
                acc / rhs
            } else {
                0.0
            };
        } else {
            break;
        }
    }
    acc
}

fn parse_formula_atom(
    toks: &[String],
    idx: &mut usize,
    mods: &[f64],
    forms: &HashMap<String, f64>,
    vb: (f64, f64, f64, f64),
    depth: usize,
) -> f64 {
    if depth > 16 {
        return 0.0;
    }
    let Some(tok) = toks.get(*idx).map(String::as_str) else {
        return 0.0;
    };
    *idx += 1;
    match tok {
        "-" => -parse_formula_atom(toks, idx, mods, forms, vb, depth + 1),
        "+" => parse_formula_atom(toks, idx, mods, forms, vb, depth + 1),
        "(" => {
            let v = parse_formula_add(toks, idx, mods, forms, vb, depth + 1);
            if toks.get(*idx).map(String::as_str) == Some(")") {
                *idx += 1;
            }
            v
        }
        "left" => vb.0,
        "top" => vb.1,
        "right" => vb.0 + vb.2,
        "bottom" => vb.1 + vb.3,
        "width" | "logwidth" | "xstretch" => vb.2,
        "height" | "logheight" | "ystretch" => vb.3,
        "pi" => std::f64::consts::PI,
        "abs" | "min" | "max" | "if" => {
            let mut args = Vec::new();
            if toks.get(*idx).map(String::as_str) == Some("(") {
                *idx += 1;
                while let Some(t) = toks.get(*idx).map(String::as_str) {
                    if t == ")" {
                        *idx += 1;
                        break;
                    }
                    if t == "," {
                        *idx += 1;
                        continue;
                    }
                    args.push(parse_formula_add(toks, idx, mods, forms, vb, depth + 1));
                }
            }
            match tok {
                "abs" => args.first().copied().unwrap_or(0.0).abs(),
                "min" => args
                    .first()
                    .copied()
                    .unwrap_or(0.0)
                    .min(args.get(1).copied().unwrap_or(0.0)),
                "max" => args
                    .first()
                    .copied()
                    .unwrap_or(0.0)
                    .max(args.get(1).copied().unwrap_or(0.0)),
                "if" => {
                    if args.first().copied().unwrap_or(0.0) > 0.0 {
                        args.get(1).copied().unwrap_or(0.0)
                    } else {
                        args.get(2).copied().unwrap_or(0.0)
                    }
                }
                _ => 0.0,
            }
        }
        _ if tok.starts_with('$') => tok[1..]
            .parse::<usize>()
            .ok()
            .and_then(|i| mods.get(i).copied())
            .unwrap_or(0.0),
        _ if tok.starts_with('?') => forms.get(&tok[1..]).copied().unwrap_or(0.0),
        _ => tok.parse::<f64>().unwrap_or(0.0),
    }
}

fn parse_view_box(raw: Option<&str>) -> (f64, f64, f64, f64) {
    let Some(s) = raw else {
        return (0.0, 0.0, 21_600.0, 21_600.0);
    };
    let nums: Vec<f64> = s
        .split(|c: char| c == ',' || c.is_ascii_whitespace())
        .filter(|p| !p.is_empty())
        .filter_map(|p| p.parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .collect();
    if nums.len() >= 4 && nums[2] > 0.0 && nums[3] > 0.0 {
        (nums[0], nums[1], nums[2], nums[3])
    } else {
        (0.0, 0.0, 21_600.0, 21_600.0)
    }
}

/// Compiles an ODF `draw:enhanced-path` or SVG `svg:d` path string into an OOXML `<a:custGeom>`
/// element (`<a:pathLst><a:path w="..." h="...">...`) with a hard command count cap.
fn compile_odf_path_to_cust_geom(
    path_str: &str,
    vb: (f64, f64, f64, f64),
    modifiers: &[f64],
    formulas: &HashMap<String, f64>,
) -> Result<Option<XmlElement>, EngineError> {
    let mut tokens: Vec<String> = Vec::new();
    let bytes = path_str.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() || b == b',' {
            i += 1;
            continue;
        }
        if b.is_ascii_alphabetic() && !matches!(b, b'e' | b'E') {
            tokens.push((b as char).to_string());
            i += 1;
            continue;
        }
        let start = i;
        if b == b'?' || b == b'$' {
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            tokens.push(path_str[start..i].to_string());
            continue;
        }
        if b == b'-' || b == b'+' {
            i += 1;
        }
        while i < bytes.len()
            && (bytes[i].is_ascii_digit()
                || bytes[i] == b'.'
                || bytes[i] == b'e'
                || bytes[i] == b'E')
        {
            if (bytes[i] == b'e' || bytes[i] == b'E')
                && i + 1 < bytes.len()
                && (bytes[i + 1] == b'+' || bytes[i + 1] == b'-')
            {
                i += 2;
            } else {
                i += 1;
            }
        }
        if i == start {
            i += 1;
            continue;
        }
        tokens.push(path_str[start..i].to_string());
    }

    let resolve_val = |tok: &str| -> Option<f64> {
        if let Some(rest) = tok.strip_prefix('$') {
            return rest
                .parse::<usize>()
                .ok()
                .and_then(|k| modifiers.get(k).copied());
        }
        if let Some(rest) = tok.strip_prefix('?') {
            return formulas.get(rest).copied();
        }
        tok.parse::<f64>().ok().filter(|v| v.is_finite())
    };

    let (vx, vy, vw, vh) = vb;
    let pt_el = |x: f64, y: f64| -> XmlElement {
        let mut p = XmlElement::new("a:pt");
        p.set_attr("x", ((x - vx).round() as i64).to_string());
        p.set_attr("y", ((y - vy).round() as i64).to_string());
        p
    };

    let mut path_el = XmlElement::new("a:path");
    path_el.set_attr("w", (vw.round().max(1.0) as i64).to_string());
    path_el.set_attr("h", (vh.round().max(1.0) as i64).to_string());

    let mut cur_x = vx;
    let mut cur_y = vy;
    let mut cmd_count = 0usize;
    let mut ti = 0usize;
    let mut active_cmd: Option<char> = None;

    while ti < tokens.len() {
        let tok = tokens[ti].as_str();
        if tok.len() == 1 && tok.as_bytes()[0].is_ascii_alphabetic() {
            active_cmd = tok.chars().next();
            ti += 1;
            if matches!(active_cmd, Some('Z' | 'z')) {
                cmd_count += 1;
                if cmd_count > MAX_ODP_PATH_COMMANDS {
                    return Err(EngineError::Opc(OpcError::LimitExceeded(
                        "ODP path command count exceeds limit",
                    )));
                }
                path_el
                    .children
                    .push(XmlNode::Element(XmlElement::new("a:close")));
                active_cmd = None;
            } else if matches!(active_cmd, Some('N' | 'F' | 'S')) {
                active_cmd = None;
            }
            continue;
        }
        let Some(cmd) = active_cmd else {
            ti += 1;
            continue;
        };
        cmd_count += 1;
        if cmd_count > MAX_ODP_PATH_COMMANDS {
            return Err(EngineError::Opc(OpcError::LimitExceeded(
                "ODP path command count exceeds limit",
            )));
        }
        match cmd {
            'M' | 'm' | 'L' | 'l' => {
                if ti + 1 >= tokens.len() {
                    break;
                }
                let (Some(x0), Some(y0)) = (resolve_val(&tokens[ti]), resolve_val(&tokens[ti + 1]))
                else {
                    ti += 1;
                    continue;
                };
                ti += 2;
                let (nx, ny) = if cmd.is_ascii_lowercase() {
                    (cur_x + x0, cur_y + y0)
                } else {
                    (x0, y0)
                };
                cur_x = nx;
                cur_y = ny;
                let tag = if matches!(cmd, 'M' | 'm') {
                    active_cmd = Some(if cmd == 'm' { 'l' } else { 'L' });
                    "a:moveTo"
                } else {
                    "a:lnTo"
                };
                let mut el = XmlElement::new(tag);
                el.children.push(XmlNode::Element(pt_el(nx, ny)));
                path_el.children.push(XmlNode::Element(el));
            }
            'H' | 'h' => {
                let Some(dx) = resolve_val(&tokens[ti]) else {
                    ti += 1;
                    continue;
                };
                ti += 1;
                cur_x = if cmd == 'h' { cur_x + dx } else { dx };
                let mut el = XmlElement::new("a:lnTo");
                el.children.push(XmlNode::Element(pt_el(cur_x, cur_y)));
                path_el.children.push(XmlNode::Element(el));
            }
            'V' | 'v' => {
                let Some(dy) = resolve_val(&tokens[ti]) else {
                    ti += 1;
                    continue;
                };
                ti += 1;
                cur_y = if cmd == 'v' { cur_y + dy } else { dy };
                let mut el = XmlElement::new("a:lnTo");
                el.children.push(XmlNode::Element(pt_el(cur_x, cur_y)));
                path_el.children.push(XmlNode::Element(el));
            }
            'C' | 'c' => {
                if ti + 5 >= tokens.len() {
                    break;
                }
                let vals: Vec<f64> = tokens[ti..ti + 6]
                    .iter()
                    .filter_map(|t| resolve_val(t))
                    .collect();
                ti += 6;
                if vals.len() == 6 {
                    let (p1x, p1y, p2x, p2y, ex, ey) = if cmd == 'c' {
                        (
                            cur_x + vals[0],
                            cur_y + vals[1],
                            cur_x + vals[2],
                            cur_y + vals[3],
                            cur_x + vals[4],
                            cur_y + vals[5],
                        )
                    } else {
                        (vals[0], vals[1], vals[2], vals[3], vals[4], vals[5])
                    };
                    cur_x = ex;
                    cur_y = ey;
                    let mut el = XmlElement::new("a:cubicBezTo");
                    el.children.push(XmlNode::Element(pt_el(p1x, p1y)));
                    el.children.push(XmlNode::Element(pt_el(p2x, p2y)));
                    el.children.push(XmlNode::Element(pt_el(ex, ey)));
                    path_el.children.push(XmlNode::Element(el));
                }
            }
            'Q' | 'q' => {
                if ti + 3 >= tokens.len() {
                    break;
                }
                let vals: Vec<f64> = tokens[ti..ti + 4]
                    .iter()
                    .filter_map(|t| resolve_val(t))
                    .collect();
                ti += 4;
                if vals.len() == 4 {
                    let (cx, cy, ex, ey) = if cmd == 'q' {
                        (
                            cur_x + vals[0],
                            cur_y + vals[1],
                            cur_x + vals[2],
                            cur_y + vals[3],
                        )
                    } else {
                        (vals[0], vals[1], vals[2], vals[3])
                    };
                    cur_x = ex;
                    cur_y = ey;
                    let mut el = XmlElement::new("a:quadBezTo");
                    el.children.push(XmlNode::Element(pt_el(cx, cy)));
                    el.children.push(XmlNode::Element(pt_el(ex, ey)));
                    path_el.children.push(XmlNode::Element(el));
                }
            }
            'A' | 'B' | 'W' => {
                // ODF enhanced arc: (x1 y1 x2 y2 x3 y3 x4 y4) -> approximate with line to end point.
                if ti + 7 >= tokens.len() {
                    break;
                }
                if let (Some(ex), Some(ey)) =
                    (resolve_val(&tokens[ti + 6]), resolve_val(&tokens[ti + 7]))
                {
                    cur_x = ex;
                    cur_y = ey;
                    let mut el = XmlElement::new("a:lnTo");
                    el.children.push(XmlNode::Element(pt_el(ex, ey)));
                    path_el.children.push(XmlNode::Element(el));
                }
                ti += 8;
            }
            _ => {
                ti += 1;
            }
        }
    }

    if path_el.children.is_empty() {
        return Ok(None);
    }
    let mut cust = XmlElement::new("a:custGeom");
    cust.children
        .push(XmlNode::Element(XmlElement::new("a:avLst")));
    cust.children
        .push(XmlNode::Element(XmlElement::new("a:gdLst")));
    cust.children
        .push(XmlNode::Element(XmlElement::new("a:ahLst")));
    cust.children
        .push(XmlNode::Element(XmlElement::new("a:cxnLst")));
    let mut rect = XmlElement::new("a:rect");
    rect.set_attr("l", "l");
    rect.set_attr("t", "t");
    rect.set_attr("r", "r");
    rect.set_attr("b", "b");
    cust.children.push(XmlNode::Element(rect));
    let mut plst = XmlElement::new("a:pathLst");
    plst.children.push(XmlNode::Element(path_el));
    cust.children.push(XmlNode::Element(plst));
    Ok(Some(cust))
}

fn compile_polygon_to_cust_geom(
    points_str: &str,
    vb: (f64, f64, f64, f64),
    close: bool,
) -> Option<XmlElement> {
    let mut pts = Vec::new();
    for pair in points_str.split_ascii_whitespace() {
        let mut it = pair.split(',');
        let x: f64 = it.next()?.parse().ok()?;
        let y: f64 = it.next()?.parse().ok()?;
        if x.is_finite() && y.is_finite() {
            pts.push((x, y));
            if pts.len() >= MAX_ODP_PATH_COMMANDS {
                break;
            }
        }
    }
    if pts.len() < 2 {
        return None;
    }
    let (vx, vy, vw, vh) = vb;
    let mut path_el = XmlElement::new("a:path");
    path_el.set_attr("w", (vw.round().max(1.0) as i64).to_string());
    path_el.set_attr("h", (vh.round().max(1.0) as i64).to_string());
    for (idx, (x, y)) in pts.into_iter().enumerate() {
        let mut cmd = XmlElement::new(if idx == 0 { "a:moveTo" } else { "a:lnTo" });
        let mut pt = XmlElement::new("a:pt");
        pt.set_attr("x", ((x - vx).round() as i64).to_string());
        pt.set_attr("y", ((y - vy).round() as i64).to_string());
        cmd.children.push(XmlNode::Element(pt));
        path_el.children.push(XmlNode::Element(cmd));
    }
    if close {
        path_el
            .children
            .push(XmlNode::Element(XmlElement::new("a:close")));
    }
    let mut cust = XmlElement::new("a:custGeom");
    cust.children
        .push(XmlNode::Element(XmlElement::new("a:avLst")));
    let mut plst = XmlElement::new("a:pathLst");
    plst.children.push(XmlNode::Element(path_el));
    cust.children.push(XmlNode::Element(plst));
    Some(cust)
}

fn build_rpr_element(tp: &OdpTextProps) -> XmlElement {
    let mut rpr = XmlElement::new("a:rPr");
    rpr.set_attr("lang", "en-US");
    if let Some(sz) = tp.font_size_100 {
        rpr.set_attr("sz", sz.to_string());
    }
    if tp.bold == Some(true) {
        rpr.set_attr("b", "1");
    }
    if tp.italic == Some(true) {
        rpr.set_attr("i", "1");
    }
    if tp.underline == Some(true) {
        rpr.set_attr("u", "sng");
    }
    if tp.strike == Some(true) {
        rpr.set_attr("strike", "sngStrike");
    }
    if let Some(c) = tp.color {
        let mut sf = XmlElement::new("a:solidFill");
        let mut srgb = XmlElement::new("a:srgbClr");
        srgb.set_attr("val", c.to_hex_upper());
        sf.children.push(XmlNode::Element(srgb));
        rpr.children.push(XmlNode::Element(sf));
    }
    if let Some(hl) = tp.highlight {
        let mut h = XmlElement::new("a:highlight");
        let mut srgb = XmlElement::new("a:srgbClr");
        srgb.set_attr("val", hl.to_hex_upper());
        h.children.push(XmlNode::Element(srgb));
        rpr.children.push(XmlNode::Element(h));
    }
    if let Some(ref fam) = tp.font_family {
        if !fam.is_empty() {
            let mut lat = XmlElement::new("a:latin");
            lat.set_attr("typeface", fam);
            rpr.children.push(XmlNode::Element(lat));
        }
    }
    rpr
}

fn merge_text_props(base: &OdpTextProps, over: &OdpTextProps) -> OdpTextProps {
    OdpTextProps {
        font_family: over
            .font_family
            .clone()
            .or_else(|| base.font_family.clone()),
        font_size_100: over.font_size_100.or(base.font_size_100),
        bold: over.bold.or(base.bold),
        italic: over.italic.or(base.italic),
        underline: over.underline.or(base.underline),
        strike: over.strike.or(base.strike),
        color: over.color.or(base.color),
        highlight: over.highlight.or(base.highlight),
    }
}

fn collect_inline_runs(
    el: &XmlElement,
    styles: &OdpStyles,
    inherited: &OdpTextProps,
    out_nodes: &mut Vec<XmlNode>,
    text_budget: &mut usize,
    depth: usize,
) -> Result<(), EngineError> {
    if depth > MAX_ODP_GROUP_DEPTH {
        return Err(EngineError::Opc(OpcError::LimitExceeded(
            "ODP inline text nesting depth exceeded",
        )));
    }
    for child in &el.children {
        match child {
            XmlNode::Text(t) | XmlNode::CData(t) => {
                if t.is_empty() {
                    continue;
                }
                *text_budget = text_budget.saturating_add(t.len());
                if *text_budget > MAX_ODP_TEXT_BYTES {
                    return Err(EngineError::Opc(OpcError::LimitExceeded(
                        "ODP text byte budget exceeded",
                    )));
                }
                let mut r = XmlElement::new("a:r");
                r.children
                    .push(XmlNode::Element(build_rpr_element(inherited)));
                let mut at = XmlElement::new("a:t");
                at.children.push(XmlNode::Text(t.clone()));
                r.children.push(XmlNode::Element(at));
                out_nodes.push(XmlNode::Element(r));
            }
            XmlNode::Element(sub) => match sub.local_name() {
                "span" | "a" => {
                    let over = styles.resolve_text(sub.attr("style-name"));
                    let merged = merge_text_props(inherited, &over);
                    collect_inline_runs(sub, styles, &merged, out_nodes, text_budget, depth + 1)?;
                }
                "line-break" => {
                    let mut br = XmlElement::new("a:br");
                    br.children
                        .push(XmlNode::Element(build_rpr_element(inherited)));
                    out_nodes.push(XmlNode::Element(br));
                }
                "tab" => {
                    let mut r = XmlElement::new("a:r");
                    r.children
                        .push(XmlNode::Element(build_rpr_element(inherited)));
                    let mut at = XmlElement::new("a:t");
                    at.children.push(XmlNode::Text("\t".to_string()));
                    r.children.push(XmlNode::Element(at));
                    out_nodes.push(XmlNode::Element(r));
                }
                "s" => {
                    let cnt = sub
                        .attr("c")
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(1)
                        .min(256);
                    let mut r = XmlElement::new("a:r");
                    r.children
                        .push(XmlNode::Element(build_rpr_element(inherited)));
                    let mut at = XmlElement::new("a:t");
                    at.children.push(XmlNode::Text(" ".repeat(cnt)));
                    r.children.push(XmlNode::Element(at));
                    out_nodes.push(XmlNode::Element(r));
                }
                _ => {
                    collect_inline_runs(sub, styles, inherited, out_nodes, text_budget, depth + 1)?;
                }
            },
            XmlNode::Comment(_) | XmlNode::ProcessingInstruction { .. } => {}
        }
    }
    Ok(())
}

fn collect_paragraphs_from_container(
    el: &XmlElement,
    styles: &OdpStyles,
    default_text: &OdpTextProps,
    list_level: u8,
    out: &mut Vec<XmlElement>,
    text_budget: &mut usize,
    depth: usize,
) -> Result<(), EngineError> {
    if depth > MAX_ODP_GROUP_DEPTH {
        return Err(EngineError::Opc(OpcError::LimitExceeded(
            "ODP paragraph nesting depth exceeded",
        )));
    }
    for child in el.child_elements() {
        match child.local_name() {
            "p" | "h" => {
                let p_style = styles.resolve_para(child.attr("style-name"));
                let p_text =
                    merge_text_props(default_text, &styles.resolve_text(child.attr("style-name")));
                let mut ap = XmlElement::new("a:p");
                let mut ppr = XmlElement::new("a:pPr");
                if let Some(ref algn) = p_style.align {
                    let mapped = match algn.as_str() {
                        "center" => Some("ctr"),
                        "end" | "right" => Some("r"),
                        "justify" => Some("just"),
                        "start" | "left" => Some("l"),
                        _ => None,
                    };
                    if let Some(m) = mapped {
                        ppr.set_attr("algn", m);
                    }
                }
                if p_style.rtl == Some(true) {
                    ppr.set_attr("rtl", "1");
                }
                if let Some(ml) = p_style.margin_left_emu {
                    ppr.set_attr("marL", ml.max(0).to_string());
                }
                if list_level > 0 {
                    ppr.set_attr("lvl", (list_level.saturating_sub(1)).min(8).to_string());
                    let mut bu = XmlElement::new("a:buChar");
                    bu.set_attr("char", "•");
                    ppr.children.push(XmlNode::Element(bu));
                }
                ap.children.push(XmlNode::Element(ppr));
                let mut runs = Vec::new();
                collect_inline_runs(child, styles, &p_text, &mut runs, text_budget, depth + 1)?;
                ap.children.extend(runs);
                out.push(ap);
            }
            "list" => {
                for li in child.child_elements() {
                    if li.local_name() == "list-item" || li.local_name() == "list-header" {
                        collect_paragraphs_from_container(
                            li,
                            styles,
                            default_text,
                            list_level.saturating_add(1),
                            out,
                            text_budget,
                            depth + 1,
                        )?;
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn collect_plain_text(
    el: &XmlElement,
    out: &mut String,
    budget: &mut usize,
) -> Result<(), EngineError> {
    for child in &el.children {
        match child {
            XmlNode::Text(t) | XmlNode::CData(t) => {
                *budget = budget.saturating_add(t.len());
                if *budget > MAX_ODP_TEXT_BYTES {
                    return Err(EngineError::Opc(OpcError::LimitExceeded(
                        "ODP plain text budget exceeded",
                    )));
                }
                out.push_str(t);
            }
            XmlNode::Element(sub) => {
                if sub.local_name() == "line-break" {
                    out.push('\n');
                } else if sub.local_name() == "p" || sub.local_name() == "h" {
                    if !out.is_empty() && !out.ends_with('\n') {
                        out.push('\n');
                    }
                    collect_plain_text(sub, out, budget)?;
                } else {
                    collect_plain_text(sub, out, budget)?;
                }
            }
            XmlNode::Comment(_) | XmlNode::ProcessingInstruction { .. } => {}
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn build_ooxml_shape_element(
    shape_id: u32,
    name: &str,
    x: i64,
    y: i64,
    cx: i64,
    cy: i64,
    rot_deg: f64,
    preset: Option<&str>,
    cust_geom: Option<XmlElement>,
    graphic: &OdpGraphicProps,
    gradients: &HashMap<String, OdpGradient>,
    paragraphs: Vec<XmlElement>,
) -> XmlElement {
    let mut sp = XmlElement::new("p:sp");

    let mut nv = XmlElement::new("p:nvSpPr");
    let mut cnv = XmlElement::new("p:cNvPr");
    cnv.set_attr("id", shape_id.to_string());
    cnv.set_attr("name", name);
    nv.children.push(XmlNode::Element(cnv));
    nv.children
        .push(XmlNode::Element(XmlElement::new("p:cNvSpPr")));
    nv.children
        .push(XmlNode::Element(XmlElement::new("p:nvPr")));
    sp.children.push(XmlNode::Element(nv));

    let mut sp_pr = XmlElement::new("p:spPr");
    let mut xfrm = XmlElement::new("a:xfrm");
    if rot_deg.abs() > 0.01 {
        let rot_60k = (rot_deg * 60_000.0).round() as i64;
        xfrm.set_attr("rot", rot_60k.to_string());
    }
    let mut off = XmlElement::new("a:off");
    off.set_attr("x", x.to_string());
    off.set_attr("y", y.to_string());
    let mut ext = XmlElement::new("a:ext");
    ext.set_attr("cx", cx.max(1).to_string());
    ext.set_attr("cy", cy.max(1).to_string());
    xfrm.children.push(XmlNode::Element(off));
    xfrm.children.push(XmlNode::Element(ext));
    sp_pr.children.push(XmlNode::Element(xfrm));

    if let Some(cg) = cust_geom {
        sp_pr.children.push(XmlNode::Element(cg));
    } else {
        let mut prst = XmlElement::new("a:prstGeom");
        prst.set_attr("prst", preset.unwrap_or("rect"));
        prst.children
            .push(XmlNode::Element(XmlElement::new("a:avLst")));
        sp_pr.children.push(XmlNode::Element(prst));
    }

    match graphic.fill_kind.as_deref() {
        Some("none") => {
            sp_pr
                .children
                .push(XmlNode::Element(XmlElement::new("a:noFill")));
        }
        Some("gradient") => {
            if let Some(g) = graphic
                .fill_gradient
                .as_deref()
                .and_then(|n| gradients.get(n))
            {
                let mut gf = XmlElement::new("a:gradFill");
                let mut gs_lst = XmlElement::new("a:gsLst");
                for (pos, c) in [(0, g.start_color), (100_000, g.end_color)] {
                    let mut gs = XmlElement::new("a:gs");
                    gs.set_attr("pos", pos.to_string());
                    let mut srgb = XmlElement::new("a:srgbClr");
                    srgb.set_attr("val", c.to_hex_upper());
                    gs.children.push(XmlNode::Element(srgb));
                    gs_lst.children.push(XmlNode::Element(gs));
                }
                gf.children.push(XmlNode::Element(gs_lst));
                let mut lin = XmlElement::new("a:lin");
                lin.set_attr("ang", ((g.angle_deg * 60_000.0).round() as i64).to_string());
                lin.set_attr("scaled", "1");
                gf.children.push(XmlNode::Element(lin));
                sp_pr.children.push(XmlNode::Element(gf));
            }
        }
        _ => {
            if let Some(c) = graphic.fill_color {
                let mut sf = XmlElement::new("a:solidFill");
                let mut srgb = XmlElement::new("a:srgbClr");
                srgb.set_attr("val", c.to_hex_upper());
                if let Some(a) = graphic.opacity_u8 {
                    if a < 255 {
                        let mut alpha = XmlElement::new("a:alpha");
                        alpha.set_attr("val", ((u32::from(a) * 100_000) / 255).to_string());
                        srgb.children.push(XmlNode::Element(alpha));
                    }
                }
                sf.children.push(XmlNode::Element(srgb));
                sp_pr.children.push(XmlNode::Element(sf));
            }
        }
    }

    match graphic.stroke_kind.as_deref() {
        Some("none") => {
            let mut ln = XmlElement::new("a:ln");
            ln.children
                .push(XmlNode::Element(XmlElement::new("a:noFill")));
            sp_pr.children.push(XmlNode::Element(ln));
        }
        Some("solid") | Some("dash") => {
            let mut ln = XmlElement::new("a:ln");
            if let Some(w) = graphic.stroke_width_emu {
                ln.set_attr("w", w.max(6_350).to_string());
            }
            if let Some(c) = graphic.stroke_color {
                let mut sf = XmlElement::new("a:solidFill");
                let mut srgb = XmlElement::new("a:srgbClr");
                srgb.set_attr("val", c.to_hex_upper());
                sf.children.push(XmlNode::Element(srgb));
                ln.children.push(XmlNode::Element(sf));
            }
            if graphic.stroke_kind.as_deref() == Some("dash") || graphic.stroke_dash.is_some() {
                let mut dash = XmlElement::new("a:prstDash");
                dash.set_attr("val", "dash");
                ln.children.push(XmlNode::Element(dash));
            }
            sp_pr.children.push(XmlNode::Element(ln));
        }
        _ => {}
    }

    sp.children.push(XmlNode::Element(sp_pr));

    let mut tx = XmlElement::new("p:txBody");
    let mut bpr = XmlElement::new("a:bodyPr");
    bpr.set_attr("wrap", "square");
    if let Some(ref va) = graphic.vert_align {
        let anchor = match va.as_str() {
            "middle" => "ctr",
            "bottom" => "b",
            _ => "t",
        };
        bpr.set_attr("anchor", anchor);
    }
    tx.children.push(XmlNode::Element(bpr));
    tx.children
        .push(XmlNode::Element(XmlElement::new("a:lstStyle")));
    if paragraphs.is_empty() {
        tx.children.push(XmlNode::Element(XmlElement::new("a:p")));
    } else {
        for p in paragraphs {
            tx.children.push(XmlNode::Element(p));
        }
    }
    sp.children.push(XmlNode::Element(tx));
    sp
}

#[allow(clippy::too_many_arguments)]
fn import_odp_table(
    sess: &mut PresentationSession,
    slide_index: usize,
    shape_id: u32,
    name: &str,
    x: i64,
    y: i64,
    w: i64,
    h: i64,
    table_el: &XmlElement,
    styles: &OdpStyles,
    text_budget: &mut usize,
) -> Result<(), EngineError> {
    let mut col_widths: Vec<i64> = Vec::new();
    let mut rows: Vec<&XmlElement> = Vec::new();
    for child in table_el.child_elements() {
        match child.local_name() {
            "table-column" => {
                let repeat = child
                    .attr("number-columns-repeated")
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(1)
                    .min(MAX_ODP_TABLE_COLS);
                let cw = child
                    .attr("style-name")
                    .and_then(|n| styles.styles.get(n))
                    .and_then(|s| s.col_width_emu)
                    .unwrap_or(1_500_000);
                for _ in 0..repeat {
                    if col_widths.len() >= MAX_ODP_TABLE_COLS {
                        break;
                    }
                    col_widths.push(cw);
                }
            }
            "table-row" => {
                if rows.len() >= MAX_ODP_TABLE_ROWS {
                    return Err(EngineError::Opc(OpcError::LimitExceeded(
                        "ODP table row count exceeds limit",
                    )));
                }
                rows.push(child);
            }
            "table-header-rows" => {
                for r in child.child_elements() {
                    if r.local_name() == "table-row" {
                        if rows.len() >= MAX_ODP_TABLE_ROWS {
                            return Err(EngineError::Opc(OpcError::LimitExceeded(
                                "ODP table row count exceeds limit",
                            )));
                        }
                        rows.push(r);
                    }
                }
            }
            _ => {}
        }
    }
    if rows.is_empty() {
        return Ok(());
    }
    let num_cols = col_widths.len().clamp(1, MAX_ODP_TABLE_COLS);
    let num_rows = rows.len();
    if num_rows.saturating_mul(num_cols) > MAX_ODP_TABLE_CELLS {
        return Err(EngineError::Opc(OpcError::LimitExceeded(
            "ODP table cell count exceeds limit",
        )));
    }

    if col_widths.len() < num_cols {
        let def_w = (w / (num_cols as i64)).max(360_000);
        col_widths.resize(num_cols, def_w);
    }
    let mut row_heights = Vec::with_capacity(num_rows);
    for r in &rows {
        let rh = r
            .attr("style-name")
            .and_then(|n| styles.styles.get(n))
            .and_then(|s| s.row_height_emu)
            .unwrap_or((h / (num_rows as i64)).max(360_000));
        row_heights.push(rh);
    }
    let col_widths_i64: Vec<i64> = col_widths.into_iter().take(num_cols).collect();

    let mut builder = TableBuilder::on_slide(slide_index, shape_id, num_rows, num_cols)
        .name(name)
        .at_emu(x.max(0), y.max(0))
        .col_widths_emu(&col_widths_i64)
        .row_heights_emu(&row_heights);

    for (ri, row_el) in rows.iter().enumerate() {
        let mut ci = 0usize;
        for cell in row_el.child_elements() {
            if ci >= num_cols {
                break;
            }
            let repeat = cell
                .attr("number-columns-repeated")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(1)
                .min(num_cols - ci);
            match cell.local_name() {
                "table-cell" => {
                    let mut text = String::new();
                    collect_plain_text(cell, &mut text, text_budget)?;
                    let trimmed = text.trim();
                    let bg = cell
                        .attr("style-name")
                        .and_then(|n| styles.styles.get(n))
                        .and_then(|s| s.cell_bg);
                    let cspan = cell
                        .attr("number-columns-spanned")
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(1);
                    let rspan = cell
                        .attr("number-rows-spanned")
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(1);
                    for k in 0..repeat {
                        let col = ci + k;
                        if !trimmed.is_empty() {
                            builder = builder.cell_text(ri, col, trimmed);
                        }
                        if let Some(c) = bg {
                            builder = builder.cell_fill_hex(ri, col, &c.to_hex_upper());
                        }
                        if k == 0 && (cspan > 1 || rspan > 1) {
                            builder = builder.merge_cells(ri, col, rspan, cspan);
                        }
                    }
                    ci += repeat;
                }
                "covered-table-cell" => {
                    ci += repeat;
                }
                _ => {}
            }
        }
    }

    sess.apply_table(builder)?;
    Ok(())
}

struct SlideImportCtx<'a> {
    odp: &'a OpcPackage,
    styles: &'a OdpStyles,
    slide_index: usize,
    next_shape_id: u32,
    shape_count: usize,
    text_budget: &'a mut usize,
    xml_shapes: Vec<XmlElement>,
    odf_id_to_shape_id: HashMap<String, u32>,
}

fn import_odp_draw_element(
    sess: &mut PresentationSession,
    ctx: &mut SlideImportCtx<'_>,
    el: &XmlElement,
    parent_xfrm: Transform2dSimple,
    depth: usize,
) -> Result<(), EngineError> {
    if depth > MAX_ODP_GROUP_DEPTH {
        return Err(EngineError::Opc(OpcError::LimitExceeded(
            "ODP group nesting depth exceeded",
        )));
    }
    let local = el.local_name();
    let local_xfrm = parse_draw_transform(el.attr("transform"));
    let xfrm = Transform2dSimple {
        tx_emu: parent_xfrm.tx_emu.saturating_add(local_xfrm.tx_emu),
        ty_emu: parent_xfrm.ty_emu.saturating_add(local_xfrm.ty_emu),
        rot_deg: parent_xfrm.rot_deg + local_xfrm.rot_deg,
    };

    if local == "g" {
        for child in el.child_elements() {
            import_odp_draw_element(sess, ctx, child, xfrm, depth + 1)?;
        }
        return Ok(());
    }

    if !matches!(
        local,
        "frame"
            | "rect"
            | "ellipse"
            | "circle"
            | "line"
            | "polygon"
            | "polyline"
            | "path"
            | "custom-shape"
    ) {
        return Ok(());
    }

    ctx.shape_count += 1;
    if ctx.shape_count > MAX_ODP_SHAPES_PER_SLIDE {
        return Err(EngineError::Opc(OpcError::LimitExceeded(
            "ODP shapes per slide exceeds limit",
        )));
    }

    let shape_id = ctx.next_shape_id;
    ctx.next_shape_id += 1;
    if let Some(odf_id) = el.attr("id") {
        ctx.odf_id_to_shape_id.insert(odf_id.to_string(), shape_id);
    }
    let name = el
        .attr("name")
        .map(String::from)
        .unwrap_or_else(|| format!("Shape_{}", shape_id));

    let (x, y, cx, cy) = if local == "line" {
        let x1 = el.attr("x1").and_then(parse_length_emu).unwrap_or(0);
        let y1 = el.attr("y1").and_then(parse_length_emu).unwrap_or(0);
        let x2 = el.attr("x2").and_then(parse_length_emu).unwrap_or(914_400);
        let y2 = el.attr("y2").and_then(parse_length_emu).unwrap_or(0);
        (
            x1.min(x2).saturating_add(xfrm.tx_emu),
            y1.min(y2).saturating_add(xfrm.ty_emu),
            (x2 - x1).abs().max(12_700),
            (y2 - y1).abs().max(12_700),
        )
    } else {
        let bx = el.attr("x").and_then(parse_length_emu).unwrap_or(0);
        let by = el.attr("y").and_then(parse_length_emu).unwrap_or(0);
        let bw = el
            .attr("width")
            .and_then(parse_length_emu)
            .unwrap_or(1_828_800)
            .max(12_700);
        let bh = el
            .attr("height")
            .and_then(parse_length_emu)
            .unwrap_or(914_400)
            .max(12_700);
        (
            bx.saturating_add(xfrm.tx_emu),
            by.saturating_add(xfrm.ty_emu),
            bw,
            bh,
        )
    };

    let style_name = el.attr("style-name").or_else(|| el.attr("text-style-name"));
    let graphic = ctx.styles.resolve_graphic(style_name);
    let default_text = ctx
        .styles
        .resolve_text(el.attr("text-style-name").or(style_name));

    if local == "frame" {
        if let Some(tbl) = el.find_child("table") {
            return import_odp_table(
                sess,
                ctx.slide_index,
                shape_id,
                &name,
                x,
                y,
                cx,
                cy,
                tbl,
                ctx.styles,
                ctx.text_budget,
            );
        }
        if let Some(img) = el.find_child("image") {
            if let Some(href) = img.attr("href") {
                let clean_href = href.trim().trim_start_matches("./");
                // Fail-closed: reject external local/UNC/script URIs and path traversal.
                if clean_href.contains("://")
                    || clean_href.starts_with("\\\\")
                    || clean_href.starts_with("//")
                    || clean_href.starts_with("file:")
                {
                    if !classify_external_target(clean_href).is_safe() {
                        return Err(EngineError::Opc(OpcError::UnsafeExternalRelationship(
                            clean_href.to_string(),
                        )));
                    }
                    return Ok(());
                }
                let safe_path = validate_opc_entry_path(clean_href, true)?;
                if let Some(raw_img) = ctx.odp.get_part(&safe_path) {
                    let ext = safe_path.rsplit('.').next().unwrap_or("png");
                    let _ = sess.add_picture(
                        ctx.slide_index,
                        &raw_img,
                        ext,
                        Emu(x.max(0)),
                        Emu(y.max(0)),
                        Emu(cx),
                        Emu(cy),
                    );
                }
            }
            return Ok(());
        }
        let mut paras = Vec::new();
        if let Some(tb) = el.find_child("text-box") {
            collect_paragraphs_from_container(
                tb,
                ctx.styles,
                &default_text,
                0,
                &mut paras,
                ctx.text_budget,
                depth + 1,
            )?;
        }
        ctx.xml_shapes.push(build_ooxml_shape_element(
            shape_id,
            &name,
            x,
            y,
            cx,
            cy,
            xfrm.rot_deg,
            Some("rect"),
            None,
            &graphic,
            &ctx.styles.gradients,
            paras,
        ));
        return Ok(());
    }

    let mut paras = Vec::new();
    collect_paragraphs_from_container(
        el,
        ctx.styles,
        &default_text,
        0,
        &mut paras,
        ctx.text_budget,
        depth + 1,
    )?;

    let (preset, cust_geom) = match local {
        "rect" => {
            let p = if el
                .attr("corner-radius")
                .and_then(parse_length_emu)
                .unwrap_or(0)
                > 0
            {
                "roundRect"
            } else {
                "rect"
            };
            (Some(p), None)
        }
        "ellipse" | "circle" => (Some("ellipse"), None),
        "line" => (Some("line"), None),
        "polygon" => {
            let vb = parse_view_box(el.attr("viewBox"));
            let cg = el
                .attr("points")
                .and_then(|p| compile_polygon_to_cust_geom(p, vb, true));
            (Some("rect"), cg)
        }
        "polyline" => {
            let vb = parse_view_box(el.attr("viewBox"));
            let cg = el
                .attr("points")
                .and_then(|p| compile_polygon_to_cust_geom(p, vb, false));
            (Some("rect"), cg)
        }
        "path" => {
            let vb = parse_view_box(el.attr("viewBox"));
            let cg = match el.attr("d") {
                Some(d) => compile_odf_path_to_cust_geom(d, vb, &[], &HashMap::new())?,
                None => None,
            };
            (Some("rect"), cg)
        }
        "custom-shape" => {
            if let Some(eg) = el.find_child("enhanced-geometry") {
                let raw_type = eg.attr("type").unwrap_or("non-primitive");
                let vb = parse_view_box(eg.attr("viewBox"));
                let modifiers: Vec<f64> = eg
                    .attr("modifiers")
                    .map(|m| {
                        m.split_ascii_whitespace()
                            .filter_map(|v| v.parse::<f64>().ok())
                            .filter(|v| v.is_finite())
                            .collect()
                    })
                    .unwrap_or_default();
                let mut formulas: HashMap<String, f64> = HashMap::new();
                for eq in eg.child_elements() {
                    if eq.local_name() == "equation" {
                        if let (Some(fname), Some(formula)) = (eq.attr("name"), eq.attr("formula"))
                        {
                            let v = eval_odf_formula(formula, &modifiers, &formulas, vb);
                            formulas.insert(fname.to_string(), v);
                        }
                    }
                }
                let mapped_preset = if raw_type != "non-primitive" {
                    map_odf_custom_shape_type(raw_type)
                } else {
                    None
                };
                if let Some(prst) = mapped_preset {
                    (Some(prst), None)
                } else if let Some(ep) = eg.attr("enhanced-path") {
                    let cg = compile_odf_path_to_cust_geom(ep, vb, &modifiers, &formulas)?;
                    (Some("rect"), cg)
                } else {
                    (Some("rect"), None)
                }
            } else {
                (Some("rect"), None)
            }
        }
        _ => (Some("rect"), None),
    };

    ctx.xml_shapes.push(build_ooxml_shape_element(
        shape_id,
        &name,
        x,
        y,
        cx,
        cy,
        xfrm.rot_deg,
        preset,
        cust_geom,
        &graphic,
        &ctx.styles.gradients,
        paras,
    ));
    Ok(())
}

fn collect_anim_targets(
    el: &XmlElement,
    id_map: &HashMap<String, u32>,
    out: &mut Vec<(u32, u32)>,
    depth: usize,
) {
    if depth > MAX_ODP_GROUP_DEPTH || out.len() >= 128 {
        return;
    }
    if let Some(target) = el.attr("targetElement") {
        if let Some(&sid) = id_map.get(target) {
            let dur = el
                .attr("dur")
                .and_then(parse_iso_duration_ms)
                .unwrap_or(500);
            if !out.iter().any(|&(s, _)| s == sid) {
                out.push((sid, dur));
            }
        }
    }
    for child in el.child_elements() {
        collect_anim_targets(child, id_map, out, depth + 1);
    }
}

fn build_ooxml_timing_element(targets: &[(u32, u32)]) -> XmlElement {
    let mut child_tn_lst = XmlElement::new("p:childTnLst");
    let mut next_tn_id = 3u32;
    for &(shape_id, dur_ms) in targets {
        let mut set_el = XmlElement::new("p:set");
        let mut cbhvr = XmlElement::new("p:cBhvr");
        let mut ctn = XmlElement::new("p:cTn");
        ctn.set_attr("id", next_tn_id.to_string());
        next_tn_id += 1;
        ctn.set_attr("dur", dur_ms.to_string());
        ctn.set_attr("fill", "hold");
        cbhvr.children.push(XmlNode::Element(ctn));
        let mut tgt = XmlElement::new("p:tgtEl");
        let mut sp_tgt = XmlElement::new("p:spTgt");
        sp_tgt.set_attr("spid", shape_id.to_string());
        tgt.children.push(XmlNode::Element(sp_tgt));
        cbhvr.children.push(XmlNode::Element(tgt));
        let mut attr_lst = XmlElement::new("p:attrNameLst");
        let mut attr_name = XmlElement::new("p:attrName");
        attr_name
            .children
            .push(XmlNode::Text("style.visibility".to_string()));
        attr_lst.children.push(XmlNode::Element(attr_name));
        cbhvr.children.push(XmlNode::Element(attr_lst));
        set_el.children.push(XmlNode::Element(cbhvr));
        let mut to = XmlElement::new("p:to");
        let mut sv = XmlElement::new("p:strVal");
        sv.set_attr("val", "visible");
        to.children.push(XmlNode::Element(sv));
        set_el.children.push(XmlNode::Element(to));
        child_tn_lst.children.push(XmlNode::Element(set_el));
    }

    let mut seq_ctn = XmlElement::new("p:cTn");
    seq_ctn.set_attr("id", "2");
    seq_ctn.set_attr("dur", "indefinite");
    seq_ctn.set_attr("nodeType", "mainSeq");
    seq_ctn.children.push(XmlNode::Element(child_tn_lst));
    let mut seq = XmlElement::new("p:seq");
    seq.children.push(XmlNode::Element(seq_ctn));

    let mut root_children = XmlElement::new("p:childTnLst");
    root_children.children.push(XmlNode::Element(seq));
    let mut root_ctn = XmlElement::new("p:cTn");
    root_ctn.set_attr("id", "1");
    root_ctn.set_attr("dur", "indefinite");
    root_ctn.set_attr("nodeType", "tmRoot");
    root_ctn.children.push(XmlNode::Element(root_children));
    let mut par = XmlElement::new("p:par");
    par.children.push(XmlNode::Element(root_ctn));
    let mut tn_lst = XmlElement::new("p:tnLst");
    tn_lst.children.push(XmlNode::Element(par));
    let mut timing = XmlElement::new("p:timing");
    timing.children.push(XmlNode::Element(tn_lst));
    timing
}

impl PresentationSession {
    /// Opens an OASIS OpenDocument Presentation 1.2 (`.odp`) package with Fail-Closed limits
    /// and lowers its slides, styles, shapes, custom geometry, images, tables, notes,
    /// transitions, animations, and sections into a live [`PresentationSession`].
    pub fn open_odp(bytes: &[u8], limits: ArchiveLimits) -> Result<Self, EngineError> {
        Self::open_odp_with_options(bytes, &OpenOptions::default().with_limits(limits))
    }

    /// Opens an `.odp` presentation with explicit [`OpenOptions`] (ZIP security policy,
    /// isolated host fonts, and `SharedFontDb`).
    pub fn open_odp_with_options(bytes: &[u8], options: &OpenOptions) -> Result<Self, EngineError> {
        let odp = OpcPackage::from_bytes_with_policy(bytes, options.zip_policy)?;
        if let Ok(mt) = odp.get_part_str("mimetype") {
            let trimmed = mt.trim();
            if !trimmed.is_empty()
                && !trimmed.starts_with("application/vnd.oasis.opendocument.presentation")
            {
                return Err(EngineError::MissingStructure(
                    "ODF mimetype is not a presentation document",
                ));
            }
        }

        let content_xml = odp
            .get_part_str("content.xml")
            .map_err(|_| EngineError::MissingStructure("ODP archive missing content.xml"))?;
        let content_doc = parse_xml(&*content_xml)?;

        let mut styles = OdpStyles::default();
        if let Ok(styles_xml) = odp.get_part_str("styles.xml") {
            let styles_doc = parse_xml(&*styles_xml)?;
            styles.ingest_document(&styles_doc.root);
        }
        styles.ingest_document(&content_doc.root);

        let pres_el = content_doc
            .root
            .find_child("body")
            .and_then(|b| b.find_child("presentation"))
            .ok_or(EngineError::MissingStructure(
                "ODP content.xml missing office:body/office:presentation",
            ))?;

        let pages: Vec<&XmlElement> = pres_el
            .child_elements()
            .filter(|c| c.local_name() == "page")
            .collect();
        if pages.len() > MAX_ODP_SLIDES {
            return Err(EngineError::Opc(OpcError::LimitExceeded(
                "ODP slide count exceeds limit",
            )));
        }

        // Resolve slide dimensions from first slide's master page layout or any page-layout.
        let (slide_w, slide_h) = pages
            .first()
            .and_then(|p| p.attr("master-page-name"))
            .and_then(|mn| styles.masters.get(mn))
            .and_then(|m| m.page_layout_name.as_deref())
            .and_then(|pl| styles.page_layouts.get(pl).copied())
            .or_else(|| styles.page_layouts.values().next().copied())
            .unwrap_or((10_058_400, 5_657_850));

        let mut sess = PresentationSession::new_blank(
            Emu(slide_w.clamp(914_400, 51_206_400)),
            Emu(slide_h.clamp(914_400, 51_206_400)),
        )?;
        if options.isolated_fonts {
            sess.set_isolated_fonts(true);
        }
        if let Some(ref db) = options.shared_font_db {
            sess.set_shared_font_db(Arc::clone(db));
        }

        // Ingest core metadata from meta.xml if present.
        if let Ok(meta_xml) = odp.get_part_str("meta.xml") {
            if let Ok(meta_doc) = parse_xml(&*meta_xml) {
                if let Some(meta) = meta_doc.root.find_child("meta") {
                    let mut cp = CoreProperties::default();
                    let text_of = |tag: &str| -> String {
                        meta.find_child(tag)
                            .map(|e| e.text_content())
                            .unwrap_or_default()
                    };
                    cp.title = text_of("title");
                    cp.subject = text_of("subject");
                    cp.creator = text_of("creator");
                    cp.description = text_of("description");
                    cp.keywords = text_of("keyword");
                    let _ = sess.set_core_properties(&cp);
                }
            }
        }

        let mut text_budget = 0usize;
        let mut page_name_to_idx: BTreeMap<String, usize> = BTreeMap::new();

        for (idx, page_el) in pages.iter().enumerate() {
            let s_idx = if idx == 0 { 0 } else { sess.add_slide(1)? };
            if let Some(pname) = page_el.attr("name") {
                page_name_to_idx.insert(pname.to_string(), s_idx);
            }

            // Drawing page properties (page style overrides master page drawing style).
            let master_dp = page_el
                .attr("master-page-name")
                .and_then(|mn| styles.masters.get(mn))
                .and_then(|m| m.drawing_page_style.as_deref())
                .map(|sn| styles.resolve_page(Some(sn)))
                .unwrap_or_default();
            let page_dp = styles.resolve_page(page_el.attr("style-name"));

            let bg_fill_kind = page_dp
                .fill_kind
                .as_deref()
                .or(master_dp.fill_kind.as_deref());
            match bg_fill_kind {
                Some("solid") => {
                    if let Some(c) = page_dp.fill_color.or(master_dp.fill_color) {
                        let _ = sess.set_slide_background_rgb(s_idx, c);
                    }
                }
                Some("gradient") => {
                    if let Some(g) = page_dp
                        .fill_gradient
                        .as_deref()
                        .or(master_dp.fill_gradient.as_deref())
                        .and_then(|gn| styles.gradients.get(gn))
                    {
                        let _ = sess.set_slide_background_linear_gradient(
                            s_idx,
                            g.angle_deg,
                            &[(0, g.start_color), (100_000, g.end_color)],
                        );
                    }
                }
                _ => {}
            }

            if let Some(tr) = odf_transition_to_52(&page_dp) {
                let _ = sess.set_slide_transition_52(s_idx, &tr, None);
            }

            let start_id = sess.next_shape_id_on_slide(s_idx).unwrap_or(100);
            let mut ctx = SlideImportCtx {
                odp: &odp,
                styles: &styles,
                slide_index: s_idx,
                next_shape_id: start_id.max(100),
                shape_count: 0,
                text_budget: &mut text_budget,
                xml_shapes: Vec::new(),
                odf_id_to_shape_id: HashMap::new(),
            };

            let mut notes_text = String::new();
            let mut anim_nodes: Vec<&XmlElement> = Vec::new();
            for child in page_el.child_elements() {
                match child.local_name() {
                    "notes" => {
                        collect_plain_text(child, &mut notes_text, ctx.text_budget)?;
                    }
                    "par" | "seq" => {
                        anim_nodes.push(child);
                    }
                    _ => {
                        import_odp_draw_element(
                            &mut sess,
                            &mut ctx,
                            child,
                            Transform2dSimple::default(),
                            0,
                        )?;
                    }
                }
            }

            let mut anim_targets = Vec::new();
            for an in anim_nodes {
                collect_anim_targets(an, &ctx.odf_id_to_shape_id, &mut anim_targets, 0);
            }

            // Inject compiled shapes, hidden flag, and animations into slide XML atomically.
            if !ctx.xml_shapes.is_empty() || page_dp.hidden || !anim_targets.is_empty() {
                sess.flush_dirty_slide_docs();
                let slide_path = sess.slide_paths[s_idx].clone();
                let xml_str = sess.package.get_part_str(&slide_path)?.into_owned();
                let mut slide_doc = parse_xml(&xml_str)?;
                if page_dp.hidden {
                    slide_doc.root.set_attr("show", "0");
                }
                if let Some(sp_tree) = slide_doc
                    .root
                    .find_child_mut("cSld")
                    .and_then(|c| c.find_child_mut("spTree"))
                {
                    for sp in ctx.xml_shapes {
                        sp_tree.children.push(XmlNode::Element(sp));
                    }
                }
                if !anim_targets.is_empty() {
                    slide_doc
                        .root
                        .children
                        .push(XmlNode::Element(build_ooxml_timing_element(&anim_targets)));
                }
                canonicalize_ooxml_element(&mut slide_doc.root);
                let mut tx = PartTransaction::new();
                tx.write_part(
                    &sess.package,
                    &slide_path,
                    serialize_xml(&slide_doc).into_bytes(),
                );
                let _ = tx.finish(&mut sess.package);
                sess.slide_cache.borrow_mut().remove(&s_idx);
                sess.live_slide_docs.borrow_mut().remove(&s_idx);
                sess.dirty_slide_xml.borrow_mut().remove(&s_idx);
            }

            if !notes_text.trim().is_empty() {
                let _ = sess.set_notes_slide_text(s_idx, notes_text.trim());
            }
        }

        // Map named `<presentation:settings><presentation:show presentation:name="..." presentation:pages="..."/>`
        // to presentation sections where pages do not overlap.
        if let Some(settings) = pres_el.find_child("settings") {
            let mut claimed: Vec<usize> = Vec::new();
            for show in settings.child_elements() {
                if show.local_name() != "show" {
                    continue;
                }
                let Some(sec_name) = show.attr("name").filter(|s| !s.trim().is_empty()) else {
                    continue;
                };
                let Some(pages_attr) = show.attr("pages") else {
                    continue;
                };
                let mut indices = Vec::new();
                for p in pages_attr.split(',').map(str::trim) {
                    if let Some(&idx) = page_name_to_idx.get(p) {
                        if !claimed.contains(&idx) && !indices.contains(&idx) {
                            indices.push(idx);
                        }
                    }
                }
                if !indices.is_empty() {
                    claimed.extend_from_slice(&indices);
                    let _ = sess.add_section(sec_name, &indices);
                }
            }
        }

        Ok(sess)
    }
}
