//! Full-Stack Clean-Room ECMA-376 PowerPoint (`.pptx`) DOM Authoring SDK:
//! Blank Presentation Bootstrap, `define_slide_master`, Slide Lifecycle (`add`/`delete`/`duplicate`/`reorder`),
//! `FreeformBuilder`, `ConnectorBuilder`, FIPS 180-4 SHA-1 Deduplicated Pictures & Dual `asvg:svgBlip`,
//! Video/Audio Media Poster Insertion, `CoreProperties`, `notesSlides`, `ppaction://hlinksldjump`,
//! and Automatic Multi-Slide Table Pagination (`paginate_table_to_slides`).

use crate::{
    append_slide_relationship, decode_image_rgba, encode_png_rgba, find_shape_recursive_mut,
    read_rels_map, ArrowEndKind, DashPreset, EditCommand, Emu, EngineError, PartTransaction,
    PresentationSession, PresetId, RgbColor, StrokeStyle, TableCellSpec, TableFlags, TableSpec,
    TextAlign, UndoEntry,
};
use pptx5_opc::{rels_path_for, ArchiveLimits, OpcPackage};
use pptx5_xml::{
    canonicalize_ooxml_element, parse_xml, serialize_xml, XmlDocument, XmlElement, XmlNode,
};
use std::collections::BTreeMap;

pub fn sha1_digest_20(data: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x6745_2301;
    let mut h1: u32 = 0xEFCD_AB89;
    let mut h2: u32 = 0x98BA_DCFE;
    let mut h3: u32 = 0x1032_5476;
    let mut h4: u32 = 0xC3D2_E1F0;

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }

        let mut a = h0;
        let mut b = h1;
        let mut c = h2;
        let mut d = h3;
        let mut e = h4;

        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = if i < 20 {
                ((b & c) | ((!b) & d), 0x5A82_7999u32)
            } else if i < 40 {
                (b ^ c ^ d, 0x6ED9_EBA1u32)
            } else if i < 60 {
                ((b & c) | (b & d) | (c & d), 0x8F1B_BCDCu32)
            } else {
                (b ^ c ^ d, 0xCA62_C1D6u32)
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }

        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    let mut out = [0u8; 20];
    out[0..4].copy_from_slice(&h0.to_be_bytes());
    out[4..8].copy_from_slice(&h1.to_be_bytes());
    out[8..12].copy_from_slice(&h2.to_be_bytes());
    out[12..16].copy_from_slice(&h3.to_be_bytes());
    out[16..20].copy_from_slice(&h4.to_be_bytes());
    out
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CoreProperties {
    pub title: String,
    pub subject: String,
    pub creator: String,
    pub keywords: String,
    pub description: String,
    pub last_modified_by: String,
    pub revision: String,
}

#[derive(Debug, Clone)]
pub struct MasterFixedShapeSpec {
    pub preset: PresetId,
    pub x: Emu,
    pub y: Emu,
    pub cx: Emu,
    pub cy: Emu,
    pub fill: Option<RgbColor>,
    pub text: Option<String>,
    pub text_color: Option<RgbColor>,
    pub font_size_hundredths_pt: u32,
}

#[derive(Debug, Clone)]
pub struct SlideMasterSpec {
    pub name: String,
    pub background: Option<RgbColor>,
    pub fixed_shapes: Vec<MasterFixedShapeSpec>,
}

impl SlideMasterSpec {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            background: None,
            fixed_shapes: Vec::new(),
        }
    }

    pub fn background_rgb(mut self, color: RgbColor) -> Self {
        self.background = Some(color);
        self
    }

    pub fn add_banner_rect(
        mut self,
        x: Emu,
        y: Emu,
        cx: Emu,
        cy: Emu,
        fill: RgbColor,
        text: Option<String>,
        text_color: RgbColor,
    ) -> Self {
        self.fixed_shapes.push(MasterFixedShapeSpec {
            preset: PresetId::RECT,
            x,
            y,
            cx,
            cy,
            fill: Some(fill),
            text,
            text_color: Some(text_color),
            font_size_hundredths_pt: 1400,
        });
        self
    }
}

#[derive(Debug, Clone)]
enum FreeformVerb {
    MoveTo(i64, i64),
    LineTo(i64, i64),
    QuadTo(i64, i64, i64, i64),
    CubicTo(i64, i64, i64, i64, i64, i64),
    Close,
}

#[derive(Debug, Clone)]
pub struct FreeformBuilder {
    name: String,
    origin_x: Emu,
    origin_y: Emu,
    width: Emu,
    height: Emu,
    verbs: Vec<FreeformVerb>,
    fill: Option<RgbColor>,
    stroke: Option<StrokeStyle>,
    text: Option<String>,
}

