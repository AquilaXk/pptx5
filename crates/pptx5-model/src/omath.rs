//! Phase 5 Clean-Room Office MathML (`m:oMath`, `m:oMathPara`, `a14:m`) AST Parser,
//! Compact Formula Expression Builder, and Lossless OOXML Serializer.

use crate::{RgbColor, RunStylePatch, ThemePalette};
use pptx5_xml::{XmlElement, XmlNode};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum MathNode {
    Run {
        text: String,
        plain_upright: bool,
        bold: bool,
        color: Option<RgbColor>,
        size_hundredths_pt: Option<u32>,
    },
    Fraction {
        num: Vec<MathNode>,
        den: Vec<MathNode>,
        no_bar: bool,
    },
    Radical {
        degree: Option<Vec<MathNode>>,
        radicand: Vec<MathNode>,
    },
    Script {
        base: Vec<MathNode>,
        sub: Option<Vec<MathNode>>,
        sup: Option<Vec<MathNode>>,
    },
    PreScript {
        sub: Option<Vec<MathNode>>,
        sup: Option<Vec<MathNode>>,
        base: Vec<MathNode>,
    },
    Nary {
        chr: char,
        sub: Option<Vec<MathNode>>,
        sup: Option<Vec<MathNode>>,
        body: Vec<MathNode>,
        under_over: bool,
    },
    Delimiter {
        beg_chr: char,
        end_chr: char,
        sep_chr: char,
        items: Vec<Vec<MathNode>>,
    },
    Matrix {
        rows: Vec<Vec<Vec<MathNode>>>,
    },
    EqArray {
        rows: Vec<Vec<MathNode>>,
    },
    Accent {
        chr: char,
        base: Vec<MathNode>,
        is_overbar: bool,
    },
    UnderOver {
        base: Vec<MathNode>,
        under: Option<Vec<MathNode>>,
        over: Option<Vec<MathNode>>,
    },
    GroupChar {
        chr: char,
        pos_top: bool,
        base: Vec<MathNode>,
    },
    BorderBox {
        base: Vec<MathNode>,
        strike_bltr: bool,
        strike_tlbr: bool,
        strike_h: bool,
        strike_v: bool,
    },
    Phantom {
        base: Vec<MathNode>,
        show: bool,
        zero_wid: bool,
        zero_asc: bool,
        zero_desc: bool,
    },
}

fn attr_math_val<'a>(el: &'a XmlElement) -> Option<&'a str> {
    el.attr("m:val").or_else(|| el.attr("val"))
}

