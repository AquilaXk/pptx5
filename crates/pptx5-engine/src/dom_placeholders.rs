use crate::dom_masters::{extract_placeholder_slots_from_doc, LayoutPlaceholderSlot};
use crate::{
    append_slide_relationship, decode_image_rgba, find_related_by_suffix, find_shape_recursive_mut,
    read_rels_map, sha1_digest_20, ChartSpec, EditCommand, Emu, EngineError, PartTransaction,
    PresentationSession, PresetId, RichTextBodySpec, TableSpec, UndoEntry,
};
use pptx5_layout::{
    fit_paragraphs_font_size_hundredths_pt, FitParagraphSpec, FitTextResult, FitTextSpec,
};
use pptx5_model::CropRectPct;
use pptx5_opc::OpcPackage;
use pptx5_xml::{canonicalize_ooxml_element, parse_xml, serialize_xml, XmlElement, XmlNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlaceholderKind {
    Title,
    CenteredTitle,
    Subtitle,
    Body,
    Object,
    Chart,
    Table,
    ClipArt,
    Diagram,
    Media,
    SlideImage,
    Picture,
    Date,
    SlideNumber,
    Footer,
    Header,
    VerticalObject,
    VerticalTitle,
}

impl PlaceholderKind {
    pub fn from_ooxml(ph_type: Option<&str>, orient: Option<&str>) -> Self {
        let is_vert = orient.is_some_and(|o| o.eq_ignore_ascii_case("vert"));
        match ph_type.unwrap_or("obj").trim() {
            "title" if is_vert => Self::VerticalTitle,
            "title" => Self::Title,
            "ctrTitle" => Self::CenteredTitle,
            "subTitle" => Self::Subtitle,
            "body" if is_vert => Self::VerticalObject,
            "body" => Self::Body,
            "obj" if is_vert => Self::VerticalObject,
            "obj" => Self::Object,
            "chart" => Self::Chart,
            "tbl" => Self::Table,
            "clipArt" => Self::ClipArt,
            "dgm" => Self::Diagram,
            "media" => Self::Media,
            "sldImg" => Self::SlideImage,
            "pic" => Self::Picture,
            "dt" => Self::Date,
            "sldNum" => Self::SlideNumber,
            "ftr" => Self::Footer,
            "hdr" => Self::Header,
            _ => Self::Object,
        }
    }

    pub fn ooxml_type_str(self) -> &'static str {
        match self {
            Self::Title | Self::VerticalTitle => "title",
            Self::CenteredTitle => "ctrTitle",
            Self::Subtitle => "subTitle",
            Self::Body => "body",
            Self::Object | Self::VerticalObject => "obj",
            Self::Chart => "chart",
            Self::Table => "tbl",
            Self::ClipArt => "clipArt",
            Self::Diagram => "dgm",
            Self::Media => "media",
            Self::SlideImage => "sldImg",
            Self::Picture => "pic",
            Self::Date => "dt",
            Self::SlideNumber => "sldNum",
            Self::Footer => "ftr",
            Self::Header => "hdr",
        }
    }

    pub fn is_vertical(self) -> bool {
        matches!(self, Self::VerticalObject | Self::VerticalTitle)
    }

    pub fn accepts_picture_insertion(self) -> bool {
        matches!(
            self,
            Self::Picture | Self::Object | Self::ClipArt | Self::VerticalObject | Self::SlideImage
        )
    }

    pub fn accepts_table_insertion(self) -> bool {
        matches!(self, Self::Table | Self::Object | Self::VerticalObject)
    }

    pub fn accepts_chart_insertion(self) -> bool {
        matches!(self, Self::Chart | Self::Object | Self::VerticalObject)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlidePlaceholderInfo {
    pub shape_id: u32,
    pub shape_name: String,
    pub element_tag: String,
    pub kind: PlaceholderKind,
    pub ph_idx: u32,
    pub orient: Option<String>,
    pub sz_hint: Option<String>,
    pub resolved_x: Emu,
    pub resolved_y: Emu,
    pub resolved_cx: Emu,
    pub resolved_cy: Emu,
    pub has_explicit_xfrm: bool,
    pub current_text: String,
}

fn slot_type_compatible(ph_type: &str, cand_type: &str) -> bool {
    if cand_type.eq_ignore_ascii_case(ph_type) {
        return true;
    }
    let fam = |t: &str| match t {
        "title" | "ctrTitle" => 1u8,
        "body" | "obj" | "subTitle" | "pic" | "tbl" | "chart" | "dgm" | "media" | "clipArt" => 2,
        "dt" => 3,
        "ftr" => 4,
        "sldNum" => 5,
        "hdr" => 6,
        _ => 0,
    };
    let f1 = fam(ph_type);
    f1 != 0 && f1 == fam(cand_type)
}

fn match_inherited_slot<'a>(
    slots: &'a [LayoutPlaceholderSlot],
    ph_type: &str,
    ph_idx: u32,
) -> Option<&'a LayoutPlaceholderSlot> {
    if ph_idx > 0 {
        if let Some(exact_idx) = slots
            .iter()
            .find(|s| s.ph_idx == ph_idx && slot_type_compatible(ph_type, &s.ph_type))
        {
            return Some(exact_idx);
        }
    }
    if let Some(exact_type) = slots
        .iter()
        .find(|s| s.ph_type.eq_ignore_ascii_case(ph_type) && (ph_idx == 0 || s.ph_idx == ph_idx))
    {
        return Some(exact_type);
    }
    if ph_type == "title" || ph_type == "ctrTitle" {
        if let Some(any_title) = slots
            .iter()
            .find(|s| s.ph_type == "title" || s.ph_type == "ctrTitle")
        {
            return Some(any_title);
        }
    }
    if ph_type == "body" || ph_type == "obj" || ph_type == "subTitle" {
        if let Some(any_body) = slots
            .iter()
            .find(|s| s.ph_type == "body" || s.ph_type == "obj" || s.ph_type == "subTitle")
        {
            return Some(any_body);
        }
    }
    None
}