impl FreeformBuilder {
    pub fn new(origin_x: Emu, origin_y: Emu, width: Emu, height: Emu) -> Self {
        Self {
            name: "Freeform".to_string(),
            origin_x,
            origin_y,
            width: Emu(width.0.max(1)),
            height: Emu(height.0.max(1)),
            verbs: Vec::new(),
            fill: None,
            stroke: Some(StrokeStyle::default()),
            text: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn move_to(mut self, lx: i64, ly: i64) -> Self {
        self.verbs.push(FreeformVerb::MoveTo(lx, ly));
        self
    }

    pub fn line_to(mut self, lx: i64, ly: i64) -> Self {
        self.verbs.push(FreeformVerb::LineTo(lx, ly));
        self
    }

    pub fn quad_to(mut self, qx: i64, qy: i64, x: i64, y: i64) -> Self {
        self.verbs.push(FreeformVerb::QuadTo(qx, qy, x, y));
        self
    }

    pub fn cubic_to(mut self, x1: i64, y1: i64, x2: i64, y2: i64, x: i64, y: i64) -> Self {
        self.verbs.push(FreeformVerb::CubicTo(x1, y1, x2, y2, x, y));
        self
    }

    pub fn close(mut self) -> Self {
        self.verbs.push(FreeformVerb::Close);
        self
    }

    pub fn fill_rgb(mut self, color: RgbColor) -> Self {
        self.fill = Some(color);
        self
    }

    pub fn stroke(mut self, stroke: Option<StrokeStyle>) -> Self {
        self.stroke = stroke;
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn add_to_session(
        &self,
        session: &mut PresentationSession,
        slide_index: usize,
    ) -> Result<u32, EngineError> {
        let shape_id = session.next_shape_id_on_slide(slide_index)?;
        let sp = self.build_xml(shape_id);
        session.insert_raw_shape_element(slide_index, sp)?;
        Ok(shape_id)
    }

    fn build_xml(&self, shape_id: u32) -> XmlElement {
        let mut sp = XmlElement::new("p:sp");
        let mut nv = XmlElement::new("p:nvSpPr");
        let mut cnv = XmlElement::new("p:cNvPr");
        cnv.set_attr("id", shape_id.to_string());
        cnv.set_attr("name", self.name.clone());
        nv.children.push(XmlNode::Element(cnv));
        nv.children
            .push(XmlNode::Element(XmlElement::new("p:cNvSpPr")));
        nv.children
            .push(XmlNode::Element(XmlElement::new("p:nvPr")));
        sp.children.push(XmlNode::Element(nv));

        let mut sp_pr = XmlElement::new("p:spPr");
        sp_pr.children.push(XmlNode::Element(build_xfrm_xml(
            "a:xfrm",
            self.origin_x,
            self.origin_y,
            self.width,
            self.height,
            false,
            false,
        )));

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

        let mut path_lst = XmlElement::new("a:pathLst");
        let mut path = XmlElement::new("a:path");
        path.set_attr("w", self.width.0.to_string());
        path.set_attr("h", self.height.0.to_string());
        for v in &self.verbs {
            match *v {
                FreeformVerb::MoveTo(x, y) => {
                    let mut m = XmlElement::new("a:moveTo");
                    m.children.push(XmlNode::Element(build_pt_xml(x, y)));
                    path.children.push(XmlNode::Element(m));
                }
                FreeformVerb::LineTo(x, y) => {
                    let mut l = XmlElement::new("a:lnTo");
                    l.children.push(XmlNode::Element(build_pt_xml(x, y)));
                    path.children.push(XmlNode::Element(l));
                }
                FreeformVerb::QuadTo(qx, qy, x, y) => {
                    let mut q = XmlElement::new("a:quadBezTo");
                    q.children.push(XmlNode::Element(build_pt_xml(qx, qy)));
                    q.children.push(XmlNode::Element(build_pt_xml(x, y)));
                    path.children.push(XmlNode::Element(q));
                }
                FreeformVerb::CubicTo(x1, y1, x2, y2, x, y) => {
                    let mut cb = XmlElement::new("a:cubicBezTo");
                    cb.children.push(XmlNode::Element(build_pt_xml(x1, y1)));
                    cb.children.push(XmlNode::Element(build_pt_xml(x2, y2)));
                    cb.children.push(XmlNode::Element(build_pt_xml(x, y)));
                    path.children.push(XmlNode::Element(cb));
                }
                FreeformVerb::Close => {
                    path.children
                        .push(XmlNode::Element(XmlElement::new("a:close")));
                }
            }
        }
        path_lst.children.push(XmlNode::Element(path));
        cust.children.push(XmlNode::Element(path_lst));
        sp_pr.children.push(XmlNode::Element(cust));

        match self.fill {
            Some(c) => sp_pr
                .children
                .push(XmlNode::Element(build_solid_fill_xml(c))),
            None => sp_pr
                .children
                .push(XmlNode::Element(XmlElement::new("a:noFill"))),
        }
        if let Some(ref st) = self.stroke {
            sp_pr.children.push(XmlNode::Element(build_ln_xml(st)));
        }
        sp.children.push(XmlNode::Element(sp_pr));

        if let Some(ref txt) = self.text {
            sp.children
                .push(XmlNode::Element(build_simple_tx_body_xml(txt, None, 1800)));
        }
        canonicalize_ooxml_element(&mut sp);
        sp
    }
}

#[derive(Debug, Clone)]
pub struct ConnectorBuilder {
    name: String,
    preset: PresetId,
    x0: Emu,
    y0: Emu,
    x1: Emu,
    y1: Emu,
    start_cxn: Option<(u32, u32)>,
    end_cxn: Option<(u32, u32)>,
    stroke: StrokeStyle,
}

impl ConnectorBuilder {
    pub fn new(preset: PresetId, x0: Emu, y0: Emu, x1: Emu, y1: Emu) -> Self {
        Self {
            name: "Connector".to_string(),
            preset,
            x0,
            y0,
            x1,
            y1,
            start_cxn: None,
            end_cxn: None,
            stroke: StrokeStyle {
                color: RgbColor {
                    r: 68,
                    g: 114,
                    b: 196,
                },
                alpha: 255,
                width: Emu(19_050),
                dash: DashPreset::Solid,
                head_end: ArrowEndKind::None,
                tail_end: ArrowEndKind::Triangle,
            },
        }
    }

    pub fn connect_start(mut self, shape_id: u32, site_idx: u32) -> Self {
        self.start_cxn = Some((shape_id, site_idx));
        self
    }

    pub fn connect_end(mut self, shape_id: u32, site_idx: u32) -> Self {
        self.end_cxn = Some((shape_id, site_idx));
        self
    }

    pub fn stroke(mut self, stroke: StrokeStyle) -> Self {
        self.stroke = stroke;
        self
    }

    pub fn arrows(mut self, head: ArrowEndKind, tail: ArrowEndKind) -> Self {
        self.stroke.head_end = head;
        self.stroke.tail_end = tail;
        self
    }

    pub fn add_to_session(
        &self,
        session: &mut PresentationSession,
        slide_index: usize,
    ) -> Result<u32, EngineError> {
        let shape_id = session.next_shape_id_on_slide(slide_index)?;
        let cxn = self.build_xml(shape_id);
        session.insert_raw_shape_element(slide_index, cxn)?;
        Ok(shape_id)
    }

    fn build_xml(&self, shape_id: u32) -> XmlElement {
        let mut cxn = XmlElement::new("p:cxnSp");
        let mut nv = XmlElement::new("p:nvCxnSpPr");
        let mut cnv = XmlElement::new("p:cNvPr");
        cnv.set_attr("id", shape_id.to_string());
        cnv.set_attr("name", self.name.clone());
        nv.children.push(XmlNode::Element(cnv));

        let mut cnv_cxn = XmlElement::new("p:cNvCxnSpPr");
        if let Some((sid, idx)) = self.start_cxn {
            let mut st = XmlElement::new("a:stCxn");
            st.set_attr("id", sid.to_string());
            st.set_attr("idx", idx.to_string());
            cnv_cxn.children.push(XmlNode::Element(st));
        }
        if let Some((eid, idx)) = self.end_cxn {
            let mut en = XmlElement::new("a:endCxn");
            en.set_attr("id", eid.to_string());
            en.set_attr("idx", idx.to_string());
            cnv_cxn.children.push(XmlNode::Element(en));
        }
        nv.children.push(XmlNode::Element(cnv_cxn));
        nv.children
            .push(XmlNode::Element(XmlElement::new("p:nvPr")));
        cxn.children.push(XmlNode::Element(nv));

        let min_x = self.x0.0.min(self.x1.0);
        let min_y = self.y0.0.min(self.y1.0);
        let cx = (self.x1.0 - self.x0.0).abs();
        let cy = (self.y1.0 - self.y0.0).abs();
        let flip_h = self.x1.0 < self.x0.0;
        let flip_v = self.y1.0 < self.y0.0;

        let mut sp_pr = XmlElement::new("p:spPr");
        sp_pr.children.push(XmlNode::Element(build_xfrm_xml(
            "a:xfrm",
            Emu(min_x),
            Emu(min_y),
            Emu(cx),
            Emu(cy),
            flip_h,
            flip_v,
        )));
        let mut prst = XmlElement::new("a:prstGeom");
        prst.set_attr("prst", self.preset.as_str());
        prst.children
            .push(XmlNode::Element(XmlElement::new("a:avLst")));
        sp_pr.children.push(XmlNode::Element(prst));
        sp_pr
            .children
            .push(XmlNode::Element(build_ln_xml(&self.stroke)));
        cxn.children.push(XmlNode::Element(sp_pr));
        canonicalize_ooxml_element(&mut cxn);
        cxn
    }
}

fn build_pt_xml(x: i64, y: i64) -> XmlElement {
    let mut pt = XmlElement::new("a:pt");
    pt.set_attr("x", x.to_string());
    pt.set_attr("y", y.to_string());
    pt
}

fn build_xfrm_xml(
    tag: &str,
    x: Emu,
    y: Emu,
    cx: Emu,
    cy: Emu,
    flip_h: bool,
    flip_v: bool,
) -> XmlElement {
    let mut xf = XmlElement::new(tag);
    if flip_h {
        xf.set_attr("flipH", "1");
    }
    if flip_v {
        xf.set_attr("flipV", "1");
    }
    let mut off = XmlElement::new("a:off");
    off.set_attr("x", x.0.to_string());
    off.set_attr("y", y.0.to_string());
    xf.children.push(XmlNode::Element(off));
    let mut ext = XmlElement::new("a:ext");
    ext.set_attr("cx", cx.0.to_string());
    ext.set_attr("cy", cy.0.to_string());
    xf.children.push(XmlNode::Element(ext));
    xf
}

fn build_solid_fill_xml(c: RgbColor) -> XmlElement {
    let mut sf = XmlElement::new("a:solidFill");
    let mut srgb = XmlElement::new("a:srgbClr");
    srgb.set_attr("val", c.to_hex_upper());
    sf.children.push(XmlNode::Element(srgb));
    sf
}

fn arrow_kind_str(k: ArrowEndKind) -> Option<&'static str> {
    match k {
        ArrowEndKind::None => None,
        ArrowEndKind::Triangle => Some("triangle"),
        ArrowEndKind::Stealth => Some("stealth"),
        ArrowEndKind::Diamond => Some("diamond"),
        ArrowEndKind::Oval => Some("oval"),
        ArrowEndKind::OpenArrow => Some("arrow"),
        ArrowEndKind::Sized { shape, .. } => Some(match shape {
            pptx5_model::ArrowShape::Triangle => "triangle",
            pptx5_model::ArrowShape::Stealth => "stealth",
            pptx5_model::ArrowShape::Diamond => "diamond",
            pptx5_model::ArrowShape::Oval => "oval",
            pptx5_model::ArrowShape::OpenArrow => "arrow",
        }),
    }
}

fn build_ln_xml(st: &StrokeStyle) -> XmlElement {
    let mut ln = XmlElement::new("a:ln");
    ln.set_attr("w", st.width.0.to_string());
    ln.children
        .push(XmlNode::Element(build_solid_fill_xml(st.color)));
    let dv = match st.dash {
        DashPreset::Dot => Some("dot"),
        DashPreset::Dash => Some("dash"),
        DashPreset::LgDash => Some("lgDash"),
        DashPreset::DashDot => Some("dashDot"),
        DashPreset::LgDashDot => Some("lgDashDot"),
        DashPreset::LgDashDotDot => Some("lgDashDotDot"),
        DashPreset::SysDot => Some("sysDot"),
        DashPreset::SysDash => Some("sysDash"),
        DashPreset::SysDashDot => Some("sysDashDot"),
        DashPreset::SysDashDotDot => Some("sysDashDotDot"),
        _ => None,
    };
    if let Some(d_str) = dv {
        let mut pd = XmlElement::new("a:prstDash");
        pd.set_attr("val", d_str);
        ln.children.push(XmlNode::Element(pd));
    }
    if let Some(ht) = arrow_kind_str(st.head_end) {
        let mut he = XmlElement::new("a:headEnd");
        he.set_attr("type", ht);
        ln.children.push(XmlNode::Element(he));
    }
    if let Some(tt) = arrow_kind_str(st.tail_end) {
        let mut te = XmlElement::new("a:tailEnd");
        te.set_attr("type", tt);
        ln.children.push(XmlNode::Element(te));
    }
    ln
}

fn build_simple_tx_body_xml(text: &str, color: Option<RgbColor>, sz_100pt: u32) -> XmlElement {
    let mut tb = XmlElement::new("p:txBody");
    tb.children
        .push(XmlNode::Element(XmlElement::new("a:bodyPr")));
    tb.children
        .push(XmlNode::Element(XmlElement::new("a:lstStyle")));
    let mut p = XmlElement::new("a:p");
    let mut r = XmlElement::new("a:r");
    let mut rpr = XmlElement::new("a:rPr");
    rpr.set_attr("lang", "en-US");
    rpr.set_attr("sz", sz_100pt.to_string());
    if let Some(c) = color {
        rpr.children.push(XmlNode::Element(build_solid_fill_xml(c)));
    }
    r.children.push(XmlNode::Element(rpr));
    let mut t = XmlElement::new("a:t");
    t.children.push(XmlNode::Text(text.to_string()));
    r.children.push(XmlNode::Element(t));
    p.children.push(XmlNode::Element(r));
    tb.children.push(XmlNode::Element(p));
    tb
}

fn ensure_content_type_default(
    pkg: &OpcPackage,
    tx: &mut PartTransaction,
    ext: &str,
    mime: &str,
) -> Result<(), EngineError> {
    let ct_path = "[Content_Types].xml";
    let raw = match tx.read_current(pkg, ct_path) {
        Some(b) => b.to_vec(),
        None => return Ok(()),
    };
    let s = std::str::from_utf8(&raw)
        .map_err(|_| EngineError::MissingStructure("non-utf8 [Content_Types].xml"))?;
    let mut doc = parse_xml(s)?;
    let exists = doc.root.child_elements().any(|el| {
        el.local_name() == "Default"
            && el
                .attr("Extension")
                .map_or(false, |e| e.eq_ignore_ascii_case(ext))
    });
    if !exists {
        let mut def = XmlElement::new("Default");
        def.set_attr("Extension", ext.to_ascii_lowercase());
        def.set_attr("ContentType", mime);
        doc.root.children.insert(0, XmlNode::Element(def));
        tx.write_part(pkg, ct_path, serialize_xml(&doc).into_bytes());
    }
    Ok(())
}

fn ensure_content_type_override(
    pkg: &OpcPackage,
    tx: &mut PartTransaction,
    part_path: &str,
    mime: &str,
) -> Result<(), EngineError> {
    let ct_path = "[Content_Types].xml";
    let raw = match tx.read_current(pkg, ct_path) {
        Some(b) => b.to_vec(),
        None => return Ok(()),
    };
    let s = std::str::from_utf8(&raw)
        .map_err(|_| EngineError::MissingStructure("non-utf8 [Content_Types].xml"))?;
    let mut doc = parse_xml(s)?;
    let pname = format!("/{}", part_path.trim_start_matches('/'));
    let exists = doc.root.child_elements().any(|el| {
        el.local_name() == "Override"
            && el
                .attr("PartName")
                .map_or(false, |p| p.eq_ignore_ascii_case(&pname))
    });
    if !exists {
        let mut ov = XmlElement::new("Override");
        ov.set_attr("PartName", pname);
        ov.set_attr("ContentType", mime);
        doc.root.children.push(XmlNode::Element(ov));
        tx.write_part(pkg, ct_path, serialize_xml(&doc).into_bytes());
    }
    Ok(())
}

impl PresentationSession {
    pub fn new_widescreen_16x9() -> Result<Self, EngineError> {
        Self::new_blank(Emu(12_192_000), Emu(6_858_000))
    }

    pub fn new_standard_4x3() -> Result<Self, EngineError> {
        Self::new_blank(Emu(9_144_000), Emu(6_858_000))
    }

    pub fn new_blank(width: Emu, height: Emu) -> Result<Self, EngineError> {
        let mut pkg = OpcPackage::new_empty();
        pkg.set_part(
            "[Content_Types].xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Default Extension="png" ContentType="image/png"/>
  <Default Extension="jpeg" ContentType="image/jpeg"/>
  <Default Extension="jpg" ContentType="image/jpeg"/>
  <Default Extension="svg" ContentType="image/svg+xml"/>
  <Default Extension="xlsx" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"/>
  <Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/>
  <Override PartName="/ppt/slideMasters/slideMaster1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml"/>
  <Override PartName="/ppt/slideLayouts/slideLayout1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml"/>
  <Override PartName="/ppt/slides/slide1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/>
  <Override PartName="/ppt/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>
  <Override PartName="/ppt/tableStyles.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.tableStyles+xml"/>
  <Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>
  <Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/>
</Types>"#
                .to_vec(),
        );

        pkg.set_part(
            "_rels/.rels",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>
  <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/>
</Relationships>"#
                .to_vec(),
        );

        pkg.set_part(
            "docProps/core.xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <dc:title>Presentation</dc:title>
  <dc:creator>pptx5</dc:creator>
  <cp:lastModifiedBy>pptx5</cp:lastModifiedBy>
  <cp:revision>1</cp:revision>
</cp:coreProperties>"#
                .to_vec(),
        );

        pkg.set_part(
            "docProps/app.xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties">
  <Application>pptx5</Application>
</Properties>"#
                .to_vec(),
        );

        let pres_xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:presentation xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst>
  <p:sldIdLst><p:sldId id="256" r:id="rId2"/></p:sldIdLst>
  <p:sldSz cx="{}" cy="{}"/>
  <p:notesSz cx="6858000" cy="9144000"/>
  <p:defaultTextStyle>
    <a:defPPr><a:defRPr lang="en-US" sz="1800"/></a:defPPr>
    <a:lvl1pPr algn="l"><a:defRPr sz="1800"/></a:lvl1pPr>
  </p:defaultTextStyle>
</p:presentation>"#,
            width.0.max(914_400),
            height.0.max(914_400)
        );
        pkg.set_part("ppt/presentation.xml", pres_xml.into_bytes());

        pkg.set_part(
            "ppt/_rels/presentation.xml.rels",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="slideMasters/slideMaster1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="slides/slide1.xml"/>
  <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="theme/theme1.xml"/>
  <Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/tableStyles" Target="tableStyles.xml"/>
</Relationships>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/theme/theme1.xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Office Theme">
  <a:themeElements>
    <a:clrScheme name="Office">
      <a:dk1><a:srgbClr val="000000"/></a:dk1>
      <a:lt1><a:srgbClr val="FFFFFF"/></a:lt1>
      <a:dk2><a:srgbClr val="44546A"/></a:dk2>
      <a:lt2><a:srgbClr val="E7E6E6"/></a:lt2>
      <a:accent1><a:srgbClr val="4472C4"/></a:accent1>
      <a:accent2><a:srgbClr val="ED7D31"/></a:accent2>
      <a:accent3><a:srgbClr val="A5A5A5"/></a:accent3>
      <a:accent4><a:srgbClr val="FFC000"/></a:accent4>
      <a:accent5><a:srgbClr val="5B9BD5"/></a:accent5>
      <a:accent6><a:srgbClr val="70AD47"/></a:accent6>
      <a:hlink><a:srgbClr val="0563C1"/></a:hlink>
      <a:folHlink><a:srgbClr val="954F72"/></a:folHlink>
    </a:clrScheme>
    <a:fontScheme name="Office">
      <a:majorFont><a:latin typeface="Calibri Light"/></a:majorFont>
      <a:minorFont><a:latin typeface="Calibri"/></a:minorFont>
    </a:fontScheme>
    <a:fmtScheme name="Office">
      <a:fillStyleLst>
        <a:solidFill><a:schemeClr val="phClr"/></a:solidFill>
        <a:solidFill><a:schemeClr val="phClr"><a:tint val="95000"/></a:schemeClr></a:solidFill>
        <a:solidFill><a:schemeClr val="phClr"><a:shade val="85000"/></a:schemeClr></a:solidFill>
      </a:fillStyleLst>
      <a:lnStyleLst>
        <a:ln w="9525"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln>
        <a:ln w="19050"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln>
        <a:ln w="25400"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln>
      </a:lnStyleLst>
      <a:effectStyleLst>
        <a:effectStyle><a:effectLst/></a:effectStyle>
      </a:effectStyleLst>
      <a:bgFillStyleLst>
        <a:solidFill><a:schemeClr val="phClr"/></a:solidFill>
        <a:solidFill><a:schemeClr val="phClr"><a:tint val="95000"/></a:schemeClr></a:solidFill>
        <a:solidFill><a:schemeClr val="phClr"><a:shade val="80000"/></a:schemeClr></a:solidFill>
      </a:bgFillStyleLst>
    </a:fmtScheme>
  </a:themeElements>
</a:theme>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/tableStyles.xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<a:tblStyleLst xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" def="{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}"/>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/slideMasters/slideMaster1.xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldMaster xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:bg><p:bgRef idx="1001"><a:schemeClr val="bg1"/></p:bgRef></p:bg>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
    </p:spTree>
  </p:cSld>
  <p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>
  <p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst>
  <p:txStyles>
    <p:titleStyle><a:lvl1pPr algn="ctr"><a:defRPr sz="4400" b="1"/></a:lvl1pPr></p:titleStyle>
    <p:bodyStyle><a:lvl1pPr algn="l"><a:defRPr sz="2400"/></a:lvl1pPr></p:bodyStyle>
    <p:otherStyle><a:lvl1pPr algn="l"><a:defRPr sz="1800"/></a:lvl1pPr></p:otherStyle>
  </p:txStyles>
</p:sldMaster>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/slideMasters/_rels/slideMaster1.xml.rels",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="../theme/theme1.xml"/>
</Relationships>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/slideLayouts/slideLayout1.xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldLayout xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" type="blank" preserve="1">
  <p:cSld name="Blank">
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
    </p:spTree>
  </p:cSld>
  <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>
</p:sldLayout>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/slideLayouts/_rels/slideLayout1.xml.rels",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="../slideMasters/slideMaster1.xml"/>
</Relationships>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/slides/slide1.xml",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
    </p:spTree>
  </p:cSld>
  <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>
</p:sld>"#
                .to_vec(),
        );

        pkg.set_part(
            "ppt/slides/_rels/slide1.xml.rels",
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/>
</Relationships>"#
                .to_vec(),
        );

        let bytes = pkg.to_bytes()?;
        Self::open(&bytes, ArchiveLimits::default())
    }

    pub fn define_slide_master(&mut self, spec: SlideMasterSpec) -> Result<usize, EngineError> {
        self.flush_dirty_slide_docs();
        let mut tx = PartTransaction::new();

        let mut layout_num = 1usize;
        while tx
            .read_current(
                &self.package,
                &format!("ppt/slideLayouts/slideLayout{}.xml", layout_num),
            )
            .is_some()
        {
            layout_num += 1;
        }
        let layout_path = format!("ppt/slideLayouts/slideLayout{}.xml", layout_num);

        let mut root = XmlElement::new("p:sldLayout");
        root.set_attr(
            "xmlns:a",
            "http://schemas.openxmlformats.org/drawingml/2006/main",
        );
        root.set_attr(
            "xmlns:r",
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
        );
        root.set_attr(
            "xmlns:p",
            "http://schemas.openxmlformats.org/presentationml/2006/main",
        );
        root.set_attr("type", "cust");
        root.set_attr("preserve", "1");

        let mut csld = XmlElement::new("p:cSld");
        csld.set_attr("name", spec.name.clone());
        if let Some(bg_c) = spec.background {
            let mut bg = XmlElement::new("p:bg");
            let mut bg_pr = XmlElement::new("p:bgPr");
            bg_pr
                .children
                .push(XmlNode::Element(build_solid_fill_xml(bg_c)));
            bg_pr
                .children
                .push(XmlNode::Element(XmlElement::new("a:effectLst")));
            bg.children.push(XmlNode::Element(bg_pr));
            csld.children.push(XmlNode::Element(bg));
        }

        let mut sp_tree = parse_xml(
            "<p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/><a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"0\" cy=\"0\"/></a:xfrm></p:grpSpPr></p:spTree>",
        )?
        .root;

        for (i, fs) in spec.fixed_shapes.iter().enumerate() {
            let sid = (i + 2) as u32;
            let mut sp = XmlElement::new("p:sp");
            let mut nv = XmlElement::new("p:nvSpPr");
            let mut cnv = XmlElement::new("p:cNvPr");
            cnv.set_attr("id", sid.to_string());
            cnv.set_attr("name", format!("MasterShape {}", sid));
            nv.children.push(XmlNode::Element(cnv));
            nv.children
                .push(XmlNode::Element(XmlElement::new("p:cNvSpPr")));
            nv.children
                .push(XmlNode::Element(XmlElement::new("p:nvPr")));
            sp.children.push(XmlNode::Element(nv));

            let mut sp_pr = XmlElement::new("p:spPr");
            sp_pr.children.push(XmlNode::Element(build_xfrm_xml(
                "a:xfrm", fs.x, fs.y, fs.cx, fs.cy, false, false,
            )));
            let mut prst = XmlElement::new("a:prstGeom");
            prst.set_attr("prst", fs.preset.as_str());
            prst.children
                .push(XmlNode::Element(XmlElement::new("a:avLst")));
            sp_pr.children.push(XmlNode::Element(prst));
            if let Some(fc) = fs.fill {
                sp_pr
                    .children
                    .push(XmlNode::Element(build_solid_fill_xml(fc)));
            } else {
                sp_pr
                    .children
                    .push(XmlNode::Element(XmlElement::new("a:noFill")));
            }
            sp.children.push(XmlNode::Element(sp_pr));
            if let Some(ref txt) = fs.text {
                sp.children.push(XmlNode::Element(build_simple_tx_body_xml(
                    txt,
                    fs.text_color,
                    fs.font_size_hundredths_pt,
                )));
            }
            sp_tree.children.push(XmlNode::Element(sp));
        }

        csld.children.push(XmlNode::Element(sp_tree));
        root.children.push(XmlNode::Element(csld));
        let mut ovr = XmlElement::new("p:clrMapOvr");
        ovr.children
            .push(XmlNode::Element(XmlElement::new("a:masterClrMapping")));
        root.children.push(XmlNode::Element(ovr));

        let layout_doc = XmlDocument {
            declaration: Some(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string(),
            ),
            root,
        };
        tx.write_part(
            &self.package,
            &layout_path,
            serialize_xml(&layout_doc).into_bytes(),
        );
        tx.write_part(
            &self.package,
            &rels_path_for(&layout_path),
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="../slideMasters/slideMaster1.xml"/>
</Relationships>"#
                .to_vec(),
        );
        ensure_content_type_override(
            &self.package,
            &mut tx,
            &layout_path,
            "application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml",
        )?;

        if let Ok(m_str) = self
            .package
            .get_part_str("ppt/slideMasters/slideMaster1.xml")
        {
            let mut m_doc = parse_xml(m_str)?;
            let mut m_rels = read_rels_map(&self.package, "ppt/slideMasters/slideMaster1.xml");
            let rel_target = format!("../slideLayouts/slideLayout{}.xml", layout_num);
            let rid = append_slide_relationship(
                &self.package,
                &mut tx,
                "ppt/slideMasters/slideMaster1.xml",
                &mut m_rels,
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout",
                &rel_target,
                &layout_path,
            )?;
            let id_lst = m_doc.root.ensure_child_mut("p:sldLayoutIdLst");
            let mut lid = XmlElement::new("p:sldLayoutId");
            lid.set_attr("id", (2_147_483_648u64 + (layout_num as u64)).to_string());
            lid.set_attr("r:id", rid);
            id_lst.children.push(XmlNode::Element(lid));
            canonicalize_ooxml_element(&mut m_doc.root);
            tx.write_part(
                &self.package,
                "ppt/slideMasters/slideMaster1.xml",
                serialize_xml(&m_doc).into_bytes(),
            );
        }

        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        self.slide_cache.borrow_mut().clear();
        Ok(layout_num)
    }

    pub fn add_slide(&mut self, layout_number: usize) -> Result<usize, EngineError> {
        self.flush_dirty_slide_docs();
        let mut tx = PartTransaction::new();
        let eff_layout = if self
            .package
            .get_part(&format!(
                "ppt/slideLayouts/slideLayout{}.xml",
                layout_number
            ))
            .is_some()
        {
            layout_number
        } else {
            1
        };

        let mut slide_num = 1usize;
        while tx
            .read_current(&self.package, &format!("ppt/slides/slide{}.xml", slide_num))
            .is_some()
        {
            slide_num += 1;
        }
        let slide_path = format!("ppt/slides/slide{}.xml", slide_num);
        tx.write_part(
            &self.package,
            &slide_path,
            br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
    </p:spTree>
  </p:cSld>
  <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>
</p:sld>"#
                .to_vec(),
        );
        let rels_xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout{}.xml"/>
</Relationships>"#,
            eff_layout
        );
        tx.write_part(
            &self.package,
            &rels_path_for(&slide_path),
            rels_xml.into_bytes(),
        );
        ensure_content_type_override(
            &self.package,
            &mut tx,
            &slide_path,
            "application/vnd.openxmlformats-officedocument.presentationml.slide+xml",
        )?;

        let new_idx = self.register_slide_in_presentation_xml(&mut tx, &slide_path, slide_num)?;
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        self.rebuild_slide_paths_from_presentation()?;
        Ok(new_idx)
    }