#[inline]
fn parse_math_children_bounded_step(
    next_depth: usize,
    container: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Vec<MathNode> {
    parse_math_children_bounded(container, theme, color_map, next_depth)
}
pub const MAX_OMATH_DEPTH: usize = 64;

fn parse_math_children(
    container: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Vec<MathNode> {
    parse_math_children_bounded(container, theme, color_map, 0)
}

fn parse_math_children_bounded(
    container: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
    depth: usize,
) -> Vec<MathNode> {
    if depth >= MAX_OMATH_DEPTH {
        return Vec::new();
    }
    let mut out = Vec::new();
    for ch in container.effective_children() {
        match ch.local_name() {
            "m" if ch.find_child("mr").is_some() => {
                let mut rows = Vec::new();
                for mr in ch.child_elements().filter(|e| e.local_name() == "mr") {
                    let row_cells: Vec<Vec<MathNode>> = mr
                        .child_elements()
                        .filter(|e| e.local_name() == "e")
                        .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                        .collect();
                    if !row_cells.is_empty() {
                        rows.push(row_cells);
                    }
                }
                out.push(MathNode::Matrix { rows });
            }
            "m" | "oMathPara" | "oMath" | "e" | "box" => {
                out.extend(parse_math_children_bounded_step(
                    depth + 1,
                    ch,
                    theme,
                    color_map,
                ));
            }
            "r" => {
                let mut plain_upright = false;
                let mut bold = false;
                if let Some(mrpr) = ch.child_elements().find(|e| {
                    e.name.starts_with("m:") && e.local_name() == "rPr"
                        || (e.local_name() == "rPr" && e.find_child("sty").is_some())
                        || (e.local_name() == "rPr" && e.find_child("nor").is_some())
                }) {
                    if mrpr.find_child("nor").is_some() {
                        plain_upright = true;
                    }
                    if let Some(sty) = mrpr.find_child("sty").and_then(attr_math_val) {
                        match sty {
                            "p" => plain_upright = true,
                            "b" => {
                                plain_upright = true;
                                bold = true;
                            }
                            "bi" => {
                                plain_upright = false;
                                bold = true;
                            }
                            _ => {}
                        }
                    }
                }

                let mut color = None;
                let mut size_hundredths_pt = None;
                for sub in ch.child_elements() {
                    if sub.local_name() == "rPr"
                        && sub.find_child("sty").is_none()
                        && sub.find_child("nor").is_none()
                    {
                        let patch = RunStylePatch::from_rpr_xml(sub, theme, color_map);
                        if patch.mask.has(crate::RunPropMask::FONT_SIZE) {
                            size_hundredths_pt = Some(patch.font_size_hundredths_pt);
                        }
                        if patch.mask.has(crate::RunPropMask::BOLD) && patch.bold {
                            bold = true;
                        }
                        if patch.color.is_some() {
                            color = patch.color;
                        }
                    }
                }

                let text = ch
                    .find_child("t")
                    .map(|t| t.text_content())
                    .unwrap_or_default();
                if !text.is_empty() {
                    out.push(MathNode::Run {
                        text,
                        plain_upright,
                        bold,
                        color,
                        size_hundredths_pt,
                    });
                }
            }
            "f" => {
                let no_bar = ch
                    .find_child("fPr")
                    .and_then(|fp| fp.find_child("type"))
                    .and_then(attr_math_val)
                    .map_or(false, |v| v == "noBar");
                let num = ch
                    .find_child("num")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .unwrap_or_default();
                let den = ch
                    .find_child("den")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .unwrap_or_default();
                out.push(MathNode::Fraction { num, den, no_bar });
            }
            "rad" => {
                let deg_hidden = ch
                    .find_child("radPr")
                    .and_then(|rp| rp.find_child("degHide"))
                    .and_then(attr_math_val)
                    .map_or(false, |v| v == "1" || v == "on" || v == "true");
                let degree = if deg_hidden {
                    None
                } else {
                    ch.find_child("deg")
                        .map(|d| parse_math_children_bounded_step(depth + 1, d, theme, color_map))
                        .filter(|v| !v.is_empty())
                };
                let radicand = ch
                    .find_child("e")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .unwrap_or_default();
                out.push(MathNode::Radical { degree, radicand });
            }
            "sSup" => {
                let base = ch
                    .find_child("e")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .unwrap_or_default();
                let sup = ch
                    .find_child("sup")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .filter(|v| !v.is_empty());
                out.push(MathNode::Script {
                    base,
                    sub: None,
                    sup,
                });
            }
            "sSub" => {
                let base = ch
                    .find_child("e")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .unwrap_or_default();
                let sub = ch
                    .find_child("sub")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .filter(|v| !v.is_empty());
                out.push(MathNode::Script {
                    base,
                    sub,
                    sup: None,
                });
            }
            "sSubSup" => {
                let base = ch
                    .find_child("e")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .unwrap_or_default();
                let sub = ch
                    .find_child("sub")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .filter(|v| !v.is_empty());
                let sup = ch
                    .find_child("sup")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .filter(|v| !v.is_empty());
                out.push(MathNode::Script { base, sub, sup });
            }
            "sPre" => {
                let base = ch
                    .find_child("e")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .unwrap_or_default();
                let sub = ch
                    .find_child("sub")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .filter(|v| !v.is_empty());
                let sup = ch
                    .find_child("sup")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .filter(|v| !v.is_empty());
                out.push(MathNode::PreScript { sub, sup, base });
            }
            "nary" => {
                let mut chr = '\u{222B}';
                let mut under_over = false;
                if let Some(npr) = ch.find_child("naryPr") {
                    if let Some(c_str) = npr.find_child("chr").and_then(attr_math_val) {
                        if let Some(first) = c_str.chars().next() {
                            chr = first;
                        }
                    }
                    if let Some(lim_loc) = npr.find_child("limLoc").and_then(attr_math_val) {
                        under_over = lim_loc == "undOvr";
                    } else if matches!(chr, '\u{2211}' | '\u{220F}' | '\u{22C2}' | '\u{22C3}') {
                        under_over = true;
                    }
                }
                let sub = ch
                    .find_child("sub")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .filter(|v| !v.is_empty());
                let sup = ch
                    .find_child("sup")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .filter(|v| !v.is_empty());
                let body = ch
                    .find_child("e")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .unwrap_or_default();
                out.push(MathNode::Nary {
                    chr,
                    sub,
                    sup,
                    body,
                    under_over,
                });
            }
            "d" => {
                let mut beg_chr = '(';
                let mut end_chr = ')';
                let mut sep_chr = '|';
                let mut explicit_sep = false;
                if let Some(dpr) = ch.find_child("dPr") {
                    if let Some(b_el) = dpr.find_child("begChr") {
                        beg_chr = attr_math_val(b_el)
                            .and_then(|s| s.chars().next())
                            .unwrap_or('\0');
                    }
                    if let Some(e_el) = dpr.find_child("endChr") {
                        end_chr = attr_math_val(e_el)
                            .and_then(|s| s.chars().next())
                            .unwrap_or('\0');
                    }
                    if let Some(s_el) = dpr.find_child("sepChr") {
                        sep_chr = attr_math_val(s_el)
                            .and_then(|s| s.chars().next())
                            .unwrap_or('\0');
                        explicit_sep = true;
                    }
                }
                let items: Vec<Vec<MathNode>> = ch
                    .child_elements()
                    .filter(|e| e.local_name() == "e")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .collect();
                if !explicit_sep {
                    sep_chr = if items.len() > 1 { ',' } else { '\0' };
                }
                out.push(MathNode::Delimiter {
                    beg_chr,
                    end_chr,
                    sep_chr,
                    items,
                });
            }
            "eqArr" => {
                let rows: Vec<Vec<MathNode>> = ch
                    .child_elements()
                    .filter(|e| e.local_name() == "e")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .collect();
                out.push(MathNode::EqArray { rows });
            }
            "acc" => {
                let chr = ch
                    .find_child("accPr")
                    .and_then(|ap| ap.find_child("chr"))
                    .and_then(attr_math_val)
                    .and_then(|s| s.chars().next())
                    .unwrap_or('^');
                let base = ch
                    .find_child("e")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .unwrap_or_default();
                out.push(MathNode::Accent {
                    chr,
                    base,
                    is_overbar: false,
                });
            }
            "bar" => {
                let pos_bot = ch
                    .find_child("barPr")
                    .and_then(|bp| bp.find_child("pos"))
                    .and_then(attr_math_val)
                    .map_or(false, |v| v == "bot");
                let base = ch
                    .find_child("e")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .unwrap_or_default();
                if pos_bot {
                    out.push(MathNode::GroupChar {
                        chr: '_',
                        pos_top: false,
                        base,
                    });
                } else {
                    out.push(MathNode::Accent {
                        chr: '\u{203E}',
                        base,
                        is_overbar: true,
                    });
                }
            }
            "groupChr" => {
                let gpr = ch.find_child("groupChrPr");
                let chr = gpr
                    .and_then(|gp| gp.find_child("chr"))
                    .and_then(attr_math_val)
                    .and_then(|s| s.chars().next())
                    .unwrap_or('\u{23DF}');
                let pos_top = gpr
                    .and_then(|gp| gp.find_child("pos"))
                    .and_then(attr_math_val)
                    .map_or(chr == '\u{23DE}', |v| v == "top");
                let base = ch
                    .find_child("e")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .unwrap_or_default();
                out.push(MathNode::GroupChar { chr, pos_top, base });
            }
            "borderBox" => {
                let bpr = ch.find_child("borderBoxPr");
                let flag_on = |tag: &str| -> bool {
                    bpr.and_then(|p| p.find_child(tag)).map_or(false, |el| {
                        attr_math_val(el).map_or(true, |v| v != "0" && v != "off" && v != "false")
                    })
                };
                let base = ch
                    .find_child("e")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .unwrap_or_default();
                out.push(MathNode::BorderBox {
                    base,
                    strike_bltr: flag_on("strikeBLTR"),
                    strike_tlbr: flag_on("strikeTLBR"),
                    strike_h: flag_on("strikeH"),
                    strike_v: flag_on("strikeV"),
                });
            }
            "phant" => {
                let ppr = ch.find_child("phantPr");
                let flag_on = |tag: &str| -> bool {
                    ppr.and_then(|p| p.find_child(tag)).map_or(false, |el| {
                        attr_math_val(el).map_or(true, |v| v != "0" && v != "off" && v != "false")
                    })
                };
                let base = ch
                    .find_child("e")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .unwrap_or_default();
                out.push(MathNode::Phantom {
                    base,
                    show: flag_on("show"),
                    zero_wid: flag_on("zeroWid"),
                    zero_asc: flag_on("zeroAsc"),
                    zero_desc: flag_on("zeroDesc"),
                });
            }
            "limLow" => {
                let base = ch
                    .find_child("e")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .unwrap_or_default();
                let under = ch
                    .find_child("lim")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .filter(|v| !v.is_empty());
                out.push(MathNode::UnderOver {
                    base,
                    under,
                    over: None,
                });
            }
            "limUpp" => {
                let base = ch
                    .find_child("e")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .unwrap_or_default();
                let over = ch
                    .find_child("lim")
                    .map(|e| parse_math_children_bounded_step(depth + 1, e, theme, color_map))
                    .filter(|v| !v.is_empty());
                out.push(MathNode::UnderOver {
                    base,
                    under: None,
                    over,
                });
            }
            "func" => {
                if let Some(fn_name) = ch.find_child("fName") {
                    let mut fn_nodes =
                        parse_math_children_bounded_step(depth + 1, fn_name, theme, color_map);
                    for n in &mut fn_nodes {
                        if let MathNode::Run {
                            ref mut plain_upright,
                            ..
                        } = n
                        {
                            *plain_upright = true;
                        }
                    }
                    out.extend(fn_nodes);
                }
                if let Some(arg_e) = ch.find_child("e") {
                    out.extend(parse_math_children(arg_e, theme, color_map));
                }
            }
            _ => {}
        }
    }
    out
}

pub fn parse_omath_element(
    el: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Vec<MathNode> {
    if el.local_name() == "m" && el.find_child("mr").is_some() {
        let mut rows = Vec::new();
        for mr in el.child_elements().filter(|e| e.local_name() == "mr") {
            let row_cells: Vec<Vec<MathNode>> = mr
                .child_elements()
                .filter(|e| e.local_name() == "e")
                .map(|e| parse_math_children(e, theme, color_map))
                .collect();
            if !row_cells.is_empty() {
                rows.push(row_cells);
            }
        }
        return vec![MathNode::Matrix { rows }];
    }
    parse_math_children(el, theme, color_map)
}

pub fn serialize_math_nodes_to_a14_xml(
    nodes: &[MathNode],
    size_hundredths_pt: u32,
    color: Option<RgbColor>,
) -> XmlElement {
    let mut a14_m = XmlElement::new("a14:m");
    a14_m.set_attr(
        "xmlns:a14",
        "http://schemas.microsoft.com/office/drawing/2010/main",
    );
    let mut para = XmlElement::new("m:oMathPara");
    para.set_attr(
        "xmlns:m",
        "http://schemas.openxmlformats.org/officeDocument/2006/math",
    );
    let mut omath = XmlElement::new("m:oMath");
    append_serialized_nodes(&mut omath, nodes, size_hundredths_pt, color);
    para.children.push(XmlNode::Element(omath));
    a14_m.children.push(XmlNode::Element(para));
    a14_m
}

fn build_math_rpr(sz: u32, bold: bool, color: Option<RgbColor>) -> XmlElement {
    let mut arpr = XmlElement::new("a:rPr");
    arpr.set_attr("sz", sz.to_string());
    if bold {
        arpr.set_attr("b", "1");
    }
    if let Some(c) = color {
        let mut sf = XmlElement::new("a:solidFill");
        let mut srgb = XmlElement::new("a:srgbClr");
        srgb.set_attr("val", c.to_hex_upper());
        sf.children.push(XmlNode::Element(srgb));
        arpr.children.push(XmlNode::Element(sf));
    }
    arpr
}

fn wrap_math_box(tag: &str, children: &[MathNode], sz: u32, color: Option<RgbColor>) -> XmlElement {
    let mut el = XmlElement::new(tag);
    append_serialized_nodes(&mut el, children, sz, color);
    el
}

fn append_serialized_nodes(
    parent: &mut XmlElement,
    nodes: &[MathNode],
    default_sz: u32,
    default_color: Option<RgbColor>,
) {
    for node in nodes {
        match node {
            MathNode::Run {
                text,
                plain_upright,
                bold,
                color,
                size_hundredths_pt,
            } => {
                let mut r = XmlElement::new("m:r");
                if *plain_upright || *bold {
                    let mut mrpr = XmlElement::new("m:rPr");
                    let mut sty = XmlElement::new("m:sty");
                    let val = match (*plain_upright, *bold) {
                        (true, true) => "b",
                        (true, false) => "p",
                        (false, true) => "bi",
                        (false, false) => "i",
                    };
                    sty.set_attr("m:val", val);
                    mrpr.children.push(XmlNode::Element(sty));
                    r.children.push(XmlNode::Element(mrpr));
                }
                r.children.push(XmlNode::Element(build_math_rpr(
                    size_hundredths_pt.unwrap_or(default_sz),
                    *bold,
                    color.or(default_color),
                )));
                let mut t = XmlElement::new("m:t");
                t.children.push(XmlNode::Text(text.clone()));
                r.children.push(XmlNode::Element(t));
                parent.children.push(XmlNode::Element(r));
            }
            MathNode::Fraction { num, den, no_bar } => {
                let mut f = XmlElement::new("m:f");
                if *no_bar {
                    let mut fpr = XmlElement::new("m:fPr");
                    let mut ty = XmlElement::new("m:type");
                    ty.set_attr("m:val", "noBar");
                    fpr.children.push(XmlNode::Element(ty));
                    f.children.push(XmlNode::Element(fpr));
                }
                f.children.push(XmlNode::Element(wrap_math_box(
                    "m:num",
                    num,
                    default_sz,
                    default_color,
                )));
                f.children.push(XmlNode::Element(wrap_math_box(
                    "m:den",
                    den,
                    default_sz,
                    default_color,
                )));
                parent.children.push(XmlNode::Element(f));
            }
            MathNode::Radical { degree, radicand } => {
                let mut rad = XmlElement::new("m:rad");
                let mut rpr = XmlElement::new("m:radPr");
                if degree.is_none() {
                    let mut dh = XmlElement::new("m:degHide");
                    dh.set_attr("m:val", "1");
                    rpr.children.push(XmlNode::Element(dh));
                }
                rad.children.push(XmlNode::Element(rpr));
                let deg_el = match degree {
                    Some(d) => wrap_math_box("m:deg", d, default_sz, default_color),
                    None => XmlElement::new("m:deg"),
                };
                rad.children.push(XmlNode::Element(deg_el));
                rad.children.push(XmlNode::Element(wrap_math_box(
                    "m:e",
                    radicand,
                    default_sz,
                    default_color,
                )));
                parent.children.push(XmlNode::Element(rad));
            }
            MathNode::Script { base, sub, sup } => {
                let tag = match (sub.is_some(), sup.is_some()) {
                    (true, true) => "m:sSubSup",
                    (true, false) => "m:sSub",
                    _ => "m:sSup",
                };
                let mut sc = XmlElement::new(tag);
                sc.children.push(XmlNode::Element(wrap_math_box(
                    "m:e",
                    base,
                    default_sz,
                    default_color,
                )));
                if let Some(ref sb) = sub {
                    sc.children.push(XmlNode::Element(wrap_math_box(
                        "m:sub",
                        sb,
                        default_sz,
                        default_color,
                    )));
                }
                if let Some(ref sp) = sup {
                    sc.children.push(XmlNode::Element(wrap_math_box(
                        "m:sup",
                        sp,
                        default_sz,
                        default_color,
                    )));
                }
                parent.children.push(XmlNode::Element(sc));
            }
            MathNode::PreScript { sub, sup, base } => {
                let mut sp_el = XmlElement::new("m:sPre");
                sp_el.children.push(XmlNode::Element(wrap_math_box(
                    "m:sub",
                    sub.as_deref().unwrap_or(&[]),
                    default_sz,
                    default_color,
                )));
                sp_el.children.push(XmlNode::Element(wrap_math_box(
                    "m:sup",
                    sup.as_deref().unwrap_or(&[]),
                    default_sz,
                    default_color,
                )));
                sp_el.children.push(XmlNode::Element(wrap_math_box(
                    "m:e",
                    base,
                    default_sz,
                    default_color,
                )));
                parent.children.push(XmlNode::Element(sp_el));
            }
            MathNode::Nary {
                chr,
                sub,
                sup,
                body,
                under_over,
            } => {
                let mut nary = XmlElement::new("m:nary");
                let mut npr = XmlElement::new("m:naryPr");
                let mut c_el = XmlElement::new("m:chr");
                c_el.set_attr("m:val", chr.to_string());
                npr.children.push(XmlNode::Element(c_el));
                let mut ll = XmlElement::new("m:limLoc");
                ll.set_attr("m:val", if *under_over { "undOvr" } else { "subSup" });
                npr.children.push(XmlNode::Element(ll));
                nary.children.push(XmlNode::Element(npr));
                nary.children.push(XmlNode::Element(wrap_math_box(
                    "m:sub",
                    sub.as_deref().unwrap_or(&[]),
                    default_sz,
                    default_color,
                )));
                nary.children.push(XmlNode::Element(wrap_math_box(
                    "m:sup",
                    sup.as_deref().unwrap_or(&[]),
                    default_sz,
                    default_color,
                )));
                nary.children.push(XmlNode::Element(wrap_math_box(
                    "m:e",
                    body,
                    default_sz,
                    default_color,
                )));
                parent.children.push(XmlNode::Element(nary));
            }
            MathNode::Delimiter {
                beg_chr,
                end_chr,
                sep_chr,
                items,
            } => {
                let mut d = XmlElement::new("m:d");
                let mut dpr = XmlElement::new("m:dPr");
                let mut bc = XmlElement::new("m:begChr");
                bc.set_attr(
                    "m:val",
                    if *beg_chr == '\0' {
                        String::new()
                    } else {
                        beg_chr.to_string()
                    },
                );
                dpr.children.push(XmlNode::Element(bc));
                if *sep_chr != '\0' && items.len() > 1 {
                    let mut sc = XmlElement::new("m:sepChr");
                    sc.set_attr("m:val", sep_chr.to_string());
                    dpr.children.push(XmlNode::Element(sc));
                }
                let mut ec = XmlElement::new("m:endChr");
                ec.set_attr(
                    "m:val",
                    if *end_chr == '\0' {
                        String::new()
                    } else {
                        end_chr.to_string()
                    },
                );
                dpr.children.push(XmlNode::Element(ec));
                d.children.push(XmlNode::Element(dpr));
                for item in items {
                    d.children.push(XmlNode::Element(wrap_math_box(
                        "m:e",
                        item,
                        default_sz,
                        default_color,
                    )));
                }
                parent.children.push(XmlNode::Element(d));
            }
            MathNode::Matrix { rows } => {
                let mut m = XmlElement::new("m:m");
                for row in rows {
                    let mut mr = XmlElement::new("m:mr");
                    for cell in row {
                        mr.children.push(XmlNode::Element(wrap_math_box(
                            "m:e",
                            cell,
                            default_sz,
                            default_color,
                        )));
                    }
                    m.children.push(XmlNode::Element(mr));
                }
                parent.children.push(XmlNode::Element(m));
            }
            MathNode::EqArray { rows } => {
                let mut eq = XmlElement::new("m:eqArr");
                for row in rows {
                    eq.children.push(XmlNode::Element(wrap_math_box(
                        "m:e",
                        row,
                        default_sz,
                        default_color,
                    )));
                }
                parent.children.push(XmlNode::Element(eq));
            }
            MathNode::Accent {
                chr,
                base,
                is_overbar,
            } => {
                if *is_overbar {
                    let mut bar = XmlElement::new("m:bar");
                    bar.children.push(XmlNode::Element(wrap_math_box(
                        "m:e",
                        base,
                        default_sz,
                        default_color,
                    )));
                    parent.children.push(XmlNode::Element(bar));
                } else {
                    let mut acc = XmlElement::new("m:acc");
                    let mut apr = XmlElement::new("m:accPr");
                    let mut c = XmlElement::new("m:chr");
                    c.set_attr("m:val", chr.to_string());
                    apr.children.push(XmlNode::Element(c));
                    acc.children.push(XmlNode::Element(apr));
                    acc.children.push(XmlNode::Element(wrap_math_box(
                        "m:e",
                        base,
                        default_sz,
                        default_color,
                    )));
                    parent.children.push(XmlNode::Element(acc));
                }
            }
            MathNode::UnderOver { base, under, over } => {
                if let Some(ref u) = under {
                    let mut ll = XmlElement::new("m:limLow");
                    ll.children.push(XmlNode::Element(wrap_math_box(
                        "m:e",
                        base,
                        default_sz,
                        default_color,
                    )));
                    ll.children.push(XmlNode::Element(wrap_math_box(
                        "m:lim",
                        u,
                        default_sz,
                        default_color,
                    )));
                    parent.children.push(XmlNode::Element(ll));
                } else if let Some(ref o) = over {
                    let mut lu = XmlElement::new("m:limUpp");
                    lu.children.push(XmlNode::Element(wrap_math_box(
                        "m:e",
                        base,
                        default_sz,
                        default_color,
                    )));
                    lu.children.push(XmlNode::Element(wrap_math_box(
                        "m:lim",
                        o,
                        default_sz,
                        default_color,
                    )));
                    parent.children.push(XmlNode::Element(lu));
                } else {
                    append_serialized_nodes(parent, base, default_sz, default_color);
                }
            }
            MathNode::GroupChar { chr, pos_top, base } => {
                let mut gc = XmlElement::new("m:groupChr");
                let mut gpr = XmlElement::new("m:groupChrPr");
                let mut ce = XmlElement::new("m:chr");
                ce.set_attr("m:val", chr.to_string());
                let mut pe = XmlElement::new("m:pos");
                pe.set_attr("m:val", if *pos_top { "top" } else { "bot" });
                gpr.children.push(XmlNode::Element(ce));
                gpr.children.push(XmlNode::Element(pe));
                gc.children.push(XmlNode::Element(gpr));
                gc.children.push(XmlNode::Element(wrap_math_box(
                    "m:e",
                    base,
                    default_sz,
                    default_color,
                )));
                parent.children.push(XmlNode::Element(gc));
            }
            MathNode::BorderBox {
                base,
                strike_bltr,
                strike_tlbr,
                strike_h,
                strike_v,
            } => {
                let mut bb = XmlElement::new("m:borderBox");
                let mut bpr = XmlElement::new("m:borderBoxPr");
                for (on, tag) in [
                    (*strike_h, "m:strikeH"),
                    (*strike_v, "m:strikeV"),
                    (*strike_bltr, "m:strikeBLTR"),
                    (*strike_tlbr, "m:strikeTLBR"),
                ] {
                    if on {
                        let mut f = XmlElement::new(tag);
                        f.set_attr("m:val", "1");
                        bpr.children.push(XmlNode::Element(f));
                    }
                }
                if !bpr.children.is_empty() {
                    bb.children.push(XmlNode::Element(bpr));
                }
                bb.children.push(XmlNode::Element(wrap_math_box(
                    "m:e",
                    base,
                    default_sz,
                    default_color,
                )));
                parent.children.push(XmlNode::Element(bb));
            }
            MathNode::Phantom {
                base,
                show,
                zero_wid,
                zero_asc,
                zero_desc,
            } => {
                let mut ph = XmlElement::new("m:phant");
                let mut ppr = XmlElement::new("m:phantPr");
                for (on, tag) in [
                    (*show, "m:show"),
                    (*zero_wid, "m:zeroWid"),
                    (*zero_asc, "m:zeroAsc"),
                    (*zero_desc, "m:zeroDesc"),
                ] {
                    if on {
                        let mut f = XmlElement::new(tag);
                        f.set_attr("m:val", "1");
                        ppr.children.push(XmlNode::Element(f));
                    }
                }
                ph.children.push(XmlNode::Element(ppr));
                ph.children.push(XmlNode::Element(wrap_math_box(
                    "m:e",
                    base,
                    default_sz,
                    default_color,
                )));
                parent.children.push(XmlNode::Element(ph));
            }
        }
    }
}