fn fallback_bounds_for_kind(
    kind: PlaceholderKind,
    slide_w: Emu,
    slide_h: Emu,
) -> (Emu, Emu, Emu, Emu) {
    let mx = Emu((slide_w.0 / 14).max(457_200));
    let uw = Emu((slide_w.0 - mx.0 * 2).max(914_400));
    match kind {
        PlaceholderKind::Title | PlaceholderKind::VerticalTitle => (
            mx,
            Emu((slide_h.0 / 12).max(365_760)),
            uw,
            Emu((slide_h.0 / 6).max(822_960)),
        ),
        PlaceholderKind::CenteredTitle => (
            mx,
            Emu((slide_h.0 * 3 / 10).max(457_200)),
            uw,
            Emu((slide_h.0 * 3 / 10).max(1_097_280)),
        ),
        PlaceholderKind::Subtitle => (
            Emu(mx.0 + uw.0 / 10),
            Emu((slide_h.0 * 62 / 100).max(914_400)),
            Emu(uw.0 * 4 / 5),
            Emu((slide_h.0 / 5).max(731_520)),
        ),
        PlaceholderKind::Date => (
            mx,
            Emu((slide_h.0 * 90 / 100).max(457_200)),
            Emu((uw.0 / 4).max(914_400)),
            Emu(365_760),
        ),
        PlaceholderKind::Footer => (
            Emu(mx.0 + uw.0 / 3),
            Emu((slide_h.0 * 90 / 100).max(457_200)),
            Emu((uw.0 / 3).max(914_400)),
            Emu(365_760),
        ),
        PlaceholderKind::SlideNumber => (
            Emu(mx.0 + uw.0 * 3 / 4),
            Emu((slide_h.0 * 90 / 100).max(457_200)),
            Emu((uw.0 / 4).max(685_800)),
            Emu(365_760),
        ),
        PlaceholderKind::Header => (mx, Emu(182_880), Emu((uw.0 / 3).max(914_400)), Emu(365_760)),
        _ => {
            let y0 = (slide_h.0 / 12).max(365_760) + (slide_h.0 / 6).max(822_960) + 182_880;
            let h0 = (slide_h.0 - y0 - (slide_h.0 / 10).max(457_200)).max(914_400);
            (mx, Emu(y0), uw, Emu(h0))
        }
    }
}