    pub fn duplicate_slide(&mut self, source_index: usize) -> Result<usize, EngineError> {
        self.flush_dirty_slide_docs();
        let src_path = self
            .slide_paths
            .get(source_index)
            .ok_or(EngineError::InvalidSlideIndex(source_index))?
            .clone();
        let src_bytes = self
            .package
            .get_part(&src_path)
            .ok_or_else(|| EngineError::Opc(pptx5_opc::OpcError::PartNotFound(src_path.clone())))?
            .to_vec();
        let src_rels_bytes = self
            .package
            .get_part(&rels_path_for(&src_path))
            .map(|b| b.to_vec());

        let mut tx = PartTransaction::new();
        let mut slide_num = 1usize;
        while tx
            .read_current(&self.package, &format!("ppt/slides/slide{}.xml", slide_num))
            .is_some()
        {
            slide_num += 1;
        }
        let dst_path = format!("ppt/slides/slide{}.xml", slide_num);
        tx.write_part(&self.package, &dst_path, src_bytes);
        if let Some(rb) = src_rels_bytes {
            tx.write_part(&self.package, &rels_path_for(&dst_path), rb);
        }
        ensure_content_type_override(
            &self.package,
            &mut tx,
            &dst_path,
            "application/vnd.openxmlformats-officedocument.presentationml.slide+xml",
        )?;
        let new_idx = self.register_slide_in_presentation_xml(&mut tx, &dst_path, slide_num)?;
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        self.rebuild_slide_paths_from_presentation()?;
        Ok(new_idx)
    }

