#![forbid(unsafe_code)]
//! EasyOffice Integration Parity Extensions (`P1-4`):
//! - Modern Office 365 / PowerPoint 2021 Threaded Comments (`p188:cmLst`, `p188:authorLst`)
//! - Presentation & Slide Drawing Guides (`p:guideLst` / `p:sldGuideLst` in `viewProps.xml`)
//! - Shape Rotation (`60,000ths` degree) & Horizontal/Vertical Flip (`flipH`, `flipV`) Editing APIs
//! - Slide Solid & Linear-Gradient Background Authoring APIs with Undo/Redo support

use crate::{
    append_slide_relationship, find_related_by_suffix, find_shape_recursive_mut,
    find_shape_recursive_ref, read_rels_map, Emu, EngineError, PartTransaction,
    PresentationSession, RgbColor, UndoEntry,
};
use pptx5_opc::OpcPackage;
use pptx5_xml::{
    canonicalize_ooxml_element, parse_xml, serialize_xml, XmlDocument, XmlElement, XmlNode,
};
use std::collections::BTreeMap;

const REL_MODERN_COMMENTS: &str =
    "http://schemas.microsoft.com/office/2018/10/relationships/comments";
const REL_MODERN_AUTHORS: &str =
    "http://schemas.microsoft.com/office/2018/10/relationships/authors";