fn collect_plain_text_from_txbody(sp: &XmlElement) -> String {
    let tx = match sp.find_child("txBody") {
        Some(t) => t,
        None => return String::new(),
    };
    let mut lines = Vec::new();
    for p in tx.child_elements() {
        if p.local_name() != "p" {
            continue;
        }
        let mut buf = String::new();
        for node in p.child_elements() {
            match node.local_name() {
                "r" | "fld" => {
                    if let Some(t) = node.find_child("t") {
                        buf.push_str(&t.text_content());
                    }
                }
                "br" => buf.push('\n'),
                _ => {}
            }
        }
        lines.push(buf);
    }
    lines.join("\n")
}

pub fn compute_aspect_fill_crop_pct(
    image_w: u32,
    image_h: u32,
    box_cx: Emu,
    box_cy: Emu,
) -> CropRectPct {
    if image_w == 0 || image_h == 0 || box_cx.0 <= 0 || box_cy.0 <= 0 {
        return CropRectPct::default();
    }
    let img_aspect = (image_w as f64) / (image_h as f64);
    let box_aspect = (box_cx.0 as f64) / (box_cy.0 as f64);
    if (img_aspect - box_aspect).abs() < 1e-4 {
        return CropRectPct::default();
    }
    if img_aspect > box_aspect {
        let visible_ratio = (box_aspect / img_aspect).clamp(0.0, 1.0);
        let trim_each = ((1.0 - visible_ratio) * 0.5 * 100_000.0).round() as i32;
        CropRectPct {
            left_100k: trim_each,
            top_100k: 0,
            right_100k: trim_each,
            bottom_100k: 0,
        }
    } else {
        let visible_ratio = (img_aspect / box_aspect).clamp(0.0, 1.0);
        let trim_each = ((1.0 - visible_ratio) * 0.5 * 100_000.0).round() as i32;
        CropRectPct {
            left_100k: 0,
            top_100k: trim_each,
            right_100k: 0,
            bottom_100k: trim_each,
        }
    }
}