    pub fn delete_slide(&mut self, slide_index: usize) -> Result<(), EngineError> {
        if slide_index >= self.slide_paths.len() {
            return Err(EngineError::InvalidSlideIndex(slide_index));
        }
        if self.slide_paths.len() <= 1 {
            return Err(EngineError::MissingStructure(
                "cannot delete the only remaining slide",
            ));
        }
        self.flush_dirty_slide_docs();
        let target_path = self.slide_paths[slide_index].clone();
        let mut tx = PartTransaction::new();

        let pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
        let target_rid = pres_rels
            .iter()
            .find(|(_, (_, t))| *t == target_path)
            .map(|(rid, _)| rid.clone());

        let pres_str = self.package.get_part_str("ppt/presentation.xml")?;
        let mut pres_doc = parse_xml(pres_str)?;
        if let (Some(ref rid), Some(id_lst)) =
            (target_rid, pres_doc.root.find_child_mut("sldIdLst"))
        {
            id_lst.children.retain(|n| match n {
                XmlNode::Element(el) => {
                    el.attr("r:id").or_else(|| el.attr("id")) != Some(rid.as_str())
                }
                XmlNode::Text(_) => true,
            });
            tx.write_part(
                &self.package,
                "ppt/presentation.xml",
                serialize_xml(&pres_doc).into_bytes(),
            );
        }

        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        self.rebuild_slide_paths_from_presentation()
    }

