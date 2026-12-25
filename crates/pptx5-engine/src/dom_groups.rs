use crate::{
    append_slide_relationship, encode_png_rgba, find_shape_recursive_mut, find_shape_recursive_ref,
    read_rels_map, sha1_digest_20, ArrowEndKind, Emu, EngineError, PartTransaction,
    PresentationSession, PresetId, RgbColor, StrokeStyle, UndoEntry,
};
use pptx5_model::{CropRectPct, PackedRgba};
use pptx5_opc::ole_package::{
    build_cfbf_ole10_container, extract_cfbf_ole10_payload, synthesize_ole_icon_rgba,
    DecodedOle10Payload, OleObjectKind, OlePackageSpec,
};
use pptx5_opc::OpcPackage;
use pptx5_xml::{canonicalize_ooxml_element, parse_xml, serialize_xml, XmlElement, XmlNode};

#[derive(Debug, Clone)]
pub enum GroupChildSpec {
    PresetShape {
        name: String,
        preset: PresetId,
        x: Emu,
        y: Emu,
        cx: Emu,
        cy: Emu,
        fill: Option<RgbColor>,
        stroke: Option<StrokeStyle>,
        text: Option<String>,
        font_size_hundredths_pt: u32,
    },
    Connector {
        name: String,
        preset: PresetId,
        x0: Emu,
        y0: Emu,
        x1: Emu,
        y1: Emu,
        stroke: StrokeStyle,
        head_arrow: ArrowEndKind,
        tail_arrow: ArrowEndKind,
    },
    Picture {
        name: String,
        image_bytes: Vec<u8>,
        ext: String,
        x: Emu,
        y: Emu,
        cx: Emu,
        cy: Emu,
        crop: CropRectPct,
        mask_preset: PresetId,
    },
    NestedGroup(GroupShapeBuilder),
}

