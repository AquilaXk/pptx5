//! Full-Stack Clean-Room ECMA-376 PresentationML (`.pptx`) DOM Authoring SDK:
//! Blank Presentation Bootstrap, `define_slide_master`, Slide Lifecycle (`add`/`delete`/`duplicate`/`reorder`),
//! `FreeformBuilder`, `ConnectorBuilder`, FIPS 180-4 SHA-1 Deduplicated Pictures & Dual `asvg:svgBlip`,
//! Video/Audio Media Poster Insertion, `CoreProperties`, `notesSlides`, `ppaction://hlinksldjump`,
//! and Automatic Multi-Slide Table Pagination (`paginate_table_to_slides`).

use crate::{
    ArrowEndKind, DashPreset, Emu, EngineError, PartTransaction, PresentationSession, PresetId,
    RgbColor, StrokeStyle,
};
use pptx5_opc::OpcPackage;
use pptx5_xml::{canonicalize_ooxml_element, parse_xml, serialize_xml, XmlElement, XmlNode};

mod session_media;
mod session_slides;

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
        rect_emu: [Emu; 4],
        fill: RgbColor,
        text: Option<String>,
        text_color: RgbColor,
    ) -> Self {
        let [x, y, cx, cy] = rect_emu;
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

pub(super) fn build_pt_xml(x: i64, y: i64) -> XmlElement {
    let mut pt = XmlElement::new("a:pt");
    pt.set_attr("x", x.to_string());
    pt.set_attr("y", y.to_string());
    pt
}

pub(super) fn build_xfrm_xml(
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

pub(super) fn build_solid_fill_xml(c: RgbColor) -> XmlElement {
    let mut sf = XmlElement::new("a:solidFill");
    let mut srgb = XmlElement::new("a:srgbClr");
    srgb.set_attr("val", c.to_hex_upper());
    sf.children.push(XmlNode::Element(srgb));
    sf
}

pub(super) fn arrow_kind_str(k: ArrowEndKind) -> Option<&'static str> {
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

pub(super) fn build_ln_xml(st: &StrokeStyle) -> XmlElement {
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

pub(super) fn build_simple_tx_body_xml(
    text: &str,
    color: Option<RgbColor>,
    sz_100pt: u32,
) -> XmlElement {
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

pub(super) fn ensure_content_type_default(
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
                .is_some_and(|e| e.eq_ignore_ascii_case(ext))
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

pub(super) fn ensure_content_type_override(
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
                .is_some_and(|p| p.eq_ignore_ascii_case(&pname))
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