    pub fn reorder_slides(&mut self, permutation: &[usize]) -> Result<(), EngineError> {
        let n = self.slide_paths.len();
        if permutation.len() != n {
            return Err(EngineError::MissingStructure(
                "reorder permutation length mismatch",
            ));
        }
        let mut seen = vec![false; n];
        for &idx in permutation {
            if idx >= n || seen[idx] {
                return Err(EngineError::InvalidSlideIndex(idx));
            }
            seen[idx] = true;
        }
        self.flush_dirty_slide_docs();
        let mut tx = PartTransaction::new();
        let pres_str = self.package.get_part_str("ppt/presentation.xml")?;
        let mut pres_doc = parse_xml(pres_str)?;
        if let Some(id_lst) = pres_doc.root.find_child_mut("sldIdLst") {
            let elems: Vec<XmlElement> = id_lst
                .child_elements()
                .filter(|e| e.local_name() == "sldId")
                .cloned()
                .collect();
            if elems.len() == n {
                id_lst.children.clear();
                for &idx in permutation {
                    id_lst.children.push(XmlNode::Element(elems[idx].clone()));
                }
                tx.write_part(
                    &self.package,
                    "ppt/presentation.xml",
                    serialize_xml(&pres_doc).into_bytes(),
                );
            }
        }
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        self.rebuild_slide_paths_from_presentation()
    }

    fn register_slide_in_presentation_xml(
        &self,
        tx: &mut PartTransaction,
        slide_path: &str,
        slide_num: usize,
    ) -> Result<usize, EngineError> {
        let mut pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
        let rel_target = format!("slides/slide{}.xml", slide_num);
        let rid = append_slide_relationship(
            &self.package,
            tx,
            "ppt/presentation.xml",
            &mut pres_rels,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide",
            &rel_target,
            slide_path,
        )?;

        let pres_raw = tx
            .read_current(&self.package, "ppt/presentation.xml")
            .ok_or(EngineError::MissingStructure(
                "missing ppt/presentation.xml",
            ))?
            .to_vec();
        let mut pres_doc = parse_xml(
            std::str::from_utf8(&pres_raw)
                .map_err(|_| EngineError::MissingStructure("non-utf8 presentation.xml"))?,
        )?;
        let id_lst = pres_doc.root.ensure_child_mut("p:sldIdLst");
        let max_id = id_lst
            .child_elements()
            .filter_map(|e| e.attr_u32("id"))
            .max()
            .unwrap_or(255);
        let mut sld_id = XmlElement::new("p:sldId");
        sld_id.set_attr("id", (max_id + 1).to_string());
        sld_id.set_attr("r:id", rid);
        id_lst.children.push(XmlNode::Element(sld_id));
        let count = id_lst
            .child_elements()
            .filter(|e| e.local_name() == "sldId")
            .count();
        canonicalize_ooxml_element(&mut pres_doc.root);
        tx.write_part(
            &self.package,
            "ppt/presentation.xml",
            serialize_xml(&pres_doc).into_bytes(),
        );
        Ok(count.saturating_sub(1))
    }

    pub(crate) fn rebuild_slide_paths_from_presentation(&mut self) -> Result<(), EngineError> {
        let pres_xml = self.package.get_part_str("ppt/presentation.xml")?;
        let pres_doc = parse_xml(pres_xml)?;
        let pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
        let mut paths = Vec::new();
        if let Some(id_lst) = pres_doc.root.find_child("sldIdLst") {
            for sld_id in id_lst.child_elements() {
                if sld_id.local_name() == "sldId" {
                    if let Some(rid) = sld_id.attr("r:id").or_else(|| sld_id.attr("id")) {
                        if let Some((_, target)) = pres_rels.get(rid) {
                            paths.push(target.clone());
                        }
                    }
                }
            }
        }
        self.slide_paths = paths;
        self.slide_cache.borrow_mut().clear();
        self.live_slide_docs.borrow_mut().clear();
        self.dirty_slide_xml.borrow_mut().clear();
        Ok(())
    }