fn ensure_default_ct_for_media(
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

fn write_dedup_image_to_pkg(
    pkg: &OpcPackage,
    tx: &mut PartTransaction,
    bytes: &[u8],
    ext: &str,
) -> Result<String, EngineError> {
    let clean_ext = ext.trim_start_matches('.').to_ascii_lowercase();
    let digest = sha1_digest_20(bytes);
    for existing in pkg.part_names() {
        if existing.starts_with("ppt/media/") {
            if let Some(eb) = tx.read_current(pkg, existing) {
                if sha1_digest_20(&eb) == digest {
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
        "webp" => "image/webp",
        "emf" => "image/x-emf",
        "wmf" => "image/x-wmf",
        _ => "application/octet-stream",
    };
    ensure_default_ct_for_media(pkg, tx, &clean_ext, mime)?;
    tx.write_part(pkg, &media_path, bytes.to_vec());
    Ok(media_path)
}

impl PresentationSession {
    pub fn slide_placeholders(
        &self,
        slide_index: usize,
    ) -> Result<Vec<SlidePlaceholderInfo>, EngineError> {
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        self.ensure_live_slide_doc(slide_index)?;
        let slide_doc = self
            .live_slide_docs
            .borrow()
            .get(&slide_index)
            .cloned()
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;

        let slide_rels = read_rels_map(&self.package, &slide_path);
        let layout_path = find_related_by_suffix(&slide_rels, "/slideLayout");
        let layout_doc = layout_path
            .as_deref()
            .and_then(|p| self.package.get_part_str(p).ok())
            .and_then(|s| parse_xml(s).ok());
        let layout_slots = layout_doc
            .as_ref()
            .map(extract_placeholder_slots_from_doc)
            .unwrap_or_default();

        let master_path = layout_path
            .as_deref()
            .map(|lp| read_rels_map(&self.package, lp))
            .and_then(|lr| find_related_by_suffix(&lr, "/slideMaster"));
        let master_slots = master_path
            .as_deref()
            .and_then(|mp| self.package.get_part_str(mp).ok())
            .and_then(|s| parse_xml(s).ok())
            .map(|d| extract_placeholder_slots_from_doc(&d))
            .unwrap_or_default();

        let mut infos = Vec::new();
        let sp_tree = match slide_doc
            .root
            .find_child("cSld")
            .and_then(|c| c.find_child("spTree"))
        {
            Some(t) => t,
            None => return Ok(infos),
        };

        for el in sp_tree.child_elements() {
            let tag = el.local_name().to_string();
            let nv_parent = match tag.as_str() {
                "sp" => el.find_child("nvSpPr"),
                "pic" => el.find_child("nvPicPr"),
                "graphicFrame" => el.find_child("nvGraphicFramePr"),
                _ => None,
            };
            let nv_parent = match nv_parent {
                Some(n) => n,
                None => continue,
            };
            let ph_el = match nv_parent
                .find_child("nvPr")
                .and_then(|np| np.find_child("ph"))
            {
                Some(p) => p,
                None => continue,
            };
            let cnv = nv_parent.find_child("cNvPr");
            let shape_id = cnv.and_then(|c| c.attr_u32("id")).unwrap_or(0);
            let shape_name = cnv.and_then(|c| c.attr("name")).unwrap_or("").to_string();
            let raw_type = ph_el.attr("type");
            let ph_idx = ph_el.attr_u32("idx").unwrap_or(0);
            let orient = ph_el.attr("orient").map(|s| s.to_string());
            let sz_hint = ph_el.attr("sz").map(|s| s.to_string());

            let lay_match = match_inherited_slot(&layout_slots, raw_type.unwrap_or("obj"), ph_idx);
            let effective_type = raw_type
                .map(|s| s.to_string())
                .or_else(|| lay_match.map(|l| l.ph_type.clone()))
                .unwrap_or_else(|| "obj".to_string());
            let effective_orient = orient
                .clone()
                .or_else(|| lay_match.and_then(|l| l.orient.clone()));
            let kind = PlaceholderKind::from_ooxml(
                Some(effective_type.as_str()),
                effective_orient.as_deref(),
            );

            let mas_match = match_inherited_slot(&master_slots, &effective_type, ph_idx);
            let xfrm = el
                .find_child("spPr")
                .and_then(|pr| pr.find_child("xfrm"))
                .or_else(|| el.find_child("xfrm"));
            let explicit_off = xfrm
                .and_then(|xf| xf.find_child("off"))
                .and_then(|o| Some((Emu(o.attr_i64("x")?), Emu(o.attr_i64("y")?))));
            let explicit_ext = xfrm
                .and_then(|xf| xf.find_child("ext"))
                .and_then(|e| Some((Emu(e.attr_i64("cx")?), Emu(e.attr_i64("cy")?))));
            let has_explicit_xfrm = explicit_off.is_some() && explicit_ext.is_some();

            let (fb_x, fb_y, fb_cx, fb_cy) =
                fallback_bounds_for_kind(kind, self.slide_width, self.slide_height);
            let resolved_x = explicit_off
                .map(|p| p.0)
                .or_else(|| lay_match.and_then(|l| l.x))
                .or_else(|| mas_match.and_then(|m| m.x))
                .unwrap_or(fb_x);
            let resolved_y = explicit_off
                .map(|p| p.1)
                .or_else(|| lay_match.and_then(|l| l.y))
                .or_else(|| mas_match.and_then(|m| m.y))
                .unwrap_or(fb_y);
            let resolved_cx = explicit_ext
                .map(|p| p.0)
                .or_else(|| lay_match.and_then(|l| l.cx))
                .or_else(|| mas_match.and_then(|m| m.cx))
                .unwrap_or(fb_cx);
            let resolved_cy = explicit_ext
                .map(|p| p.1)
                .or_else(|| lay_match.and_then(|l| l.cy))
                .or_else(|| mas_match.and_then(|m| m.cy))
                .unwrap_or(fb_cy);

            infos.push(SlidePlaceholderInfo {
                shape_id,
                shape_name,
                element_tag: tag,
                kind,
                ph_idx,
                orient: effective_orient,
                sz_hint,
                resolved_x,
                resolved_y,
                resolved_cx,
                resolved_cy,
                has_explicit_xfrm,
                current_text: collect_plain_text_from_txbody(el),
            });
        }
        Ok(infos)
    }

    pub fn placeholder_by_idx(
        &self,
        slide_index: usize,
        ph_idx: u32,
    ) -> Result<Option<SlidePlaceholderInfo>, EngineError> {
        let list = self.slide_placeholders(slide_index)?;
        if let Some(found) = list.iter().find(|p| p.ph_idx == ph_idx) {
            return Ok(Some(found.clone()));
        }
        if ph_idx == 0 {
            if let Some(title_ph) = list.iter().find(|p| {
                matches!(
                    p.kind,
                    PlaceholderKind::Title
                        | PlaceholderKind::CenteredTitle
                        | PlaceholderKind::VerticalTitle
                )
            }) {
                return Ok(Some(title_ph.clone()));
            }
        }
        Ok(None)
    }

    pub fn clone_layout_placeholders_to_slide(
        &mut self,
        slide_index: usize,
    ) -> Result<Vec<u32>, EngineError> {
        self.flush_dirty_slide_docs();
        let layout_info = match self.slide_layout_of_slide(slide_index)? {
            Some(l) => l,
            None => return Ok(Vec::new()),
        };
        let existing = self.slide_placeholders(slide_index)?;
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();

        let mut next_id = self.next_shape_id_on_slide(slide_index)?;
        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        let mut created_ids = Vec::new();
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;

            for slot in &layout_info.placeholders {
                if matches!(slot.ph_type.as_str(), "dt" | "ftr" | "sldNum" | "hdr") {
                    continue;
                }
                let already_present = existing.iter().any(|e| {
                    (slot.ph_idx > 0 && e.ph_idx == slot.ph_idx)
                        || (slot.ph_idx == 0
                            && e.ph_idx == 0
                            && e.kind.ooxml_type_str() == slot.ph_type)
                });
                if already_present {
                    continue;
                }

                let mut sp = XmlElement::new("p:sp");
                let mut nv = XmlElement::new("p:nvSpPr");
                let mut cnv = XmlElement::new("p:cNvPr");
                cnv.set_attr("id", next_id.to_string());
                cnv.set_attr(
                    "name",
                    if slot.shape_name.is_empty() {
                        format!("Placeholder {}", next_id)
                    } else {
                        slot.shape_name.clone()
                    },
                );
                nv.children.push(XmlNode::Element(cnv));
                let mut cnv_sp = XmlElement::new("p:cNvSpPr");
                let mut locks = XmlElement::new("a:spLocks");
                locks.set_attr("noGrp", "1");
                cnv_sp.children.push(XmlNode::Element(locks));
                nv.children.push(XmlNode::Element(cnv_sp));

                let mut nv_pr = XmlElement::new("p:nvPr");
                let mut ph = XmlElement::new("p:ph");
                if !slot.ph_type.is_empty() {
                    ph.set_attr("type", slot.ph_type.clone());
                }
                if slot.ph_idx > 0 {
                    ph.set_attr("idx", slot.ph_idx.to_string());
                }
                if let Some(ref or_v) = slot.orient {
                    ph.set_attr("orient", or_v.clone());
                }
                if let Some(ref sz_v) = slot.sz_hint {
                    ph.set_attr("sz", sz_v.clone());
                }
                nv_pr.children.push(XmlNode::Element(ph));
                nv.children.push(XmlNode::Element(nv_pr));
                sp.children.push(XmlNode::Element(nv));

                sp.children
                    .push(XmlNode::Element(XmlElement::new("p:spPr")));
                let mut tx_body = XmlElement::new("p:txBody");
                tx_body
                    .children
                    .push(XmlNode::Element(XmlElement::new("a:bodyPr")));
                tx_body
                    .children
                    .push(XmlNode::Element(XmlElement::new("a:lstStyle")));
                let mut p = XmlElement::new("a:p");
                let mut end_rpr = XmlElement::new("a:endParaRPr");
                end_rpr.set_attr("lang", "en-US");
                p.children.push(XmlNode::Element(end_rpr));
                tx_body.children.push(XmlNode::Element(p));
                sp.children.push(XmlNode::Element(tx_body));

                canonicalize_ooxml_element(&mut sp);
                sp_tree.children.push(XmlNode::Element(sp));
                created_ids.push(next_id);
                next_id += 1;
            }
        }

        if !created_ids.is_empty() {
            let mut tx = PartTransaction::new();
            tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
            let committed = tx.finish(&mut self.package);
            for snap in &committed {
                self.invalidate_part_cache(&snap.part_path);
            }
            self.push_undo_entry(UndoEntry::Parts(committed));
            self.redo_stack.clear();
        }
        Ok(created_ids)
    }

    pub fn insert_placeholder_text(
        &mut self,
        slide_index: usize,
        ph_idx: u32,
        text: &str,
    ) -> Result<u32, EngineError> {
        let ph = match self.placeholder_by_idx(slide_index, ph_idx)? {
            Some(p) => p,
            None => {
                self.clone_layout_placeholders_to_slide(slide_index)?;
                self.placeholder_by_idx(slide_index, ph_idx)?
                    .ok_or(EngineError::MissingStructure("placeholder idx not found"))?
            }
        };
        self.apply(EditCommand::SetShapeText {
            slide_index,
            shape_id: ph.shape_id,
            text: text.to_string(),
        })?;
        Ok(ph.shape_id)
    }

    pub fn insert_placeholder_rich_text(
        &mut self,
        slide_index: usize,
        ph_idx: u32,
        spec: RichTextBodySpec,
    ) -> Result<u32, EngineError> {
        let ph = match self.placeholder_by_idx(slide_index, ph_idx)? {
            Some(p) => p,
            None => {
                self.clone_layout_placeholders_to_slide(slide_index)?;
                self.placeholder_by_idx(slide_index, ph_idx)?
                    .ok_or(EngineError::MissingStructure("placeholder idx not found"))?
            }
        };
        self.apply(EditCommand::SetShapeRichText {
            slide_index,
            shape_id: ph.shape_id,
            spec,
        })?;
        Ok(ph.shape_id)
    }

    pub fn insert_placeholder_picture(
        &mut self,
        slide_index: usize,
        ph_idx: u32,
        image_bytes: &[u8],
        ext: &str,
    ) -> Result<u32, EngineError> {
        let ph = match self.placeholder_by_idx(slide_index, ph_idx)? {
            Some(p) => p,
            None => {
                self.clone_layout_placeholders_to_slide(slide_index)?;
                self.placeholder_by_idx(slide_index, ph_idx)?
                    .ok_or(EngineError::MissingStructure("placeholder idx not found"))?
            }
        };
        if !ph.kind.accepts_picture_insertion() {
            return Err(EngineError::MissingStructure(
                "placeholder type does not accept picture insertion",
            ));
        }

        let crop = match decode_image_rgba(image_bytes) {
            Some(dec) => {
                compute_aspect_fill_crop_pct(dec.width, dec.height, ph.resolved_cx, ph.resolved_cy)
            }
            None => CropRectPct::default(),
        };

        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut tx = PartTransaction::new();
        let media_path = write_dedup_image_to_pkg(&self.package, &mut tx, image_bytes, ext)?;
        let fname = media_path.rsplit('/').next().unwrap_or("image1.png");
        let mut live_rels = read_rels_map(&self.package, &slide_path);
        let rid = append_slide_relationship(
            &self.package,
            &mut tx,
            &slide_path,
            &mut live_rels,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image",
            &format!("../media/{}", fname),
            &media_path,
        )?;

        let mut pic = XmlElement::new("p:pic");
        let mut nv_pic = XmlElement::new("p:nvPicPr");
        let mut cnv = XmlElement::new("p:cNvPr");
        cnv.set_attr("id", ph.shape_id.to_string());
        cnv.set_attr(
            "name",
            if ph.shape_name.is_empty() {
                format!("Picture Placeholder {}", ph.shape_id)
            } else {
                ph.shape_name.clone()
            },
        );
        nv_pic.children.push(XmlNode::Element(cnv));
        let mut cnv_pic_pr = XmlElement::new("p:cNvPicPr");
        let mut pic_locks = XmlElement::new("a:picLocks");
        pic_locks.set_attr("noGrp", "1");
        pic_locks.set_attr("noChangeAspect", "1");
        cnv_pic_pr.children.push(XmlNode::Element(pic_locks));
        nv_pic.children.push(XmlNode::Element(cnv_pic_pr));

        let mut nv_pr = XmlElement::new("p:nvPr");
        let mut ph_tag = XmlElement::new("p:ph");
        ph_tag.set_attr("type", ph.kind.ooxml_type_str());
        if ph.ph_idx > 0 {
            ph_tag.set_attr("idx", ph.ph_idx.to_string());
        }
        nv_pr.children.push(XmlNode::Element(ph_tag));
        nv_pic.children.push(XmlNode::Element(nv_pr));
        pic.children.push(XmlNode::Element(nv_pic));

        let mut blip_fill = XmlElement::new("p:blipFill");
        let mut blip = XmlElement::new("a:blip");
        blip.set_attr("r:embed", rid);
        blip_fill.children.push(XmlNode::Element(blip));
        if crop.left_100k != 0
            || crop.top_100k != 0
            || crop.right_100k != 0
            || crop.bottom_100k != 0
        {
            let mut src_rect = XmlElement::new("a:srcRect");
            if crop.left_100k != 0 {
                src_rect.set_attr("l", crop.left_100k.to_string());
            }
            if crop.top_100k != 0 {
                src_rect.set_attr("t", crop.top_100k.to_string());
            }
            if crop.right_100k != 0 {
                src_rect.set_attr("r", crop.right_100k.to_string());
            }
            if crop.bottom_100k != 0 {
                src_rect.set_attr("b", crop.bottom_100k.to_string());
            }
            blip_fill.children.push(XmlNode::Element(src_rect));
        }
        let mut stretch = XmlElement::new("a:stretch");
        stretch
            .children
            .push(XmlNode::Element(XmlElement::new("a:fillRect")));
        blip_fill.children.push(XmlNode::Element(stretch));
        pic.children.push(XmlNode::Element(blip_fill));

        let mut sp_pr = XmlElement::new("p:spPr");
        let mut xfrm = XmlElement::new("a:xfrm");
        let mut off = XmlElement::new("a:off");
        off.set_attr("x", ph.resolved_x.0.to_string());
        off.set_attr("y", ph.resolved_y.0.to_string());
        let mut ext_el = XmlElement::new("a:ext");
        ext_el.set_attr("cx", ph.resolved_cx.0.to_string());
        ext_el.set_attr("cy", ph.resolved_cy.0.to_string());
        xfrm.children.push(XmlNode::Element(off));
        xfrm.children.push(XmlNode::Element(ext_el));
        sp_pr.children.push(XmlNode::Element(xfrm));
        let mut prst = XmlElement::new("a:prstGeom");
        prst.set_attr("prst", PresetId::RECT.as_str());
        prst.children
            .push(XmlNode::Element(XmlElement::new("a:avLst")));
        sp_pr.children.push(XmlNode::Element(prst));
        pic.children.push(XmlNode::Element(sp_pr));

        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            let target = find_shape_recursive_mut(sp_tree, ph.shape_id)
                .ok_or(EngineError::ShapeNotFound(ph.shape_id))?;
            *target = pic;
        }
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(ph.shape_id)
    }

    pub fn insert_placeholder_table(
        &mut self,
        slide_index: usize,
        ph_idx: u32,
        mut spec: TableSpec,
    ) -> Result<u32, EngineError> {
        let ph = match self.placeholder_by_idx(slide_index, ph_idx)? {
            Some(p) => p,
            None => {
                self.clone_layout_placeholders_to_slide(slide_index)?;
                self.placeholder_by_idx(slide_index, ph_idx)?
                    .ok_or(EngineError::MissingStructure("placeholder idx not found"))?
            }
        };
        if !ph.kind.accepts_table_insertion() {
            return Err(EngineError::MissingStructure(
                "placeholder type does not accept table insertion",
            ));
        }
        spec.x = ph.resolved_x;
        spec.y = ph.resolved_y;
        let col_count = spec.col_widths.len().max(1);
        let total_w: i64 = spec.col_widths.iter().map(|e| e.0).sum();
        if total_w <= 0 {
            let each_w = Emu((ph.resolved_cx.0 / (col_count as i64)).max(91_440));
            spec.col_widths = vec![each_w; col_count];
        } else {
            let scale = (ph.resolved_cx.0 as f64) / (total_w as f64);
            for w in &mut spec.col_widths {
                w.0 = ((w.0 as f64) * scale).round().max(91_440.0) as i64;
            }
        }
        self.delete_shape(slide_index, ph.shape_id)?;
        self.apply(EditCommand::AddTable {
            slide_index,
            shape_id: ph.shape_id,
            spec,
        })?;
        Ok(ph.shape_id)
    }

    pub fn insert_placeholder_chart(
        &mut self,
        slide_index: usize,
        ph_idx: u32,
        mut spec: ChartSpec,
    ) -> Result<u32, EngineError> {
        let ph = match self.placeholder_by_idx(slide_index, ph_idx)? {
            Some(p) => p,
            None => {
                self.clone_layout_placeholders_to_slide(slide_index)?;
                self.placeholder_by_idx(slide_index, ph_idx)?
                    .ok_or(EngineError::MissingStructure("placeholder idx not found"))?
            }
        };
        if !ph.kind.accepts_chart_insertion() {
            return Err(EngineError::MissingStructure(
                "placeholder type does not accept chart insertion",
            ));
        }
        spec.x = ph.resolved_x;
        spec.y = ph.resolved_y;
        spec.cx = ph.resolved_cx;
        spec.cy = ph.resolved_cy;
        self.delete_shape(slide_index, ph.shape_id)?;
        self.apply(EditCommand::AddChart {
            slide_index,
            shape_id: ph.shape_id,
            spec,
        })?;
        Ok(ph.shape_id)
    }

    pub fn fit_shape_text(
        &mut self,
        slide_index: usize,
        shape_id: u32,
        font_family: &str,
        max_size_pt: f64,
        bold: bool,
        italic: bool,
    ) -> Result<FitTextResult, EngineError> {
        let resolved = self.resolve_slide(slide_index)?;
        let node = resolved
            .nodes
            .iter()
            .find(|n| n.id == shape_id)
            .ok_or(EngineError::ShapeNotFound(shape_id))?;
        let box_cx = node.local_xfrm.cx;
        let box_cy = node.local_xfrm.cy;

        self.ensure_live_slide_doc(slide_index)?;
        let paragraphs: Vec<FitParagraphSpec> = {
            let docs = self.live_slide_docs.borrow();
            let doc = docs
                .get(&slide_index)
                .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
            let sp_tree = doc
                .root
                .find_child("cSld")
                .and_then(|c| c.find_child("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            let el = crate::find_shape_recursive_ref(sp_tree, shape_id)
                .ok_or(EngineError::ShapeNotFound(shape_id))?;
            let plain = collect_plain_text_from_txbody(el);
            plain
                .split('\n')
                .map(|s| FitParagraphSpec::plain(s.to_string()))
                .collect()
        };

        let fit_spec = FitTextSpec::new(font_family, box_cx, box_cy)
            .font_bounds_pt(4.0, max_size_pt.max(4.0))
            .bold(bold)
            .italic(italic);
        let fit_res = {
            let mut reg = self.font_registry.borrow_mut();
            fit_paragraphs_font_size_hundredths_pt(&paragraphs, &fit_spec, &mut reg)
        };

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
            let sp = find_shape_recursive_mut(sp_tree, shape_id)
                .ok_or(EngineError::ShapeNotFound(shape_id))?;
            if let Some(tx_body) = sp.find_child_mut("txBody") {
                if let Some(body_pr) = tx_body.find_child_mut("bodyPr") {
                    body_pr.children.retain(|n| match n {
                        XmlNode::Element(e) => {
                            !matches!(e.local_name(), "normAutofit" | "spAutoFit")
                        }
                        _ => true,
                    });
                    body_pr
                        .children
                        .push(XmlNode::Element(XmlElement::new("a:noAutofit")));
                }
                let sz_str = fit_res.chosen_size_hundredths_pt.to_string();
                let b_val = if bold { "1" } else { "0" };
                let i_val = if italic { "1" } else { "0" };
                for child in &mut tx_body.children {
                    if let XmlNode::Element(p) = child {
                        if p.local_name() == "p" {
                            for run_node in &mut p.children {
                                if let XmlNode::Element(r) = run_node {
                                    if r.local_name() == "r" {
                                        if r.find_child("rPr").is_none() {
                                            r.children.insert(
                                                0,
                                                XmlNode::Element(XmlElement::new("a:rPr")),
                                            );
                                        }
                                        if let Some(rpr) = r.find_child_mut("rPr") {
                                            rpr.set_attr("sz", sz_str.clone());
                                            rpr.set_attr("b", b_val);
                                            rpr.set_attr("i", i_val);
                                            rpr.children.retain(|n| match n {
                                                XmlNode::Element(e) => e.local_name() != "latin",
                                                _ => true,
                                            });
                                            let mut lat = XmlElement::new("a:latin");
                                            lat.set_attr("typeface", font_family);
                                            rpr.children.push(XmlNode::Element(lat));
                                            canonicalize_ooxml_element(rpr);
                                        }
                                    }
                                }
                            }
                        }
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

        Ok(fit_res)
    }
}