const REL_VIEW_PROPS: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/viewProps";
const CT_MODERN_COMMENTS: &str = "application/vnd.ms-powerpoint.comments+xml";
const CT_MODERN_AUTHORS: &str = "application/vnd.ms-powerpoint.authors+xml";
const CT_VIEW_PROPS: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.viewProps+xml";
const NS_P188: &str = "http://schemas.microsoft.com/office/powerpoint/2018/8/main";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModernCommentReply {
    pub id_guid: String,
    pub author_id: String,
    pub created_iso: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModernCommentThread {
    pub id_guid: String,
    pub author_id: String,
    pub author_name: String,
    pub created_iso: String,
    pub resolved: bool,
    pub pos_x_emu: i64,
    pub pos_y_emu: i64,
    pub text: String,
    pub replies: Vec<ModernCommentReply>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuideOrientation {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrawingGuide {
    pub orientation: GuideOrientation,
    /// Position in OOXML drawing units (`1/8 pt = 1,587.5 EMU`).
    pub pos_eighths_pt: i32,
}

impl DrawingGuide {
    pub fn from_emu(orientation: GuideOrientation, pos: Emu) -> Self {
        Self {
            orientation,
            pos_eighths_pt: ((pos.0 as f64) / 1587.5).round() as i32,
        }
    }

    pub fn to_emu(self) -> Emu {
        Emu(((self.pos_eighths_pt as f64) * 1587.5).round() as i64)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ShapeTransformOrient {
    pub rotation_60k: i32,
    pub flip_h: bool,
    pub flip_v: bool,
}

impl ShapeTransformOrient {
    pub fn from_degrees(deg: f64, flip_h: bool, flip_v: bool) -> Self {
        Self {
            rotation_60k: (deg * 60_000.0).round() as i32,
            flip_h,
            flip_v,
        }
    }

    pub fn degrees(self) -> f64 {
        (self.rotation_60k as f64) / 60_000.0
    }
}

fn ensure_override_in_ct(
    pkg: &OpcPackage,
    tx: &mut PartTransaction,
    part_path: &str,
    mime: &str,
) -> Result<(), EngineError> {
    let ct_path = "[Content_Types].xml";
    let raw = match tx.read_current(pkg, ct_path) {
        Some(b) => b.into_owned(),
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

fn extract_modern_tx_body(cm_el: &XmlElement) -> String {
    if let Some(tx_body) = cm_el.find_child("txBody") {
        let mut paras = Vec::new();
        for p in tx_body.child_elements().filter(|e| e.local_name() == "p") {
            let mut buf = String::new();
            for r in p.child_elements() {
                if r.local_name() == "r" || r.local_name() == "fld" {
                    if let Some(t) = r.find_child("t") {
                        buf.push_str(&t.text_content());
                    }
                } else if r.local_name() == "br" {
                    buf.push('\n');
                }
            }
            paras.push(buf);
        }
        return paras.join("\n");
    }
    String::new()
}

fn build_modern_tx_body(text: &str) -> XmlElement {
    let mut tx_body = XmlElement::new("p188:txBody");
    tx_body
        .children
        .push(XmlNode::Element(XmlElement::new("a:bodyPr")));
    tx_body
        .children
        .push(XmlNode::Element(XmlElement::new("a:lstStyle")));
    for line in text.split('\n') {
        let mut p = XmlElement::new("a:p");
        let mut r = XmlElement::new("a:r");
        let mut t = XmlElement::new("a:t");
        t.children.push(XmlNode::Text(line.to_string()));
        r.children.push(XmlNode::Element(t));
        p.children.push(XmlNode::Element(r));
        tx_body.children.push(XmlNode::Element(p));
    }
    tx_body
}

impl PresentationSession {
    /// Reads modern threaded comments (`p188:cmLst`) attached to a slide, resolving author names
    /// from `ppt/authors.xml` (`p188:authorLst`).
    pub fn slide_modern_comments(
        &self,
        slide_index: usize,
    ) -> Result<Vec<ModernCommentThread>, EngineError> {
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;

        let pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
        let authors_path = find_related_by_suffix(&pres_rels, "/authors")
            .unwrap_or_else(|| "ppt/authors.xml".to_string());
        let mut author_names = BTreeMap::new();
        if let Ok(axml) = self.package.get_part_str(&authors_path) {
            if let Ok(adoc) = parse_xml(axml) {
                for a_el in adoc
                    .root
                    .child_elements()
                    .filter(|e| e.local_name() == "author")
                {
                    if let Some(aid) = a_el.attr("id") {
                        let nm = a_el.attr("name").unwrap_or("").to_string();
                        author_names.insert(aid.to_string(), nm);
                    }
                }
            }
        }

        let slide_rels = read_rels_map(&self.package, slide_path);
        let mut out = Vec::new();
        for (rtype, target) in slide_rels.values() {
            if !rtype.ends_with("2018/10/relationships/comments")
                && !target.contains("modernComment")
            {
                continue;
            }
            let xml_s = match self.package.get_part_str(target) {
                Ok(s) => s,
                Err(_) => continue,
            };
            let doc = match parse_xml(xml_s) {
                Ok(d) => d,
                Err(_) => continue,
            };
            if doc.root.local_name() != "cmLst" {
                continue;
            }
            for cm in doc.root.child_elements().filter(|e| e.local_name() == "cm") {
                let id_guid = cm.attr("id").unwrap_or("").to_string();
                let author_id = cm.attr("authorId").unwrap_or("").to_string();
                let created_iso = cm.attr("created").unwrap_or("").to_string();
                let resolved = matches!(cm.attr("status"), Some("resolved" | "1" | "true"));
                let (pos_x_emu, pos_y_emu) = cm
                    .find_child("pos")
                    .map(|p| (p.attr_i64("x").unwrap_or(0), p.attr_i64("y").unwrap_or(0)))
                    .unwrap_or((0, 0));
                let text = extract_modern_tx_body(cm);
                let mut replies = Vec::new();
                if let Some(rep_lst) = cm.find_child("replyLst") {
                    for rep in rep_lst
                        .child_elements()
                        .filter(|e| e.local_name() == "reply")
                    {
                        replies.push(ModernCommentReply {
                            id_guid: rep.attr("id").unwrap_or("").to_string(),
                            author_id: rep.attr("authorId").unwrap_or("").to_string(),
                            created_iso: rep.attr("created").unwrap_or("").to_string(),
                            text: extract_modern_tx_body(rep),
                        });
                    }
                }
                let author_name = author_names.get(&author_id).cloned().unwrap_or_default();
                out.push(ModernCommentThread {
                    id_guid,
                    author_id,
                    author_name,
                    created_iso,
                    resolved,
                    pos_x_emu,
                    pos_y_emu,
                    text,
                    replies,
                });
            }
        }
        Ok(out)
    }

    /// Appends a modern Office 365 threaded comment (`p188:cmLst`) to a slide.
    #[allow(clippy::too_many_arguments)]
    pub fn add_modern_slide_comment(
        &mut self,
        slide_index: usize,
        author_id_guid: &str,
        author_name: &str,
        comment_id_guid: &str,
        created_iso: &str,
        pos_x: Emu,
        pos_y: Emu,
        text: &str,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .cloned()
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;

        let mut tx = PartTransaction::new();
        let authors_path = "ppt/authors.xml";
        let mut pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
        let mut authors_doc = if let Some(raw) = tx.read_current(&self.package, authors_path) {
            let s = std::str::from_utf8(&raw)
                .map_err(|_| EngineError::MissingStructure("non-utf8 authors.xml"))?;
            parse_xml(s)?
        } else {
            let mut root = XmlElement::new("p188:authorLst");
            root.set_attr("xmlns:p188", NS_P188);
            root.set_attr(
                "xmlns:a",
                "http://schemas.openxmlformats.org/drawingml/2006/main",
            );
            XmlDocument {
                declaration: Some(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string(),
                ),
                root,
            }
        };
        let has_author = authors_doc
            .root
            .child_elements()
            .any(|e| e.local_name() == "author" && e.attr("id") == Some(author_id_guid));
        if !has_author {
            let mut a_el = XmlElement::new("p188:author");
            a_el.set_attr("id", author_id_guid);
            a_el.set_attr("name", author_name);
            a_el.set_attr("userId", author_name);
            a_el.set_attr("providerId", "AD");
            authors_doc.root.children.push(XmlNode::Element(a_el));
        }
        tx.write_part(
            &self.package,
            authors_path,
            serialize_xml(&authors_doc).into_bytes(),
        );
        ensure_override_in_ct(&self.package, &mut tx, authors_path, CT_MODERN_AUTHORS)?;
        if !pres_rels
            .values()
            .any(|(rt, tgt)| rt == REL_MODERN_AUTHORS || tgt == authors_path)
        {
            let _ = append_slide_relationship(
                &self.package,
                &mut tx,
                "ppt/presentation.xml",
                &mut pres_rels,
                REL_MODERN_AUTHORS,
                "authors.xml",
                authors_path,
            )?;
        }

        let mut slide_rels = read_rels_map(&self.package, &slide_path);
        let cm_part = slide_rels
            .values()
            .find(|(rt, tgt)| {
                rt.ends_with("2018/10/relationships/comments") || tgt.contains("modernComment")
            })
            .map(|(_, tgt)| tgt.clone())
            .unwrap_or_else(|| format!("ppt/comments/modernComment_slide{}.xml", slide_index + 1));

        let mut cm_doc = if let Some(raw) = tx.read_current(&self.package, &cm_part) {
            let s = std::str::from_utf8(&raw)
                .map_err(|_| EngineError::MissingStructure("non-utf8 modernComment.xml"))?;
            parse_xml(s)?
        } else {
            let mut root = XmlElement::new("p188:cmLst");
            root.set_attr("xmlns:p188", NS_P188);
            root.set_attr(
                "xmlns:a",
                "http://schemas.openxmlformats.org/drawingml/2006/main",
            );
            XmlDocument {
                declaration: Some(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string(),
                ),
                root,
            }
        };

        let mut cm_el = XmlElement::new("p188:cm");
        cm_el.set_attr("id", comment_id_guid);
        cm_el.set_attr("authorId", author_id_guid);
        cm_el.set_attr("created", created_iso);
        let mut pos_el = XmlElement::new("p188:pos");
        pos_el.set_attr("x", pos_x.0.to_string());
        pos_el.set_attr("y", pos_y.0.to_string());
        cm_el.children.push(XmlNode::Element(pos_el));
        cm_el
            .children
            .push(XmlNode::Element(build_modern_tx_body(text)));
        cm_doc.root.children.push(XmlNode::Element(cm_el));

        tx.write_part(&self.package, &cm_part, serialize_xml(&cm_doc).into_bytes());
        ensure_override_in_ct(&self.package, &mut tx, &cm_part, CT_MODERN_COMMENTS)?;
        if !slide_rels
            .values()
            .any(|(rt, tgt)| rt == REL_MODERN_COMMENTS || tgt == &cm_part)
        {
            let rel_target = format!(
                "../comments/{}",
                cm_part.trim_start_matches("ppt/comments/")
            );
            let _ = append_slide_relationship(
                &self.package,
                &mut tx,
                &slide_path,
                &mut slide_rels,
                REL_MODERN_COMMENTS,
                &rel_target,
                &cm_part,
            )?;
        }

        let snaps = tx.finish(&mut self.package);
        self.redo_stack.clear();
        self.push_undo_entry(UndoEntry::Parts(snaps));
        Ok(())
    }

    /// Appends a reply (`p188:reply`) to an existing modern comment thread on a slide.
    pub fn reply_modern_slide_comment(
        &mut self,
        slide_index: usize,
        parent_comment_id: &str,
        reply_id_guid: &str,
        author_id_guid: &str,
        created_iso: &str,
        text: &str,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .cloned()
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
        let slide_rels = read_rels_map(&self.package, &slide_path);
        let cm_part = slide_rels
            .values()
            .find(|(rt, tgt)| {
                rt.ends_with("2018/10/relationships/comments") || tgt.contains("modernComment")
            })
            .map(|(_, tgt)| tgt.clone())
            .ok_or(EngineError::MissingStructure("missing opc part"))?;

        let mut tx = PartTransaction::new();
        let raw = tx
            .read_current(&self.package, &cm_part)
            .map(|c| c.into_owned())
            .ok_or(EngineError::MissingStructure("missing opc part"))?;
        let s = std::str::from_utf8(&raw)
            .map_err(|_| EngineError::MissingStructure("non-utf8 modernComment.xml"))?;
        let mut cm_doc = parse_xml(s)?;
        let mut found = false;
        for node in &mut cm_doc.root.children {
            if let XmlNode::Element(ref mut cm_el) = node {
                if cm_el.local_name() == "cm" && cm_el.attr("id") == Some(parent_comment_id) {
                    if cm_el.find_child("replyLst").is_none() {
                        cm_el
                            .children
                            .push(XmlNode::Element(XmlElement::new("p188:replyLst")));
                    }
                    if let Some(rep_lst) = cm_el.find_child_mut("replyLst") {
                        let mut rep = XmlElement::new("p188:reply");
                        rep.set_attr("id", reply_id_guid);
                        rep.set_attr("authorId", author_id_guid);
                        rep.set_attr("created", created_iso);
                        rep.children
                            .push(XmlNode::Element(build_modern_tx_body(text)));
                        rep_lst.children.push(XmlNode::Element(rep));
                    }
                    found = true;
                    break;
                }
            }
        }
        if !found {
            return Err(EngineError::MissingStructure(
                "modern comment thread id not found",
            ));
        }

        tx.write_part(&self.package, &cm_part, serialize_xml(&cm_doc).into_bytes());
        let snaps = tx.finish(&mut self.package);
        self.redo_stack.clear();
        self.push_undo_entry(UndoEntry::Parts(snaps));
        Ok(())
    }

    /// Reads presentation-wide drawing guides (`p:sldViewPr -> p:cSldViewPr -> p:guideLst`) from `ppt/viewProps.xml`.
    pub fn presentation_guides(&self) -> Vec<DrawingGuide> {
        let pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
        let vp_path = find_related_by_suffix(&pres_rels, "/viewProps")
            .unwrap_or_else(|| "ppt/viewProps.xml".to_string());
        let xml_s = match self.package.get_part_str(&vp_path) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let doc = match parse_xml(xml_s) {
            Ok(d) => d,
            Err(_) => return Vec::new(),
        };
        let mut guides = Vec::new();
        collect_guides_recursive(&doc.root, &mut guides);
        guides
    }

    /// Writes presentation-wide drawing guides (`p:guideLst`) into `ppt/viewProps.xml`.
    pub fn set_presentation_guides(&mut self, guides: &[DrawingGuide]) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let mut pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
        let vp_path = find_related_by_suffix(&pres_rels, "/viewProps")
            .unwrap_or_else(|| "ppt/viewProps.xml".to_string());

        let mut tx = PartTransaction::new();
        let mut doc = if let Some(raw) = tx.read_current(&self.package, &vp_path) {
            let s = std::str::from_utf8(&raw)
                .map_err(|_| EngineError::MissingStructure("non-utf8 viewProps.xml"))?;
            parse_xml(s)?
        } else {
            let mut root = XmlElement::new("p:viewPr");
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
            XmlDocument {
                declaration: Some(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string(),
                ),
                root,
            }
        };

        if doc.root.find_child("sldViewPr").is_none() {
            doc.root
                .children
                .push(XmlNode::Element(XmlElement::new("p:sldViewPr")));
        }
        if let Some(sv) = doc.root.find_child_mut("sldViewPr") {
            if sv.find_child("cSldViewPr").is_none() {
                sv.children
                    .push(XmlNode::Element(XmlElement::new("p:cSldViewPr")));
            }
            if let Some(csv) = sv.find_child_mut("cSldViewPr") {
                if csv.find_child("cViewPr").is_none() {
                    csv.children
                        .insert(0, XmlNode::Element(XmlElement::new("p:cViewPr")));
                }
                csv.children
                    .retain(|n| !matches!(n, XmlNode::Element(e) if e.local_name() == "guideLst"));
                let mut gl = XmlElement::new("p:guideLst");
                for g in guides {
                    let mut gel = XmlElement::new("p:guide");
                    if g.orientation == GuideOrientation::Horizontal {
                        gel.set_attr("orient", "horz");
                    }
                    gel.set_attr("pos", g.pos_eighths_pt.to_string());
                    gl.children.push(XmlNode::Element(gel));
                }
                csv.children.push(XmlNode::Element(gl));
            }
        }

        tx.write_part(&self.package, &vp_path, serialize_xml(&doc).into_bytes());
        ensure_override_in_ct(&self.package, &mut tx, &vp_path, CT_VIEW_PROPS)?;
        if !pres_rels
            .values()
            .any(|(rt, tgt)| rt == REL_VIEW_PROPS || tgt == &vp_path)
        {
            let rel_target = vp_path.trim_start_matches("ppt/").to_string();
            let _ = append_slide_relationship(
                &self.package,
                &mut tx,
                "ppt/presentation.xml",
                &mut pres_rels,
                REL_VIEW_PROPS,
                &rel_target,
                &vp_path,
            )?;
        }

        let snaps = tx.finish(&mut self.package);
        self.redo_stack.clear();
        self.push_undo_entry(UndoEntry::Parts(snaps));
        Ok(())
    }

    /// Reads rotation (`60,000ths` degree) and flip flags (`flipH`, `flipV`) of a shape on a slide.
    pub fn get_shape_rotation_flip(
        &self,
        slide_index: usize,
        shape_id: u32,
    ) -> Result<ShapeTransformOrient, EngineError> {
        self.ensure_live_slide_doc(slide_index)?;
        let docs = self.live_slide_docs.borrow();
        let doc = docs
            .get(&slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
        let sp_tree = doc
            .root
            .find_child("cSld")
            .and_then(|c| c.find_child("spTree"))
            .ok_or(EngineError::MissingStructure("p:spTree"))?;
        let shape = find_shape_recursive_ref(sp_tree, shape_id)
            .ok_or(EngineError::ShapeNotFound(shape_id))?;
        let xfrm = shape
            .find_child("spPr")
            .and_then(|sp| sp.find_child("xfrm"))
            .or_else(|| {
                shape
                    .find_child("grpSpPr")
                    .and_then(|gp| gp.find_child("xfrm"))
            })
            .or_else(|| shape.find_child("xfrm"));

        if let Some(xf) = xfrm {
            let rotation_60k = xf.attr_i64("rot").unwrap_or(0) as i32;
            let flip_h = matches!(xf.attr("flipH"), Some("1" | "true"));
            let flip_v = matches!(xf.attr("flipV"), Some("1" | "true"));
            Ok(ShapeTransformOrient {
                rotation_60k,
                flip_h,
                flip_v,
            })
        } else {
            Ok(ShapeTransformOrient::default())
        }
    }

    /// Sets rotation (`60,000ths` degree) and horizontal/vertical flip (`flipH`, `flipV`) on a shape.
    pub fn set_shape_rotation_flip(
        &mut self,
        slide_index: usize,
        shape_id: u32,
        orient: ShapeTransformOrient,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .cloned()
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
        let mut tx = PartTransaction::new();
        let raw = tx
            .read_current(&self.package, &slide_path)
            .map(|c| c.into_owned())
            .ok_or(EngineError::MissingStructure("missing opc part"))?;
        let s = std::str::from_utf8(&raw)
            .map_err(|_| EngineError::MissingStructure("non-utf8 slide xml"))?;
        let mut doc = parse_xml(s)?;
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("p:spTree"))?;
            let shape = find_shape_recursive_mut(sp_tree, shape_id)
                .ok_or(EngineError::ShapeNotFound(shape_id))?;

            let container_name = if shape.local_name() == "grpSp" {
                "grpSpPr"
            } else if shape.local_name() == "graphicFrame" {
                ""
            } else {
                "spPr"
            };
            let xf_opt = if container_name.is_empty() {
                if shape.find_child("xfrm").is_none() {
                    shape
                        .children
                        .push(XmlNode::Element(XmlElement::new("p:xfrm")));
                }
                shape.find_child_mut("xfrm")
            } else {
                if shape.find_child(container_name).is_none() {
                    shape
                        .children
                        .push(XmlNode::Element(XmlElement::new(format!(
                            "p:{}",
                            container_name
                        ))));
                }
                shape.find_child_mut(container_name).and_then(|c| {
                    if c.find_child("xfrm").is_none() {
                        c.children
                            .insert(0, XmlNode::Element(XmlElement::new("a:xfrm")));
                    }
                    c.find_child_mut("xfrm")
                })
            };

            if let Some(xf) = xf_opt {
                xf.attrs
                    .retain(|(k, _)| k != "rot" && k != "flipH" && k != "flipV");
                if orient.rotation_60k != 0 {
                    xf.set_attr("rot", orient.rotation_60k.to_string());
                }
                if orient.flip_h {
                    xf.set_attr("flipH", "1");
                }
                if orient.flip_v {
                    xf.set_attr("flipV", "1");
                }
            }
            canonicalize_ooxml_element(&mut doc.root);
        }

        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let snaps = tx.finish(&mut self.package);
        self.live_slide_docs.borrow_mut().remove(&slide_index);
        self.dirty_slide_xml.borrow_mut().remove(&slide_index);
        self.slide_cache.borrow_mut().remove(&slide_index);
        self.redo_stack.clear();
        self.push_undo_entry(UndoEntry::Parts(snaps));
        Ok(())
    }

    /// Sets an explicit solid RGB slide background (`p:cSld -> p:bg -> p:bgPr -> a:solidFill`) with Undo support.
    pub fn set_slide_background_rgb(
        &mut self,
        slide_index: usize,
        color: RgbColor,
    ) -> Result<(), EngineError> {
        let mut fill = XmlElement::new("a:solidFill");
        let mut srgb = XmlElement::new("a:srgbClr");
        srgb.set_attr("val", color.to_hex_upper());
        fill.children.push(XmlNode::Element(srgb));
        self.write_slide_bg_fill_element(slide_index, fill)
    }

    /// Sets a linear gradient slide background (`p:cSld -> p:bg -> p:bgPr -> a:gradFill`) with Undo support.
    pub fn set_slide_background_linear_gradient(
        &mut self,
        slide_index: usize,
        angle_degrees: f64,
        stops_100k_rgb: &[(i32, RgbColor)],
    ) -> Result<(), EngineError> {
        let mut grad = XmlElement::new("a:gradFill");
        grad.set_attr("rotWithShape", "1");
        let mut gs_lst = XmlElement::new("a:gsLst");
        for &(pos, clr) in stops_100k_rgb {
            let mut gs = XmlElement::new("a:gs");
            gs.set_attr("pos", pos.clamp(0, 100_000).to_string());
            let mut srgb = XmlElement::new("a:srgbClr");
            srgb.set_attr("val", clr.to_hex_upper());
            gs.children.push(XmlNode::Element(srgb));
            gs_lst.children.push(XmlNode::Element(gs));
        }
        grad.children.push(XmlNode::Element(gs_lst));
        let mut lin = XmlElement::new("a:lin");
        let ang_60k = ((angle_degrees.rem_euclid(360.0)) * 60_000.0).round() as i64;
        lin.set_attr("ang", ang_60k.to_string());
        lin.set_attr("scaled", "1");
        grad.children.push(XmlNode::Element(lin));
        self.write_slide_bg_fill_element(slide_index, grad)
    }

    fn write_slide_bg_fill_element(
        &mut self,
        slide_index: usize,
        fill_el: XmlElement,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .cloned()
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
        let mut tx = PartTransaction::new();
        let raw = tx
            .read_current(&self.package, &slide_path)
            .map(|c| c.into_owned())
            .ok_or(EngineError::MissingStructure("missing opc part"))?;
        let s = std::str::from_utf8(&raw)
            .map_err(|_| EngineError::MissingStructure("non-utf8 slide xml"))?;
        let mut doc = parse_xml(s)?;
        {
            let csld = doc
                .root
                .find_child_mut("cSld")
                .ok_or(EngineError::MissingStructure("p:cSld"))?;
            csld.children
                .retain(|n| !matches!(n, XmlNode::Element(e) if e.local_name() == "bg"));
            let mut bg = XmlElement::new("p:bg");
            let mut bg_pr = XmlElement::new("p:bgPr");
            bg_pr.children.push(XmlNode::Element(fill_el));
            bg_pr
                .children
                .push(XmlNode::Element(XmlElement::new("a:effectLst")));
            bg.children.push(XmlNode::Element(bg_pr));
            csld.children.insert(0, XmlNode::Element(bg));
            canonicalize_ooxml_element(&mut doc.root);
        }
        tx.write_part(&self.package, &slide_path, serialize_xml(&doc).into_bytes());
        let snaps = tx.finish(&mut self.package);
        self.live_slide_docs.borrow_mut().remove(&slide_index);
        self.dirty_slide_xml.borrow_mut().remove(&slide_index);
        self.slide_cache.borrow_mut().remove(&slide_index);
        self.redo_stack.clear();
        self.push_undo_entry(UndoEntry::Parts(snaps));
        Ok(())
    }
}

fn collect_guides_recursive(el: &XmlElement, out: &mut Vec<DrawingGuide>) {
    if el.local_name() == "guideLst" || el.local_name() == "sldGuideLst" {
        for g in el.child_elements().filter(|c| c.local_name() == "guide") {
            let orientation = if g.attr("orient") == Some("horz") {
                GuideOrientation::Horizontal
            } else {
                GuideOrientation::Vertical
            };
            let pos_eighths_pt = g.attr_i64("pos").unwrap_or(0) as i32;
            out.push(DrawingGuide {
                orientation,
                pos_eighths_pt,
            });
        }
    }
    for ch in el.child_elements() {
        collect_guides_recursive(ch, out);
    }
}