    pub fn next_shape_id_on_slide(&self, slide_index: usize) -> Result<u32, EngineError> {
        self.ensure_live_slide_doc(slide_index)?;
        let docs = self.live_slide_docs.borrow();
        let doc = docs
            .get(&slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
        fn scan_max_id(el: &XmlElement) -> u32 {
            let mut m = 1u32;
            if el.local_name() == "cNvPr" {
                if let Some(id) = el.attr_u32("id") {
                    m = m.max(id);
                }
            }
            for c in el.child_elements() {
                m = m.max(scan_max_id(c));
            }
            m
        }
        Ok(scan_max_id(&doc.root) + 1)
    }

    pub(crate) fn insert_raw_shape_element(
        &mut self,
        slide_index: usize,
        shape_el: XmlElement,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut tx = PartTransaction::new();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        let sp_tree = doc
            .root
            .find_child_mut("cSld")
            .and_then(|c| c.find_child_mut("spTree"))
            .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
        sp_tree.children.push(XmlNode::Element(shape_el));
        canonicalize_ooxml_element(sp_tree);
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_preset_shape(
        &mut self,
        slide_index: usize,
        preset: PresetId,
        x: Emu,
        y: Emu,
        cx: Emu,
        cy: Emu,
        fill: Option<RgbColor>,
        text: Option<&str>,
    ) -> Result<u32, EngineError> {
        let shape_id = self.next_shape_id_on_slide(slide_index)?;
        let mut sp = XmlElement::new("p:sp");
        let mut nv = XmlElement::new("p:nvSpPr");
        let mut cnv = XmlElement::new("p:cNvPr");
        cnv.set_attr("id", shape_id.to_string());
        cnv.set_attr("name", format!("{} {}", preset.as_str(), shape_id));
        nv.children.push(XmlNode::Element(cnv));
        nv.children
            .push(XmlNode::Element(XmlElement::new("p:cNvSpPr")));
        nv.children
            .push(XmlNode::Element(XmlElement::new("p:nvPr")));
        sp.children.push(XmlNode::Element(nv));

        let mut sp_pr = XmlElement::new("p:spPr");
        sp_pr.children.push(XmlNode::Element(build_xfrm_xml(
            "a:xfrm", x, y, cx, cy, false, false,
        )));
        let mut prst = XmlElement::new("a:prstGeom");
        prst.set_attr("prst", preset.as_str());
        prst.children
            .push(XmlNode::Element(XmlElement::new("a:avLst")));
        sp_pr.children.push(XmlNode::Element(prst));
        match fill {
            Some(c) => sp_pr
                .children
                .push(XmlNode::Element(build_solid_fill_xml(c))),
            None => sp_pr
                .children
                .push(XmlNode::Element(XmlElement::new("a:noFill"))),
        }
        sp.children.push(XmlNode::Element(sp_pr));
        if let Some(txt) = text {
            sp.children
                .push(XmlNode::Element(build_simple_tx_body_xml(txt, None, 1800)));
        }
        canonicalize_ooxml_element(&mut sp);
        self.insert_raw_shape_element(slide_index, sp)?;
        Ok(shape_id)
    }

    pub fn delete_shape(&mut self, slide_index: usize, shape_id: u32) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut tx = PartTransaction::new();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        let sp_tree = doc
            .root
            .find_child_mut("cSld")
            .and_then(|c| c.find_child_mut("spTree"))
            .ok_or(EngineError::MissingStructure("missing p:spTree"))?;

        fn remove_by_id(container: &mut XmlElement, wanted: u32) -> bool {
            let before = container.children.len();
            container.children.retain(|n| match n {
                XmlNode::Element(el) => {
                    let nv = el
                        .find_child("nvSpPr")
                        .or_else(|| el.find_child("nvCxnSpPr"))
                        .or_else(|| el.find_child("nvPicPr"))
                        .or_else(|| el.find_child("nvGraphicFramePr"))
                        .or_else(|| el.find_child("nvGrpSpPr"));
                    let id = nv
                        .and_then(|x| x.find_child("cNvPr"))
                        .and_then(|c| c.attr_u32("id"));
                    id != Some(wanted)
                }
                XmlNode::Text(_) => true,
            });
            if container.children.len() < before {
                return true;
            }
            for node in &mut container.children {
                if let XmlNode::Element(el) = node {
                    if el.local_name() == "grpSp" && remove_by_id(el, wanted) {
                        return true;
                    }
                }
            }
            false
        }

        if !remove_by_id(sp_tree, shape_id) {
            return Err(EngineError::ShapeNotFound(shape_id));
        }
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    fn store_dedup_media_part(
        pkg: &OpcPackage,
        tx: &mut PartTransaction,
        bytes: &[u8],
        ext: &str,
    ) -> Result<String, EngineError> {
        let clean_ext = ext.trim_start_matches('.').to_ascii_lowercase();
        let target_hash = sha1_digest_20(bytes);
        for existing in pkg.part_names() {
            if existing.starts_with("ppt/media/") {
                if let Some(eb) = tx.read_current(pkg, existing) {
                    if sha1_digest_20(&eb) == target_hash {
                        return Ok(existing.clone());
                    }
                }
            }
        }
        let mut idx = 1usize;
        let media_path = loop {
            let cand = format!("ppt/media/image{}.{}", idx, clean_ext);
            if tx.read_current(pkg, &cand).is_none() {
                break cand;
            }
            idx += 1;
        };
        let mime = match clean_ext.as_str() {
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "bmp" => "image/bmp",
            "tif" | "tiff" => "image/tiff",
            "svg" => "image/svg+xml",
            "emf" => "image/x-emf",
            "wmf" => "image/x-wmf",
            "mp4" => "video/mp4",
            "mp3" => "audio/mpeg",
            "wav" => "audio/wav",
            _ => "application/octet-stream",
        };
        ensure_content_type_default(pkg, tx, &clean_ext, mime)?;
        tx.write_part(pkg, &media_path, bytes.to_vec());
        Ok(media_path)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_picture(
        &mut self,
        slide_index: usize,
        image_bytes: &[u8],
        ext: &str,
        x: Emu,
        y: Emu,
        cx: Emu,
        cy: Emu,
    ) -> Result<u32, EngineError> {
        if ext.trim_start_matches('.').eq_ignore_ascii_case("svg") {
            return self.add_svg_picture(slide_index, image_bytes, x, y, cx, cy);
        }
        self.flush_dirty_slide_docs();
        let shape_id = self.next_shape_id_on_slide(slide_index)?;
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();

        let mut tx = PartTransaction::new();
        let media_path = Self::store_dedup_media_part(&self.package, &mut tx, image_bytes, ext)?;
        let mut live_rels = read_rels_map(&self.package, &slide_path);
        let fname = media_path.rsplit('/').next().unwrap_or("image1.png");
        let rid = append_slide_relationship(
            &self.package,
            &mut tx,
            &slide_path,
            &mut live_rels,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image",
            &format!("../media/{}", fname),
            &media_path,
        )?;

        let pic = build_pic_xml(shape_id, &rid, None, None, x, y, cx, cy);
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        let sp_tree = doc
            .root
            .find_child_mut("cSld")
            .and_then(|c| c.find_child_mut("spTree"))
            .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
        sp_tree.children.push(XmlNode::Element(pic));
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(shape_id)
    }

    pub fn add_svg_picture(
        &mut self,
        slide_index: usize,
        svg_bytes: &[u8],
        x: Emu,
        y: Emu,
        cx: Emu,
        cy: Emu,
    ) -> Result<u32, EngineError> {
        self.flush_dirty_slide_docs();
        let shape_id = self.next_shape_id_on_slide(slide_index)?;
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();

        let fallback_png = match decode_image_rgba(svg_bytes) {
            Some(dec) => encode_png_rgba(dec.width, dec.height, &dec.pixels)?,
            None => encode_png_rgba(1, 1, &[pptx5_model::PackedRgba::TRANSPARENT])?,
        };

        let mut tx = PartTransaction::new();
        let png_path = Self::store_dedup_media_part(&self.package, &mut tx, &fallback_png, "png")?;
        let svg_path = Self::store_dedup_media_part(&self.package, &mut tx, svg_bytes, "svg")?;

        let mut live_rels = read_rels_map(&self.package, &slide_path);
        let png_fname = png_path.rsplit('/').next().unwrap_or("image1.png");
        let svg_fname = svg_path.rsplit('/').next().unwrap_or("image2.svg");
        let png_rid = append_slide_relationship(
            &self.package,
            &mut tx,
            &slide_path,
            &mut live_rels,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image",
            &format!("../media/{}", png_fname),
            &png_path,
        )?;
        let svg_rid = append_slide_relationship(
            &self.package,
            &mut tx,
            &slide_path,
            &mut live_rels,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image",
            &format!("../media/{}", svg_fname),
            &svg_path,
        )?;

        let pic = build_pic_xml(shape_id, &png_rid, Some(&svg_rid), None, x, y, cx, cy);
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        let sp_tree = doc
            .root
            .find_child_mut("cSld")
            .and_then(|c| c.find_child_mut("spTree"))
            .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
        sp_tree.children.push(XmlNode::Element(pic));
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(shape_id)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_media(
        &mut self,
        slide_index: usize,
        media_bytes: &[u8],
        ext: &str,
        poster_png: Option<&[u8]>,
        is_video: bool,
        x: Emu,
        y: Emu,
        cx: Emu,
        cy: Emu,
    ) -> Result<u32, EngineError> {
        self.flush_dirty_slide_docs();
        let shape_id = self.next_shape_id_on_slide(slide_index)?;
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();

        let default_poster;
        let poster_slice: &[u8] = match poster_png {
            Some(p) => p,
            None => {
                let px = vec![pptx5_model::PackedRgba::new(30, 41, 59, 255); 16 * 16];
                default_poster = encode_png_rgba(16, 16, &px)?;
                &default_poster
            }
        };

        let mut tx = PartTransaction::new();
        let poster_path =
            Self::store_dedup_media_part(&self.package, &mut tx, poster_slice, "png")?;
        let media_path = Self::store_dedup_media_part(&self.package, &mut tx, media_bytes, ext)?;

        let mut live_rels = read_rels_map(&self.package, &slide_path);
        let poster_fname = poster_path.rsplit('/').next().unwrap_or("poster.png");
        let media_fname = media_path.rsplit('/').next().unwrap_or("media.mp4");

        let poster_rid = append_slide_relationship(
            &self.package,
            &mut tx,
            &slide_path,
            &mut live_rels,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image",
            &format!("../media/{}", poster_fname),
            &poster_path,
        )?;
        let std_rel_type = if is_video {
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/video"
        } else {
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/audio"
        };
        let link_rid = append_slide_relationship(
            &self.package,
            &mut tx,
            &slide_path,
            &mut live_rels,
            std_rel_type,
            &format!("../media/{}", media_fname),
            &media_path,
        )?;
        let p14_rid = append_slide_relationship(
            &self.package,
            &mut tx,
            &slide_path,
            &mut live_rels,
            "http://schemas.microsoft.com/office/2007/relationships/media",
            &format!("../media/{}", media_fname),
            &media_path,
        )?;

        let pic = build_pic_xml(
            shape_id,
            &poster_rid,
            None,
            Some((is_video, &link_rid, &p14_rid)),
            x,
            y,
            cx,
            cy,
        );
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        let sp_tree = doc
            .root
            .find_child_mut("cSld")
            .and_then(|c| c.find_child_mut("spTree"))
            .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
        sp_tree.children.push(XmlNode::Element(pic));
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(shape_id)
    }

    pub fn core_properties(&self) -> CoreProperties {
        let mut out = CoreProperties::default();
        if let Ok(raw) = self.package.get_part_str("docProps/core.xml") {
            if let Ok(doc) = parse_xml(raw) {
                for el in doc.root.child_elements() {
                    let v = el.text_content();
                    match el.local_name() {
                        "title" => out.title = v,
                        "subject" => out.subject = v,
                        "creator" => out.creator = v,
                        "keywords" => out.keywords = v,
                        "description" => out.description = v,
                        "lastModifiedBy" => out.last_modified_by = v,
                        "revision" => out.revision = v,
                        _ => {}
                    }
                }
            }
        }
        out
    }

    pub fn set_core_properties(&mut self, props: &CoreProperties) -> Result<(), EngineError> {
        let mut tx = PartTransaction::new();
        let mut root = XmlElement::new("cp:coreProperties");
        root.set_attr(
            "xmlns:cp",
            "http://schemas.openxmlformats.org/package/2006/metadata/core-properties",
        );
        root.set_attr("xmlns:dc", "http://purl.org/dc/elements/1.1/");
        root.set_attr("xmlns:dcterms", "http://purl.org/dc/terms/");
        root.set_attr("xmlns:xsi", "http://www.w3.org/2001/XMLSchema-instance");

        for &(tag, val) in &[
            ("dc:title", &props.title),
            ("dc:subject", &props.subject),
            ("dc:creator", &props.creator),
            ("cp:keywords", &props.keywords),
            ("dc:description", &props.description),
            ("cp:lastModifiedBy", &props.last_modified_by),
            ("cp:revision", &props.revision),
        ] {
            if !val.is_empty() {
                let mut el = XmlElement::new(tag);
                el.children.push(XmlNode::Text(val.clone()));
                root.children.push(XmlNode::Element(el));
            }
        }
        let doc = XmlDocument {
            declaration: Some(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string(),
            ),
            root,
        };
        tx.write_part(
            &self.package,
            "docProps/core.xml",
            serialize_xml(&doc).into_bytes(),
        );
        ensure_content_type_override(
            &self.package,
            &mut tx,
            "docProps/core.xml",
            "application/vnd.openxmlformats-package.core-properties+xml",
        )?;
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn notes_slide_text(&self, slide_index: usize) -> Option<String> {
        let slide_path = self.slide_paths.get(slide_index)?;
        let rels = read_rels_map(&self.package, slide_path);
        let notes_path = rels
            .values()
            .find(|(rt, _)| rt.ends_with("/notesSlide"))
            .map(|(_, t)| t.clone())?;
        let doc = parse_xml(self.package.get_part_str(&notes_path).ok()?).ok()?;
        let sp_tree = doc.root.find_child("cSld")?.find_child("spTree")?;
        let mut paragraphs = Vec::new();
        for sp in sp_tree.child_elements().filter(|e| e.local_name() == "sp") {
            let is_body = sp
                .find_child("nvSpPr")
                .and_then(|nv| nv.find_child("nvPr"))
                .and_then(|np| np.find_child("ph"))
                .map_or(true, |ph| ph.attr("type") == Some("body"));
            if !is_body {
                continue;
            }
            if let Some(tb) = sp.find_child("txBody") {
                for p in tb.child_elements().filter(|e| e.local_name() == "p") {
                    let mut line = String::new();
                    for r in p.child_elements().filter(|e| e.local_name() == "r") {
                        if let Some(t) = r.find_child("t") {
                            line.push_str(&t.text_content());
                        }
                    }
                    if !line.is_empty() {
                        paragraphs.push(line);
                    }
                }
            }
        }
        Some(paragraphs.join("\n"))
    }

    pub fn set_notes_slide_text(
        &mut self,
        slide_index: usize,
        notes_text: &str,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut tx = PartTransaction::new();
        let mut live_rels = read_rels_map(&self.package, &slide_path);
        let existing_notes = live_rels
            .values()
            .find(|(rt, _)| rt.ends_with("/notesSlide"))
            .map(|(_, t)| t.clone());

        let notes_path = match existing_notes {
            Some(p) => p,
            None => {
                let mut n_idx = 1usize;
                while tx
                    .read_current(
                        &self.package,
                        &format!("ppt/notesSlides/notesSlide{}.xml", n_idx),
                    )
                    .is_some()
                {
                    n_idx += 1;
                }
                let np = format!("ppt/notesSlides/notesSlide{}.xml", n_idx);
                append_slide_relationship(
                    &self.package,
                    &mut tx,
                    &slide_path,
                    &mut live_rels,
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesSlide",
                    &format!("../notesSlides/notesSlide{}.xml", n_idx),
                    &np,
                )?;
                ensure_content_type_override(
                    &self.package,
                    &mut tx,
                    &np,
                    "application/vnd.openxmlformats-officedocument.presentationml.notesSlide+xml",
                )?;
                let slide_fname = slide_path.rsplit('/').next().unwrap_or("slide1.xml");
                let n_rels = format!(
                    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="../slides/{}"/>
</Relationships>"#,
                    slide_fname
                );
                tx.write_part(&self.package, &rels_path_for(&np), n_rels.into_bytes());
                np
            }
        };

        let mut tb = XmlElement::new("p:txBody");
        tb.children
            .push(XmlNode::Element(XmlElement::new("a:bodyPr")));
        tb.children
            .push(XmlNode::Element(XmlElement::new("a:lstStyle")));
        for line in notes_text.split('\n') {
            let mut p = XmlElement::new("a:p");
            let mut r = XmlElement::new("a:r");
            let mut t = XmlElement::new("a:t");
            t.children.push(XmlNode::Text(line.to_string()));
            r.children.push(XmlNode::Element(t));
            p.children.push(XmlNode::Element(r));
            tb.children.push(XmlNode::Element(p));
        }

        let mut notes_doc = parse_xml(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:notes xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
      <p:sp>
        <p:nvSpPr><p:cNvPr id="2" name="Notes Placeholder"/><p:cNvSpPr/><p:nvPr><p:ph type="body" idx="1"/></p:nvPr></p:nvSpPr>
        <p:spPr/>
      </p:sp>
    </p:spTree>
  </p:cSld>
  <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>
</p:notes>"#,
        )?;
        if let Some(sp) = notes_doc
            .root
            .find_child_mut("cSld")
            .and_then(|c| c.find_child_mut("spTree"))
            .and_then(|st| st.find_child_mut("sp"))
        {
            sp.children.push(XmlNode::Element(tb));
        }
        tx.write_part(
            &self.package,
            &notes_path,
            serialize_xml(&notes_doc).into_bytes(),
        );
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn set_shape_slide_jump(
        &mut self,
        slide_index: usize,
        shape_id: u32,
        target_slide_index: usize,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let target_path = self
            .slide_paths
            .get(target_slide_index)
            .ok_or(EngineError::InvalidSlideIndex(target_slide_index))?
            .clone();
        let target_fname = target_path.rsplit('/').next().unwrap_or("slide1.xml");

        let mut tx = PartTransaction::new();
        let mut live_rels = read_rels_map(&self.package, &slide_path);
        let rid = append_slide_relationship(
            &self.package,
            &mut tx,
            &slide_path,
            &mut live_rels,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide",
            target_fname,
            &target_path,
        )?;

        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        let sp_tree = doc
            .root
            .find_child_mut("cSld")
            .and_then(|c| c.find_child_mut("spTree"))
            .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
        let target_el = find_shape_recursive_mut(sp_tree, shape_id)
            .ok_or(EngineError::ShapeNotFound(shape_id))?;
        let nv_tag = if target_el.find_child("nvSpPr").is_some() {
            "nvSpPr"
        } else if target_el.find_child("nvPicPr").is_some() {
            "nvPicPr"
        } else if target_el.find_child("nvCxnSpPr").is_some() {
            "nvCxnSpPr"
        } else {
            return Err(EngineError::MissingStructure("shape lacks nv*Pr"));
        };
        let nv = target_el
            .find_child_mut(nv_tag)
            .ok_or(EngineError::MissingStructure("shape lacks nv*Pr"))?;
        let cnv = nv
            .find_child_mut("cNvPr")
            .ok_or(EngineError::MissingStructure("shape lacks cNvPr"))?;
        let hl = cnv.ensure_child_mut("a:hlinkClick");
        hl.set_attr("r:id", rid);
        hl.set_attr("action", "ppaction://hlinksldjump");
        canonicalize_ooxml_element(cnv);

        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn paginate_table_to_slides(
        &mut self,
        headers: &[String],
        rows: &[Vec<String>],
        col_widths: &[Emu],
        row_height: Emu,
        max_body_height: Emu,
    ) -> Result<Vec<usize>, EngineError> {
        let cols = headers.len().max(col_widths.len()).max(1);
        let eff_widths: Vec<Emu> = if col_widths.len() == cols {
            col_widths.to_vec()
        } else {
            let each = (self.slide_width.0 - 914_400) / (cols as i64);
            vec![Emu(each.max(457_200)); cols]
        };
        let rh = Emu(row_height.0.max(274_320));
        let rows_per_page = ((max_body_height.0 / rh.0).saturating_sub(1)).max(1) as usize;

        let mut created_slides = Vec::new();
        let chunks: Vec<&[Vec<String>]> = if rows.is_empty() {
            vec![&[]]
        } else {
            rows.chunks(rows_per_page).collect()
        };

        for chunk in chunks {
            let s_idx = self.add_slide(0)?;
            let shape_id = self.next_shape_id_on_slide(s_idx)?;
            let total_rows = 1 + chunk.len();
            let mut cells = vec![TableCellSpec::default(); total_rows * cols];
            for (c, h_txt) in headers.iter().take(cols).enumerate() {
                cells[c].text = h_txt.clone();
                cells[c].fill = Some(RgbColor {
                    r: 68,
                    g: 114,
                    b: 196,
                });
                cells[c].text_color = Some(RgbColor::WHITE);
                cells[c].bold = Some(true);
                cells[c].align = Some(TextAlign::Center);
            }
            for (ri, r_cells) in chunk.iter().enumerate() {
                for (c, val) in r_cells.iter().take(cols).enumerate() {
                    cells[(ri + 1) * cols + c].text = val.clone();
                }
            }
            let mut tf = TableFlags::default();
            tf.set(TableFlags::FIRST_ROW | TableFlags::BAND_ROW, true);
            let spec = TableSpec {
                name: format!("Paginated Table {}", shape_id),
                x: Emu(457_200),
                y: Emu(685_800),
                table_flags: tf,
                style_id: Some("{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}".to_string()),
                col_widths: eff_widths.clone(),
                row_heights: vec![rh; total_rows],
                cells,
            };
            self.apply(EditCommand::AddTable {
                slide_index: s_idx,
                shape_id,
                spec,
            })?;
            created_slides.push(s_idx);
        }
        Ok(created_slides)
    }
}

#[allow(clippy::too_many_arguments)]
fn build_pic_xml(
    shape_id: u32,
    raster_rid: &str,
    svg_rid: Option<&str>,
    media_rel: Option<(bool, &str, &str)>,
    x: Emu,
    y: Emu,
    cx: Emu,
    cy: Emu,
) -> XmlElement {
    let mut pic = XmlElement::new("p:pic");
    let mut nv = XmlElement::new("p:nvPicPr");
    let mut cnv = XmlElement::new("p:cNvPr");
    cnv.set_attr("id", shape_id.to_string());
    cnv.set_attr("name", format!("Picture {}", shape_id));
    if media_rel.is_some() {
        let mut hl = XmlElement::new("a:hlinkClick");
        hl.set_attr("r:id", "");
        hl.set_attr("action", "ppaction://media");
        cnv.children.push(XmlNode::Element(hl));
    }
    nv.children.push(XmlNode::Element(cnv));

    let mut cnv_pic = XmlElement::new("p:cNvPicPr");
    let mut locks = XmlElement::new("a:picLocks");
    locks.set_attr("noChangeAspect", "1");
    cnv_pic.children.push(XmlNode::Element(locks));
    nv.children.push(XmlNode::Element(cnv_pic));

    let mut nv_pr = XmlElement::new("p:nvPr");
    if let Some((is_video, link_rid, p14_rid)) = media_rel {
        let mut m_tag = XmlElement::new(if is_video {
            "a:videoFile"
        } else {
            "a:audioFile"
        });
        m_tag.set_attr("r:link", link_rid);
        nv_pr.children.push(XmlNode::Element(m_tag));

        let mut ext_lst = XmlElement::new("p:extLst");
        let mut ext = XmlElement::new("p:ext");
        ext.set_attr("uri", "{DAA4B4D4-6D71-4841-9C94-3DE7FCFB9230}");
        let mut p14m = XmlElement::new("p14:media");
        p14m.set_attr(
            "xmlns:p14",
            "http://schemas.microsoft.com/office/powerpoint/2010/main",
        );
        p14m.set_attr("r:embed", p14_rid);
        ext.children.push(XmlNode::Element(p14m));
        ext_lst.children.push(XmlNode::Element(ext));
        nv_pr.children.push(XmlNode::Element(ext_lst));
    }
    nv.children.push(XmlNode::Element(nv_pr));
    pic.children.push(XmlNode::Element(nv));

    let mut bf = XmlElement::new("p:blipFill");
    let mut blip = XmlElement::new("a:blip");
    blip.set_attr("r:embed", raster_rid);
    if let Some(srid) = svg_rid {
        let mut ext_lst = XmlElement::new("a:extLst");
        let mut ext = XmlElement::new("a:ext");
        ext.set_attr("uri", "{96DAC541-7B7A-43D3-8B79-37D633B846F1}");
        let mut svg_blip = XmlElement::new("asvg:svgBlip");
        svg_blip.set_attr(
            "xmlns:asvg",
            "http://schemas.microsoft.com/office/drawing/2016/SVG/main",
        );
        svg_blip.set_attr("r:embed", srid);
        ext.children.push(XmlNode::Element(svg_blip));
        ext_lst.children.push(XmlNode::Element(ext));
        blip.children.push(XmlNode::Element(ext_lst));
    }
    bf.children.push(XmlNode::Element(blip));
    let mut stretch = XmlElement::new("a:stretch");
    stretch
        .children
        .push(XmlNode::Element(XmlElement::new("a:fillRect")));
    bf.children.push(XmlNode::Element(stretch));
    pic.children.push(XmlNode::Element(bf));

    let mut sp_pr = XmlElement::new("p:spPr");
    sp_pr.children.push(XmlNode::Element(build_xfrm_xml(
        "a:xfrm", x, y, cx, cy, false, false,
    )));
    let mut prst = XmlElement::new("a:prstGeom");
    prst.set_attr("prst", "rect");
    prst.children
        .push(XmlNode::Element(XmlElement::new("a:avLst")));
    sp_pr.children.push(XmlNode::Element(prst));
    pic.children.push(XmlNode::Element(sp_pr));
    let _ = BTreeMap::<String, String>::new();
    canonicalize_ooxml_element(&mut pic);
    pic
}