impl GroupChildSpec {
    pub fn local_bounds(&self) -> Option<(i64, i64, i64, i64)> {
        match self {
            Self::PresetShape { x, y, cx, cy, .. } | Self::Picture { x, y, cx, cy, .. } => {
                Some((x.0, y.0, x.0 + cx.0.max(0), y.0 + cy.0.max(0)))
            }
            Self::Connector { x0, y0, x1, y1, .. } => {
                let min_x = x0.0.min(x1.0);
                let min_y = y0.0.min(y1.0);
                let max_x = x0.0.max(x1.0);
                let max_y = y0.0.max(y1.0);
                Some((min_x, min_y, max_x, max_y))
            }
            Self::NestedGroup(sub) => sub.computed_bounds(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct GroupShapeBuilder {
    pub name: String,
    pub explicit_frame: Option<(Emu, Emu, Emu, Emu)>,
    pub children: Vec<GroupChildSpec>,
}

impl GroupShapeBuilder {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            explicit_frame: None,
            children: Vec::new(),
        }
    }

    pub fn with_explicit_frame(mut self, x: Emu, y: Emu, cx: Emu, cy: Emu) -> Self {
        self.explicit_frame = Some((x, y, cx, cy));
        self
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_preset_shape(
        mut self,
        preset: PresetId,
        x: Emu,
        y: Emu,
        cx: Emu,
        cy: Emu,
        fill: Option<RgbColor>,
        stroke: Option<StrokeStyle>,
        text: Option<String>,
    ) -> Self {
        let idx = self.children.len() + 1;
        self.children.push(GroupChildSpec::PresetShape {
            name: format!("GroupChild {}", idx),
            preset,
            x,
            y,
            cx,
            cy,
            fill,
            stroke,
            text,
            font_size_hundredths_pt: 1600,
        });
        self
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_connector(
        mut self,
        preset: PresetId,
        x0: Emu,
        y0: Emu,
        x1: Emu,
        y1: Emu,
        stroke: StrokeStyle,
        head_arrow: ArrowEndKind,
        tail_arrow: ArrowEndKind,
    ) -> Self {
        let idx = self.children.len() + 1;
        self.children.push(GroupChildSpec::Connector {
            name: format!("GroupConnector {}", idx),
            preset,
            x0,
            y0,
            x1,
            y1,
            stroke,
            head_arrow,
            tail_arrow,
        });
        self
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_picture(
        mut self,
        image_bytes: Vec<u8>,
        ext: impl Into<String>,
        x: Emu,
        y: Emu,
        cx: Emu,
        cy: Emu,
        crop: CropRectPct,
        mask_preset: PresetId,
    ) -> Self {
        let idx = self.children.len() + 1;
        self.children.push(GroupChildSpec::Picture {
            name: format!("GroupPicture {}", idx),
            image_bytes,
            ext: ext.into(),
            x,
            y,
            cx,
            cy,
            crop,
            mask_preset,
        });
        self
    }

    pub fn add_nested_group(mut self, group: GroupShapeBuilder) -> Self {
        self.children.push(GroupChildSpec::NestedGroup(group));
        self
    }

    pub fn computed_bounds(&self) -> Option<(i64, i64, i64, i64)> {
        if let Some((x, y, cx, cy)) = self.explicit_frame {
            return Some((x.0, y.0, x.0 + cx.0.max(0), y.0 + cy.0.max(0)));
        }
        let mut min_x = i64::MAX;
        let mut min_y = i64::MAX;
        let mut max_x = i64::MIN;
        let mut max_y = i64::MIN;
        let mut any = false;
        for ch in &self.children {
            if let Some((x0, y0, x1, y1)) = ch.local_bounds() {
                min_x = min_x.min(x0);
                min_y = min_y.min(y0);
                max_x = max_x.max(x1);
                max_y = max_y.max(y1);
                any = true;
            }
        }
        if any {
            Some((min_x, min_y, max_x.max(min_x + 1), max_y.max(min_y + 1)))
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupHierarchyInfo {
    pub shape_id: u32,
    pub name: String,
    pub tag: String,
    pub x: Emu,
    pub y: Emu,
    pub cx: Emu,
    pub cy: Emu,
    pub ch_off_x: Emu,
    pub ch_off_y: Emu,
    pub ch_ext_cx: Emu,
    pub ch_ext_cy: Emu,
    pub children: Vec<GroupHierarchyInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmbeddedOleInfo {
    pub shape_id: u32,
    pub name: String,
    pub prog_id: String,
    pub kind: OleObjectKind,
    pub part_path: String,
    pub show_as_icon: bool,
    pub x: Emu,
    pub y: Emu,
    pub cx: Emu,
    pub cy: Emu,
    pub decoded_ole10: Option<DecodedOle10Payload>,
}

fn ensure_ct_default_local(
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

fn ensure_ct_override_local(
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

fn store_group_media_dedup(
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
        _ => "application/octet-stream",
    };
    ensure_ct_default_local(pkg, tx, &clean_ext, mime)?;
    tx.write_part(pkg, &media_path, bytes.to_vec());
    Ok(media_path)
}

fn build_stroke_ln_xml(stroke: &StrokeStyle) -> XmlElement {
    let mut ln = XmlElement::new("a:ln");
    ln.set_attr("w", stroke.width.0.max(0).to_string());
    let mut sf = XmlElement::new("a:solidFill");
    let mut srgb = XmlElement::new("a:srgbClr");
    srgb.set_attr(
        "val",
        format!(
            "{:02X}{:02X}{:02X}",
            stroke.color.r, stroke.color.g, stroke.color.b
        ),
    );
    sf.children.push(XmlNode::Element(srgb));
    ln.children.push(XmlNode::Element(sf));
    ln
}

fn arrow_ooxml_str(kind: ArrowEndKind) -> Option<&'static str> {
    match kind {
        ArrowEndKind::None => None,
        ArrowEndKind::Triangle => Some("triangle"),
        ArrowEndKind::Stealth => Some("stealth"),
        ArrowEndKind::Diamond => Some("diamond"),
        ArrowEndKind::Oval => Some("oval"),
        ArrowEndKind::OpenArrow => Some("arrow"),
        ArrowEndKind::Sized { .. } => Some("triangle"),
    }
}

fn materialize_group_builder_xml(
    builder: &GroupShapeBuilder,
    next_id: &mut u32,
    pkg: &OpcPackage,
    tx: &mut PartTransaction,
    slide_path: &str,
    live_rels: &mut std::collections::BTreeMap<String, (String, String)>,
) -> Result<XmlElement, EngineError> {
    let grp_id = *next_id;
    *next_id += 1;

    let (min_x, min_y, max_x, max_y) = builder
        .computed_bounds()
        .unwrap_or((0, 0, 914_400, 914_400));
    let cx = (max_x - min_x).max(1);
    let cy = (max_y - min_y).max(1);

    let mut grp = XmlElement::new("p:grpSp");
    let mut nv_grp = XmlElement::new("p:nvGrpSpPr");
    let mut cnv = XmlElement::new("p:cNvPr");
    cnv.set_attr("id", grp_id.to_string());
    cnv.set_attr(
        "name",
        if builder.name.is_empty() {
            format!("Group {}", grp_id)
        } else {
            builder.name.clone()
        },
    );
    nv_grp.children.push(XmlNode::Element(cnv));
    nv_grp
        .children
        .push(XmlNode::Element(XmlElement::new("p:cNvGrpSpPr")));
    nv_grp
        .children
        .push(XmlNode::Element(XmlElement::new("p:nvPr")));
    grp.children.push(XmlNode::Element(nv_grp));

    let mut grp_pr = XmlElement::new("p:grpSpPr");
    let mut xfrm = XmlElement::new("a:xfrm");
    let mut off = XmlElement::new("a:off");
    off.set_attr("x", min_x.to_string());
    off.set_attr("y", min_y.to_string());
    let mut ext = XmlElement::new("a:ext");
    ext.set_attr("cx", cx.to_string());
    ext.set_attr("cy", cy.to_string());
    let mut ch_off = XmlElement::new("a:chOff");
    ch_off.set_attr("x", min_x.to_string());
    ch_off.set_attr("y", min_y.to_string());
    let mut ch_ext = XmlElement::new("a:chExt");
    ch_ext.set_attr("cx", cx.to_string());
    ch_ext.set_attr("cy", cy.to_string());
    xfrm.children.push(XmlNode::Element(off));
    xfrm.children.push(XmlNode::Element(ext));
    xfrm.children.push(XmlNode::Element(ch_off));
    xfrm.children.push(XmlNode::Element(ch_ext));
    grp_pr.children.push(XmlNode::Element(xfrm));
    grp.children.push(XmlNode::Element(grp_pr));

    for child in &builder.children {
        let child_el = materialize_group_child_xml(child, next_id, pkg, tx, slide_path, live_rels)?;
        grp.children.push(XmlNode::Element(child_el));
    }
    Ok(grp)
}

fn materialize_group_child_xml(
    child: &GroupChildSpec,
    next_id: &mut u32,
    pkg: &OpcPackage,
    tx: &mut PartTransaction,
    slide_path: &str,
    live_rels: &mut std::collections::BTreeMap<String, (String, String)>,
) -> Result<XmlElement, EngineError> {
    match child {
        GroupChildSpec::PresetShape {
            name,
            preset,
            x,
            y,
            cx,
            cy,
            fill,
            stroke,
            text,
            font_size_hundredths_pt,
        } => {
            let cid = *next_id;
            *next_id += 1;
            let mut sp = XmlElement::new("p:sp");
            let mut nv = XmlElement::new("p:nvSpPr");
            let mut cnv = XmlElement::new("p:cNvPr");
            cnv.set_attr("id", cid.to_string());
            cnv.set_attr("name", name.clone());
            nv.children.push(XmlNode::Element(cnv));
            nv.children
                .push(XmlNode::Element(XmlElement::new("p:cNvSpPr")));
            nv.children
                .push(XmlNode::Element(XmlElement::new("p:nvPr")));
            sp.children.push(XmlNode::Element(nv));

            let mut sp_pr = XmlElement::new("p:spPr");
            let mut xfrm = XmlElement::new("a:xfrm");
            let mut off = XmlElement::new("a:off");
            off.set_attr("x", x.0.to_string());
            off.set_attr("y", y.0.to_string());
            let mut ext = XmlElement::new("a:ext");
            ext.set_attr("cx", cx.0.to_string());
            ext.set_attr("cy", cy.0.to_string());
            xfrm.children.push(XmlNode::Element(off));
            xfrm.children.push(XmlNode::Element(ext));
            sp_pr.children.push(XmlNode::Element(xfrm));

            let mut prst = XmlElement::new("a:prstGeom");
            prst.set_attr("prst", preset.as_str());
            prst.children
                .push(XmlNode::Element(XmlElement::new("a:avLst")));
            sp_pr.children.push(XmlNode::Element(prst));

            match fill {
                Some(c) => {
                    let mut sf = XmlElement::new("a:solidFill");
                    let mut srgb = XmlElement::new("a:srgbClr");
                    srgb.set_attr("val", format!("{:02X}{:02X}{:02X}", c.r, c.g, c.b));
                    sf.children.push(XmlNode::Element(srgb));
                    sp_pr.children.push(XmlNode::Element(sf));
                }
                None => sp_pr
                    .children
                    .push(XmlNode::Element(XmlElement::new("a:noFill"))),
            }
            if let Some(ref st) = stroke {
                sp_pr
                    .children
                    .push(XmlNode::Element(build_stroke_ln_xml(st)));
            }
            sp.children.push(XmlNode::Element(sp_pr));

            if let Some(ref txt) = text {
                let mut txb = XmlElement::new("p:txBody");
                txb.children
                    .push(XmlNode::Element(XmlElement::new("a:bodyPr")));
                txb.children
                    .push(XmlNode::Element(XmlElement::new("a:lstStyle")));
                let mut p = XmlElement::new("a:p");
                let mut r = XmlElement::new("a:r");
                let mut rpr = XmlElement::new("a:rPr");
                rpr.set_attr("lang", "en-US");
                rpr.set_attr("sz", (*font_size_hundredths_pt).max(100).to_string());
                r.children.push(XmlNode::Element(rpr));
                let mut t = XmlElement::new("a:t");
                t.children.push(XmlNode::Text(txt.clone()));
                r.children.push(XmlNode::Element(t));
                p.children.push(XmlNode::Element(r));
                txb.children.push(XmlNode::Element(p));
                sp.children.push(XmlNode::Element(txb));
            }
            canonicalize_ooxml_element(&mut sp);
            Ok(sp)
        }
        GroupChildSpec::Connector {
            name,
            preset,
            x0,
            y0,
            x1,
            y1,
            stroke,
            head_arrow,
            tail_arrow,
        } => {
            let cid = *next_id;
            *next_id += 1;
            let min_x = x0.0.min(x1.0);
            let min_y = y0.0.min(y1.0);
            let cx = (x1.0 - x0.0).abs();
            let cy = (y1.0 - y0.0).abs();
            let flip_h = x1.0 < x0.0;
            let flip_v = y1.0 < y0.0;

            let mut cxn = XmlElement::new("p:cxnSp");
            let mut nv = XmlElement::new("p:nvCxnSpPr");
            let mut cnv = XmlElement::new("p:cNvPr");
            cnv.set_attr("id", cid.to_string());
            cnv.set_attr("name", name.clone());
            nv.children.push(XmlNode::Element(cnv));
            nv.children
                .push(XmlNode::Element(XmlElement::new("p:cNvCxnSpPr")));
            nv.children
                .push(XmlNode::Element(XmlElement::new("p:nvPr")));
            cxn.children.push(XmlNode::Element(nv));

            let mut sp_pr = XmlElement::new("p:spPr");
            let mut xfrm = XmlElement::new("a:xfrm");
            if flip_h {
                xfrm.set_attr("flipH", "1");
            }
            if flip_v {
                xfrm.set_attr("flipV", "1");
            }
            let mut off = XmlElement::new("a:off");
            off.set_attr("x", min_x.to_string());
            off.set_attr("y", min_y.to_string());
            let mut ext = XmlElement::new("a:ext");
            ext.set_attr("cx", cx.to_string());
            ext.set_attr("cy", cy.to_string());
            xfrm.children.push(XmlNode::Element(off));
            xfrm.children.push(XmlNode::Element(ext));
            sp_pr.children.push(XmlNode::Element(xfrm));

            let mut prst = XmlElement::new("a:prstGeom");
            prst.set_attr("prst", preset.as_str());
            prst.children
                .push(XmlNode::Element(XmlElement::new("a:avLst")));
            sp_pr.children.push(XmlNode::Element(prst));

            let mut ln = build_stroke_ln_xml(stroke);
            if let Some(hs) = arrow_ooxml_str(*head_arrow) {
                let mut h = XmlElement::new("a:headEnd");
                h.set_attr("type", hs);
                ln.children.push(XmlNode::Element(h));
            }
            if let Some(ts) = arrow_ooxml_str(*tail_arrow) {
                let mut t = XmlElement::new("a:tailEnd");
                t.set_attr("type", ts);
                ln.children.push(XmlNode::Element(t));
            }
            sp_pr.children.push(XmlNode::Element(ln));
            cxn.children.push(XmlNode::Element(sp_pr));
            canonicalize_ooxml_element(&mut cxn);
            Ok(cxn)
        }
        GroupChildSpec::Picture {
            name,
            image_bytes,
            ext,
            x,
            y,
            cx,
            cy,
            crop,
            mask_preset,
        } => {
            let cid = *next_id;
            *next_id += 1;
            let media_path = store_group_media_dedup(pkg, tx, image_bytes, ext)?;
            let fname = media_path.rsplit('/').next().unwrap_or("image1.png");
            let rid = append_slide_relationship(
                pkg,
                tx,
                slide_path,
                live_rels,
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image",
                &format!("../media/{}", fname),
                &media_path,
            )?;

            let mut pic = XmlElement::new("p:pic");
            let mut nv = XmlElement::new("p:nvPicPr");
            let mut cnv = XmlElement::new("p:cNvPr");
            cnv.set_attr("id", cid.to_string());
            cnv.set_attr("name", name.clone());
            nv.children.push(XmlNode::Element(cnv));
            nv.children
                .push(XmlNode::Element(XmlElement::new("p:cNvPicPr")));
            nv.children
                .push(XmlNode::Element(XmlElement::new("p:nvPr")));
            pic.children.push(XmlNode::Element(nv));

            let mut bf = XmlElement::new("p:blipFill");
            let mut blip = XmlElement::new("a:blip");
            blip.set_attr("r:embed", rid);
            bf.children.push(XmlNode::Element(blip));
            if crop.left_100k != 0
                || crop.top_100k != 0
                || crop.right_100k != 0
                || crop.bottom_100k != 0
            {
                let mut sr = XmlElement::new("a:srcRect");
                if crop.left_100k != 0 {
                    sr.set_attr("l", crop.left_100k.to_string());
                }
                if crop.top_100k != 0 {
                    sr.set_attr("t", crop.top_100k.to_string());
                }
                if crop.right_100k != 0 {
                    sr.set_attr("r", crop.right_100k.to_string());
                }
                if crop.bottom_100k != 0 {
                    sr.set_attr("b", crop.bottom_100k.to_string());
                }
                bf.children.push(XmlNode::Element(sr));
            }
            let mut stretch = XmlElement::new("a:stretch");
            stretch
                .children
                .push(XmlNode::Element(XmlElement::new("a:fillRect")));
            bf.children.push(XmlNode::Element(stretch));
            pic.children.push(XmlNode::Element(bf));

            let mut sp_pr = XmlElement::new("p:spPr");
            let mut xfrm = XmlElement::new("a:xfrm");
            let mut off = XmlElement::new("a:off");
            off.set_attr("x", x.0.to_string());
            off.set_attr("y", y.0.to_string());
            let mut ext_el = XmlElement::new("a:ext");
            ext_el.set_attr("cx", cx.0.to_string());
            ext_el.set_attr("cy", cy.0.to_string());
            xfrm.children.push(XmlNode::Element(off));
            xfrm.children.push(XmlNode::Element(ext_el));
            sp_pr.children.push(XmlNode::Element(xfrm));
            let mut prst = XmlElement::new("a:prstGeom");
            prst.set_attr("prst", mask_preset.as_str());
            prst.children
                .push(XmlNode::Element(XmlElement::new("a:avLst")));
            sp_pr.children.push(XmlNode::Element(prst));
            pic.children.push(XmlNode::Element(sp_pr));
            Ok(pic)
        }
        GroupChildSpec::NestedGroup(sub) => {
            materialize_group_builder_xml(sub, next_id, pkg, tx, slide_path, live_rels)
        }
    }
}

fn parse_element_bounds(el: &XmlElement) -> Option<(i64, i64, i64, i64)> {
    let xfrm = match el.local_name() {
        "grpSp" => el.find_child("grpSpPr").and_then(|g| g.find_child("xfrm")),
        "graphicFrame" => el.find_child("xfrm"),
        "sp" | "cxnSp" | "pic" => el.find_child("spPr").and_then(|p| p.find_child("xfrm")),
        _ => None,
    }?;
    let off = xfrm.find_child("off")?;
    let ext = xfrm.find_child("ext")?;
    let x = off.attr_i64("x")?;
    let y = off.attr_i64("y")?;
    let cx = ext.attr_i64("cx")?;
    let cy = ext.attr_i64("cy")?;
    Some((x, y, cx, cy))
}

fn parse_group_hierarchy_recursive(el: &XmlElement) -> Option<GroupHierarchyInfo> {
    let tag = el.local_name().to_string();
    let nv = match tag.as_str() {
        "grpSp" => el.find_child("nvGrpSpPr"),
        "sp" => el.find_child("nvSpPr"),
        "cxnSp" => el.find_child("nvCxnSpPr"),
        "pic" => el.find_child("nvPicPr"),
        "graphicFrame" => el.find_child("nvGraphicFramePr"),
        _ => return None,
    }?;
    let cnv = nv.find_child("cNvPr")?;
    let shape_id = cnv.attr_u32("id").unwrap_or(0);
    let name = cnv.attr("name").unwrap_or("").to_string();
    let (x, y, cx, cy) = parse_element_bounds(el).unwrap_or((0, 0, 0, 0));

    let mut ch_off_x = 0i64;
    let mut ch_off_y = 0i64;
    let mut ch_ext_cx = cx;
    let mut ch_ext_cy = cy;
    let mut children = Vec::new();
    if tag == "grpSp" {
        if let Some(xfrm) = el.find_child("grpSpPr").and_then(|g| g.find_child("xfrm")) {
            if let Some(co) = xfrm.find_child("chOff") {
                ch_off_x = co.attr_i64("x").unwrap_or(0);
                ch_off_y = co.attr_i64("y").unwrap_or(0);
            }
            if let Some(ce) = xfrm.find_child("chExt") {
                ch_ext_cx = ce.attr_i64("cx").unwrap_or(cx);
                ch_ext_cy = ce.attr_i64("cy").unwrap_or(cy);
            }
        }
        for c in el.child_elements() {
            if matches!(
                c.local_name(),
                "grpSp" | "sp" | "cxnSp" | "pic" | "graphicFrame"
            ) {
                if let Some(info) = parse_group_hierarchy_recursive(c) {
                    children.push(info);
                }
            }
        }
    }

    Some(GroupHierarchyInfo {
        shape_id,
        name,
        tag,
        x: Emu(x),
        y: Emu(y),
        cx: Emu(cx),
        cy: Emu(cy),
        ch_off_x: Emu(ch_off_x),
        ch_off_y: Emu(ch_off_y),
        ch_ext_cx: Emu(ch_ext_cx),
        ch_ext_cy: Emu(ch_ext_cy),
        children,
    })
}

fn recalculate_grp_bounds_in_place(grp: &mut XmlElement) -> Option<(i64, i64, i64, i64)> {
    let mut min_x = i64::MAX;
    let mut min_y = i64::MAX;
    let mut max_x = i64::MIN;
    let mut max_y = i64::MIN;
    let mut any = false;

    for node in &mut grp.children {
        if let XmlNode::Element(child) = node {
            if child.local_name() == "grpSp" {
                let _ = recalculate_grp_bounds_in_place(child);
            }
            if matches!(
                child.local_name(),
                "grpSp" | "sp" | "cxnSp" | "pic" | "graphicFrame"
            ) {
                if let Some((x, y, cx, cy)) = parse_element_bounds(child) {
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x + cx.max(0));
                    max_y = max_y.max(y + cy.max(0));
                    any = true;
                }
            }
        }
    }
    if !any {
        return None;
    }
    let cx = (max_x - min_x).max(1);
    let cy = (max_y - min_y).max(1);
    if let Some(grp_pr) = grp.find_child_mut("grpSpPr") {
        if grp_pr.find_child("xfrm").is_none() {
            grp_pr
                .children
                .insert(0, XmlNode::Element(XmlElement::new("a:xfrm")));
        }
        if let Some(xfrm) = grp_pr.find_child_mut("xfrm") {
            set_or_insert_pair_el(xfrm, "off", "a:off", "x", min_x, "y", min_y);
            set_or_insert_pair_el(xfrm, "ext", "a:ext", "cx", cx, "cy", cy);
            set_or_insert_pair_el(xfrm, "chOff", "a:chOff", "x", min_x, "y", min_y);
            set_or_insert_pair_el(xfrm, "chExt", "a:chExt", "cx", cx, "cy", cy);
        }
    }
    Some((min_x, min_y, cx, cy))
}

fn set_or_insert_pair_el(
    parent: &mut XmlElement,
    local: &str,
    qname: &str,
    k1: &str,
    v1: i64,
    k2: &str,
    v2: i64,
) {
    if let Some(el) = parent.find_child_mut(local) {
        el.set_attr(k1, v1.to_string());
        el.set_attr(k2, v2.to_string());
    } else {
        let mut el = XmlElement::new(qname);
        el.set_attr(k1, v1.to_string());
        el.set_attr(k2, v2.to_string());
        parent.children.push(XmlNode::Element(el));
    }
}

fn remap_child_from_group_space(
    child: &mut XmlElement,
    group_rect: [i64; 4],
    child_rect: [i64; 4],
) {
    let [g_x, g_y, g_cx, g_cy] = group_rect;
    let [ch_x, ch_y, ch_cx, ch_cy] = child_rect;
    let sx = if ch_cx != 0 {
        (g_cx as f64) / (ch_cx as f64)
    } else {
        1.0
    };
    let sy = if ch_cy != 0 {
        (g_cy as f64) / (ch_cy as f64)
    } else {
        1.0
    };
    let xfrm_opt = match child.local_name() {
        "grpSp" => child
            .find_child_mut("grpSpPr")
            .and_then(|g| g.find_child_mut("xfrm")),
        "graphicFrame" => child.find_child_mut("xfrm"),
        "sp" | "cxnSp" | "pic" => child
            .find_child_mut("spPr")
            .and_then(|p| p.find_child_mut("xfrm")),
        _ => None,
    };
    if let Some(xfrm) = xfrm_opt {
        if let Some((lx, ly, lcx, lcy)) = (|| {
            let off = xfrm.find_child("off")?;
            let ext = xfrm.find_child("ext")?;
            Some((
                off.attr_i64("x")?,
                off.attr_i64("y")?,
                ext.attr_i64("cx")?,
                ext.attr_i64("cy")?,
            ))
        })() {
            let wx = g_x + (((lx - ch_x) as f64) * sx).round() as i64;
            let wy = g_y + (((ly - ch_y) as f64) * sy).round() as i64;
            let wcx = ((lcx as f64) * sx.abs()).round().max(0.0) as i64;
            let wcy = ((lcy as f64) * sy.abs()).round().max(0.0) as i64;
            set_or_insert_pair_el(xfrm, "off", "a:off", "x", wx, "y", wy);
            set_or_insert_pair_el(xfrm, "ext", "a:ext", "cx", wcx, "cy", wcy);
        }
    }
}

impl PresentationSession {
    pub fn inspect_group_hierarchy(
        &self,
        slide_index: usize,
    ) -> Result<Vec<GroupHierarchyInfo>, EngineError> {
        self.ensure_live_slide_doc(slide_index)?;
        let docs = self.live_slide_docs.borrow();
        let doc = docs
            .get(&slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
        let sp_tree = doc
            .root
            .find_child("cSld")
            .and_then(|c| c.find_child("spTree"))
            .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
        let mut out = Vec::new();
        for el in sp_tree.child_elements() {
            if el.local_name() == "grpSp" {
                if let Some(info) = parse_group_hierarchy_recursive(el) {
                    out.push(info);
                }
            }
        }
        Ok(out)
    }

    pub fn add_group_shape(
        &mut self,
        slide_index: usize,
        builder: &GroupShapeBuilder,
    ) -> Result<u32, EngineError> {
        self.flush_dirty_slide_docs();
        let mut next_id = self.next_shape_id_on_slide(slide_index)?;
        let root_group_id = next_id;
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();

        let mut tx = PartTransaction::new();
        let mut live_rels = read_rels_map(&self.package, &slide_path);
        let grp_el = materialize_group_builder_xml(
            builder,
            &mut next_id,
            &self.package,
            &mut tx,
            &slide_path,
            &mut live_rels,
        )?;

        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            sp_tree.children.push(XmlNode::Element(grp_el));
        }
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(root_group_id)
    }

    pub fn append_child_to_group(
        &mut self,
        slide_index: usize,
        group_shape_id: u32,
        child: &GroupChildSpec,
    ) -> Result<u32, EngineError> {
        self.flush_dirty_slide_docs();
        let mut next_id = self.next_shape_id_on_slide(slide_index)?;
        let child_id = next_id;
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();

        let mut tx = PartTransaction::new();
        let mut live_rels = read_rels_map(&self.package, &slide_path);
        let child_el = materialize_group_child_xml(
            child,
            &mut next_id,
            &self.package,
            &mut tx,
            &slide_path,
            &mut live_rels,
        )?;

        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            let target_grp = find_shape_recursive_mut(sp_tree, group_shape_id)
                .ok_or(EngineError::ShapeNotFound(group_shape_id))?;
            if target_grp.local_name() != "grpSp" {
                return Err(EngineError::MissingStructure("target shape is not p:grpSp"));
            }
            target_grp.children.push(XmlNode::Element(child_el));
            let _ = recalculate_grp_bounds_in_place(target_grp);
        }
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(child_id)
    }

    pub fn recompute_group_bounds(
        &mut self,
        slide_index: usize,
        group_shape_id: u32,
    ) -> Result<(Emu, Emu, Emu, Emu), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        let bounds = {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            let target_grp = find_shape_recursive_mut(sp_tree, group_shape_id)
                .ok_or(EngineError::ShapeNotFound(group_shape_id))?;
            if target_grp.local_name() != "grpSp" {
                return Err(EngineError::MissingStructure("target shape is not p:grpSp"));
            }
            recalculate_grp_bounds_in_place(target_grp)
                .ok_or(EngineError::MissingStructure("empty group has no bounds"))?
        };
        let mut tx = PartTransaction::new();
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok((Emu(bounds.0), Emu(bounds.1), Emu(bounds.2), Emu(bounds.3)))
    }

    pub fn ungroup_shape(
        &mut self,
        slide_index: usize,
        group_shape_id: u32,
    ) -> Result<Vec<u32>, EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        let mut promoted_ids = Vec::new();
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            let pos = sp_tree
                .children
                .iter()
                .position(|n| match n {
                    XmlNode::Element(el) if el.local_name() == "grpSp" => {
                        el.find_child("nvGrpSpPr")
                            .and_then(|nv| nv.find_child("cNvPr"))
                            .and_then(|c| c.attr_u32("id"))
                            == Some(group_shape_id)
                    }
                    _ => false,
                })
                .ok_or(EngineError::ShapeNotFound(group_shape_id))?;

            let removed = match sp_tree.children.remove(pos) {
                XmlNode::Element(e) => e,
                XmlNode::Text(_) => return Err(EngineError::ShapeNotFound(group_shape_id)),
            };
            let (gx, gy, gcx, gcy) = parse_element_bounds(&removed).unwrap_or((0, 0, 1, 1));
            let (chx, chy, chcx, chcy) = removed
                .find_child("grpSpPr")
                .and_then(|g| g.find_child("xfrm"))
                .map(|xf| {
                    let ox = xf
                        .find_child("chOff")
                        .and_then(|o| o.attr_i64("x"))
                        .unwrap_or(gx);
                    let oy = xf
                        .find_child("chOff")
                        .and_then(|o| o.attr_i64("y"))
                        .unwrap_or(gy);
                    let ecx = xf
                        .find_child("chExt")
                        .and_then(|e| e.attr_i64("cx"))
                        .unwrap_or(gcx);
                    let ecy = xf
                        .find_child("chExt")
                        .and_then(|e| e.attr_i64("cy"))
                        .unwrap_or(gcy);
                    (ox, oy, ecx, ecy)
                })
                .unwrap_or((gx, gy, gcx, gcy));

            let mut insert_at = pos;
            for node in removed.children {
                if let XmlNode::Element(mut cel) = node {
                    if matches!(
                        cel.local_name(),
                        "grpSp" | "sp" | "cxnSp" | "pic" | "graphicFrame"
                    ) {
                        remap_child_from_group_space(
                            &mut cel,
                            [gx, gy, gcx, gcy],
                            [chx, chy, chcx, chcy],
                        );
                        let nv = cel
                            .find_child("nvSpPr")
                            .or_else(|| cel.find_child("nvCxnSpPr"))
                            .or_else(|| cel.find_child("nvPicPr"))
                            .or_else(|| cel.find_child("nvGraphicFramePr"))
                            .or_else(|| cel.find_child("nvGrpSpPr"));
                        if let Some(cid) = nv
                            .and_then(|n| n.find_child("cNvPr"))
                            .and_then(|c| c.attr_u32("id"))
                        {
                            promoted_ids.push(cid);
                        }
                        sp_tree.children.insert(insert_at, XmlNode::Element(cel));
                        insert_at += 1;
                    }
                }
            }
        }
        let mut tx = PartTransaction::new();
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(promoted_ids)
    }

    pub fn set_picture_crop_and_mask(
        &mut self,
        slide_index: usize,
        shape_id: u32,
        crop: CropRectPct,
        mask_preset: Option<PresetId>,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            let pic = find_shape_recursive_mut(sp_tree, shape_id)
                .ok_or(EngineError::ShapeNotFound(shape_id))?;
            if let Some(bf) = pic.find_child_mut("blipFill") {
                bf.children.retain(|n| match n {
                    XmlNode::Element(e) => e.local_name() != "srcRect",
                    XmlNode::Text(_) => true,
                });
                if crop.left_100k != 0
                    || crop.top_100k != 0
                    || crop.right_100k != 0
                    || crop.bottom_100k != 0
                {
                    let mut sr = XmlElement::new("a:srcRect");
                    if crop.left_100k != 0 {
                        sr.set_attr("l", crop.left_100k.to_string());
                    }
                    if crop.top_100k != 0 {
                        sr.set_attr("t", crop.top_100k.to_string());
                    }
                    if crop.right_100k != 0 {
                        sr.set_attr("r", crop.right_100k.to_string());
                    }
                    if crop.bottom_100k != 0 {
                        sr.set_attr("b", crop.bottom_100k.to_string());
                    }
                    let insert_idx = bf
                        .children
                        .iter()
                        .position(|n| match n {
                            XmlNode::Element(e) => {
                                matches!(e.local_name(), "stretch" | "tile")
                            }
                            XmlNode::Text(_) => false,
                        })
                        .unwrap_or(bf.children.len());
                    bf.children.insert(insert_idx, XmlNode::Element(sr));
                }
            } else {
                return Err(EngineError::MissingStructure("shape has no blipFill"));
            }

            if let Some(preset) = mask_preset {
                if let Some(sp_pr) = pic.find_child_mut("spPr") {
                    sp_pr.children.retain(|n| match n {
                        XmlNode::Element(e) => !matches!(e.local_name(), "prstGeom" | "custGeom"),
                        XmlNode::Text(_) => true,
                    });
                    let mut prst = XmlElement::new("a:prstGeom");
                    prst.set_attr("prst", preset.as_str());
                    prst.children
                        .push(XmlNode::Element(XmlElement::new("a:avLst")));
                    sp_pr.children.push(XmlNode::Element(prst));
                    canonicalize_ooxml_element(sp_pr);
                }
            }
        }
        let mut tx = PartTransaction::new();
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn get_picture_crop_and_mask(
        &self,
        slide_index: usize,
        shape_id: u32,
    ) -> Result<(CropRectPct, Option<PresetId>), EngineError> {
        self.ensure_live_slide_doc(slide_index)?;
        let docs = self.live_slide_docs.borrow();
        let doc = docs
            .get(&slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
        let sp_tree = doc
            .root
            .find_child("cSld")
            .and_then(|c| c.find_child("spTree"))
            .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
        let pic = find_shape_recursive_ref(sp_tree, shape_id)
            .ok_or(EngineError::ShapeNotFound(shape_id))?;
        let bf = pic
            .find_child("blipFill")
            .ok_or(EngineError::MissingStructure("shape has no blipFill"))?;
        let crop = match bf.find_child("srcRect") {
            Some(sr) => CropRectPct {
                left_100k: sr.attr_i32("l").unwrap_or(0),
                top_100k: sr.attr_i32("t").unwrap_or(0),
                right_100k: sr.attr_i32("r").unwrap_or(0),
                bottom_100k: sr.attr_i32("b").unwrap_or(0),
            },
            None => CropRectPct::default(),
        };
        let mask = pic
            .find_child("spPr")
            .and_then(|pr| pr.find_child("prstGeom"))
            .and_then(|pg| pg.attr("prst"))
            .and_then(PresetId::from_name);
        Ok((crop, mask))
    }

    pub fn add_ole_object(
        &mut self,
        slide_index: usize,
        spec: &OlePackageSpec,
        poster_png_override: Option<&[u8]>,
        bounds: [Emu; 4],
    ) -> Result<u32, EngineError> {
        let [x, y, cx, cy] = bounds;
        self.flush_dirty_slide_docs();
        let gf_id = self.next_shape_id_on_slide(slide_index)?;
        let pic_id = gf_id + 1;
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();

        let mut tx = PartTransaction::new();
        let mut live_rels = read_rels_map(&self.package, &slide_path);

        let ext = spec.kind.default_extension();
        let mut emb_idx = 1usize;
        let emb_path = loop {
            let cand = format!("ppt/embeddings/oleObject{}.{}", emb_idx, ext);
            if tx.read_current(&self.package, &cand).is_none() {
                break cand;
            }
            emb_idx += 1;
        };

        let emb_bytes = match spec.kind {
            OleObjectKind::ExcelWorksheet | OleObjectKind::WordDocument => spec.payload.clone(),
            _ => build_cfbf_ole10_container(
                &spec.display_label,
                &spec.source_filename,
                &spec.payload,
            ),
        };
        if ext == "bin" {
            ensure_ct_default_local(
                &self.package,
                &mut tx,
                "bin",
                "application/vnd.openxmlformats-officedocument.oleObject",
            )?;
        } else {
            ensure_ct_override_local(&self.package, &mut tx, &emb_path, spec.kind.content_type())?;
        }
        tx.write_part(&self.package, &emb_path, emb_bytes);

        let emb_fname = emb_path.rsplit('/').next().unwrap_or("oleObject1.bin");
        let ole_rid = append_slide_relationship(
            &self.package,
            &mut tx,
            &slide_path,
            &mut live_rels,
            spec.kind.relationship_type(),
            &format!("../embeddings/{}", emb_fname),
            &emb_path,
        )?;

        let synthesized_png: Vec<u8>;
        let poster_bytes: &[u8] = match poster_png_override {
            Some(p) => p,
            None => {
                let icon_rgba =
                    synthesize_ole_icon_rgba(spec.kind, spec.icon_width_px, spec.icon_height_px);
                let packed: Vec<PackedRgba> = icon_rgba
                    .into_iter()
                    .map(|p| PackedRgba::new(p[0], p[1], p[2], p[3]))
                    .collect();
                synthesized_png =
                    encode_png_rgba(spec.icon_width_px, spec.icon_height_px, &packed)?;
                &synthesized_png
            }
        };
        let poster_media_path =
            store_group_media_dedup(&self.package, &mut tx, poster_bytes, "png")?;
        let poster_fname = poster_media_path.rsplit('/').next().unwrap_or("image1.png");
        let img_rid = append_slide_relationship(
            &self.package,
            &mut tx,
            &slide_path,
            &mut live_rels,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image",
            &format!("../media/{}", poster_fname),
            &poster_media_path,
        )?;

        let mut gf = XmlElement::new("p:graphicFrame");
        let mut nv = XmlElement::new("p:nvGraphicFramePr");
        let mut cnv = XmlElement::new("p:cNvPr");
        cnv.set_attr("id", gf_id.to_string());
        cnv.set_attr(
            "name",
            format!("OLE {} {}", spec.kind.short_badge_code(), gf_id),
        );
        nv.children.push(XmlNode::Element(cnv));
        nv.children
            .push(XmlNode::Element(XmlElement::new("p:cNvGraphicFramePr")));
        nv.children
            .push(XmlNode::Element(XmlElement::new("p:nvPr")));
        gf.children.push(XmlNode::Element(nv));

        let mut xfrm = XmlElement::new("p:xfrm");
        let mut off = XmlElement::new("a:off");
        off.set_attr("x", x.0.to_string());
        off.set_attr("y", y.0.to_string());
        let mut ext_el = XmlElement::new("a:ext");
        ext_el.set_attr("cx", cx.0.to_string());
        ext_el.set_attr("cy", cy.0.to_string());
        xfrm.children.push(XmlNode::Element(off));
        xfrm.children.push(XmlNode::Element(ext_el));
        gf.children.push(XmlNode::Element(xfrm));

        let mut graphic = XmlElement::new("a:graphic");
        let mut gdata = XmlElement::new("a:graphicData");
        gdata.set_attr(
            "uri",
            "http://schemas.openxmlformats.org/presentationml/2006/ole",
        );

        let mut ole_el = XmlElement::new("p:oleObj");
        ole_el.set_attr("name", spec.display_label.clone());
        ole_el.set_attr("progId", spec.kind.prog_id());
        ole_el.set_attr("r:id", ole_rid);
        if spec.show_as_icon {
            ole_el.set_attr("showAsIcon", "1");
        }
        ole_el.set_attr("imgW", cx.0.to_string());
        ole_el.set_attr("imgH", cy.0.to_string());
        ole_el
            .children
            .push(XmlNode::Element(XmlElement::new("p:embed")));

        let mut pic = XmlElement::new("p:pic");
        let mut nv_pic = XmlElement::new("p:nvPicPr");
        let mut cnv_pic = XmlElement::new("p:cNvPr");
        cnv_pic.set_attr("id", pic_id.to_string());
        cnv_pic.set_attr("name", format!("OLE Poster {}", pic_id));
        nv_pic.children.push(XmlNode::Element(cnv_pic));
        nv_pic
            .children
            .push(XmlNode::Element(XmlElement::new("p:cNvPicPr")));
        nv_pic
            .children
            .push(XmlNode::Element(XmlElement::new("p:nvPr")));
        pic.children.push(XmlNode::Element(nv_pic));

        let mut bf = XmlElement::new("p:blipFill");
        let mut blip = XmlElement::new("a:blip");
        blip.set_attr("r:embed", img_rid);
        bf.children.push(XmlNode::Element(blip));
        let mut stretch = XmlElement::new("a:stretch");
        stretch
            .children
            .push(XmlNode::Element(XmlElement::new("a:fillRect")));
        bf.children.push(XmlNode::Element(stretch));
        pic.children.push(XmlNode::Element(bf));

        let mut sp_pr = XmlElement::new("p:spPr");
        let mut p_xfrm = XmlElement::new("a:xfrm");
        let mut p_off = XmlElement::new("a:off");
        p_off.set_attr("x", x.0.to_string());
        p_off.set_attr("y", y.0.to_string());
        let mut p_ext = XmlElement::new("a:ext");
        p_ext.set_attr("cx", cx.0.to_string());
        p_ext.set_attr("cy", cy.0.to_string());
        p_xfrm.children.push(XmlNode::Element(p_off));
        p_xfrm.children.push(XmlNode::Element(p_ext));
        sp_pr.children.push(XmlNode::Element(p_xfrm));
        let mut prst = XmlElement::new("a:prstGeom");
        prst.set_attr("prst", "rect");
        prst.children
            .push(XmlNode::Element(XmlElement::new("a:avLst")));
        sp_pr.children.push(XmlNode::Element(prst));
        pic.children.push(XmlNode::Element(sp_pr));

        ole_el.children.push(XmlNode::Element(pic));
        gdata.children.push(XmlNode::Element(ole_el));
        graphic.children.push(XmlNode::Element(gdata));
        gf.children.push(XmlNode::Element(graphic));

        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            sp_tree.children.push(XmlNode::Element(gf));
        }
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(gf_id)
    }

    pub fn extract_ole_objects(
        &self,
        slide_index: usize,
    ) -> Result<Vec<EmbeddedOleInfo>, EngineError> {
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        self.ensure_live_slide_doc(slide_index)?;
        let docs = self.live_slide_docs.borrow();
        let doc = docs
            .get(&slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
        let slide_rels = read_rels_map(&self.package, &slide_path);
        let sp_tree = match doc
            .root
            .find_child("cSld")
            .and_then(|c| c.find_child("spTree"))
        {
            Some(t) => t,
            None => return Ok(Vec::new()),
        };

        let mut list = Vec::new();
        for el in sp_tree.child_elements() {
            if el.local_name() != "graphicFrame" {
                continue;
            }
            let shape_id = el
                .find_child("nvGraphicFramePr")
                .and_then(|n| n.find_child("cNvPr"))
                .and_then(|c| c.attr_u32("id"))
                .unwrap_or(0);
            let (x, y, cx, cy) = parse_element_bounds(el).unwrap_or((0, 0, 0, 0));
            let gdata = match el
                .find_child("graphic")
                .and_then(|g| g.find_child("graphicData"))
            {
                Some(gd) => gd,
                None => continue,
            };
            let ole_el = match gdata.find_child("oleObj").or_else(|| {
                gdata
                    .effective_children()
                    .into_iter()
                    .find(|c| c.local_name() == "oleObj")
            }) {
                Some(o) => o,
                None => continue,
            };
            let name = ole_el.attr("name").unwrap_or("").to_string();
            let prog_id = ole_el.attr("progId").unwrap_or("Package").to_string();
            let show_as_icon = ole_el.attr_bool("showAsIcon").unwrap_or(false);
            let rid = match ole_el.attr("r:id").or_else(|| ole_el.attr("id")) {
                Some(r) => r,
                None => continue,
            };
            let part_path = match slide_rels.get(rid) {
                Some((_, tgt)) => tgt.clone(),
                None => continue,
            };
            let decoded_ole10 = self
                .package
                .get_part(&part_path)
                .and_then(|b| extract_cfbf_ole10_payload(&b));
            list.push(EmbeddedOleInfo {
                shape_id,
                name,
                kind: OleObjectKind::from_prog_id(&prog_id),
                prog_id,
                part_path,
                show_as_icon,
                x: Emu(x),
                y: Emu(y),
                cx: Emu(cx),
                cy: Emu(cy),
                decoded_ole10,
            });
        }
        Ok(list)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZOrderMoveKind {
    BringForward,
    SendBackward,
    BringToFront,
    SendToBack,
}

impl PresentationSession {
    pub fn reorder_shape_z_order(
        &mut self,
        slide_index: usize,
        shape_id: u32,
        mode: ZOrderMoveKind,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            let first_drawable = sp_tree
                .children
                .iter()
                .position(|n| match n {
                    XmlNode::Element(el) => matches!(
                        el.local_name(),
                        "sp" | "cxnSp" | "pic" | "graphicFrame" | "grpSp"
                    ),
                    XmlNode::Text(_) => false,
                })
                .unwrap_or(sp_tree.children.len());
            let cur_pos = sp_tree
                .children
                .iter()
                .position(|n| match n {
                    XmlNode::Element(el) => {
                        let nv = el
                            .find_child("nvSpPr")
                            .or_else(|| el.find_child("nvCxnSpPr"))
                            .or_else(|| el.find_child("nvPicPr"))
                            .or_else(|| el.find_child("nvGraphicFramePr"))
                            .or_else(|| el.find_child("nvGrpSpPr"));
                        nv.and_then(|x| x.find_child("cNvPr"))
                            .and_then(|c| c.attr_u32("id"))
                            == Some(shape_id)
                    }
                    XmlNode::Text(_) => false,
                })
                .ok_or(EngineError::ShapeNotFound(shape_id))?;

            let last_pos = sp_tree.children.len().saturating_sub(1);
            let target_pos = match mode {
                ZOrderMoveKind::BringForward => (cur_pos + 1).min(last_pos),
                ZOrderMoveKind::SendBackward => cur_pos.saturating_sub(1).max(first_drawable),
                ZOrderMoveKind::BringToFront => last_pos,
                ZOrderMoveKind::SendToBack => first_drawable,
            };
            if target_pos != cur_pos {
                let node = sp_tree.children.remove(cur_pos);
                sp_tree.children.insert(target_pos, node);
            }
        }
        let mut tx = PartTransaction::new();
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masters_layouts_placeholders_groups_ole_and_fit_text_roundtrip() {
        let mut sess = PresentationSession::new_widescreen_16x9().expect("new widescreen");
        let two_col = sess
            .create_standard_slide_layout(
                0,
                crate::StandardSlideLayoutKind::TwoContent,
                Some("Dual Pane"),
            )
            .expect("create layout");
        assert_eq!(two_col.placeholders.len(), 3);
        let found = sess.layout_by_name("Dual Pane").expect("find layout");
        assert_eq!(found.part_path, two_col.part_path);

        let s_idx = sess
            .add_slide_with_layout_info(&two_col, true)
            .expect("add slide from layout");
        sess.insert_placeholder_text(s_idx, 0, "Executive Overview")
            .expect("title ph");
        let body_sid = sess
            .insert_placeholder_text(
                s_idx,
                1,
                "Revenue grew 28% YoY across enterprise subscriptions and multi-region deployments.",
            )
            .expect("body ph");
        let fit = sess
            .fit_shape_text(s_idx, body_sid, "Calibri", 36.0, false, false)
            .expect("fit shape text");
        assert!(fit.chosen_size_hundredths_pt >= 1200);

        let one_px_png = encode_png_rgba(4, 2, &[PackedRgba::new(30, 120, 220, 255); 8]).unwrap();
        let pic_ph_id = sess
            .insert_placeholder_picture(s_idx, 2, &one_px_png, "png")
            .expect("pic ph");
        let (crop, _) = sess
            .get_picture_crop_and_mask(s_idx, pic_ph_id)
            .expect("get crop");
        assert!(crop.left_100k > 0 && crop.right_100k > 0);

        let sub_grp = GroupShapeBuilder::new("InnerBadge").add_preset_shape(
            PresetId::from_name_or_rect("ellipse"),
            Emu(1_000_000),
            Emu(1_000_000),
            Emu(457_200),
            Emu(457_200),
            Some(RgbColor {
                r: 0x10,
                g: 0xB9,
                b: 0x81,
            }),
            None,
            Some("OK".to_string()),
        );
        let root_grp = GroupShapeBuilder::new("OuterCard")
            .add_preset_shape(
                PresetId::from_name_or_rect("roundRect"),
                Emu(914_400),
                Emu(914_400),
                Emu(1_828_800),
                Emu(914_400),
                Some(RgbColor {
                    r: 0x1E,
                    g: 0x29,
                    b: 0x3B,
                }),
                None,
                None,
            )
            .add_nested_group(sub_grp);
        let gid = sess.add_group_shape(s_idx, &root_grp).expect("add group");
        let hier = sess.inspect_group_hierarchy(s_idx).expect("inspect group");
        assert_eq!(hier.len(), 1);
        assert_eq!(hier[0].children.len(), 2);
        let promoted = sess.ungroup_shape(s_idx, gid).expect("ungroup");
        assert_eq!(promoted.len(), 2);

        let ole_spec = OlePackageSpec::new(
            OleObjectKind::PdfDocument,
            "Architecture.pdf",
            b"%PDF-1.7 CleanRoom Spec".to_vec(),
        );
        sess.add_ole_object(
            s_idx,
            &ole_spec,
            None,
            [Emu(7_315_200), Emu(4_572_000), Emu(1_097_280), Emu(822_960)],
        )
        .expect("add ole");
        let oles = sess.extract_ole_objects(s_idx).expect("extract ole");
        assert_eq!(oles.len(), 1);
        assert_eq!(
            oles[0].decoded_ole10.as_ref().unwrap().data,
            b"%PDF-1.7 CleanRoom Spec"
        );
    }
}
