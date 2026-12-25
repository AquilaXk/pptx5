use crate::{
    append_slide_relationship, find_related_by_suffix, find_shape_recursive_mut,
    find_shape_recursive_ref, read_rels_map, sha1_digest_20, EngineError, PartTransaction,
    PresentationSession, RgbColor, UndoEntry,
};
use pptx5_opc::{rels_path_for, OpcError, OpcPackage};
use pptx5_xml::{
    canonicalize_ooxml_element, parse_xml, serialize_xml, XmlDocument, XmlElement, XmlNode,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlideSectionInfo {
    pub id_guid: String,
    pub name: String,
    pub slide_ids: Vec<u32>,
    pub slide_indices: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentAuthorInfo {
    pub author_id: u32,
    pub name: String,
    pub initials: String,
    pub color_index: u32,
    pub last_idx: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SlideCommentInfo {
    pub author_id: u32,
    pub author_name: String,
    pub author_initials: String,
    pub idx: u32,
    pub dt_iso: String,
    pub pos_x_pt: f64,
    pub pos_y_pt: f64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomShowInfo {
    pub show_id: u32,
    pub name: String,
    pub slide_indices: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresentationShowProps {
    pub loop_continuously: bool,
    pub show_without_narration: bool,
    pub show_without_animation: bool,
    pub use_timings: bool,
    pub kiosk_browse_mode: bool,
    pub pen_color: RgbColor,
    pub last_view: String,
    pub show_comments: bool,
}

impl Default for PresentationShowProps {
    fn default() -> Self {
        Self {
            loop_continuously: false,
            show_without_narration: false,
            show_without_animation: false,
            use_timings: true,
            kiosk_browse_mode: false,
            pen_color: RgbColor {
                r: 0xFF,
                g: 0x00,
                b: 0x00,
            },
            last_view: "sldView".to_string(),
            show_comments: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionSetting {
    None,
    NextSlide,
    PreviousSlide,
    FirstSlide,
    LastSlide,
    LastSlideViewed,
    EndShow,
    JumpToSlide(usize),
    CustomShow {
        show_id: u32,
        return_to_caller: bool,
    },
    ExternalUrl(String),
    MailTo(String),
    FileLink(String),
    RunProgram(String),
    RunMacro(String),
    OleVerb(String),
    PlaySoundOnly {
        sound_name: String,
        wav_bytes: Vec<u8>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionTriggerKind {
    MouseClick,
    MouseHover,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbeddedFontStyleSlot {
    Regular,
    Bold,
    Italic,
    BoldItalic,
}

impl EmbeddedFontStyleSlot {
    pub fn ooxml_tag(self) -> &'static str {
        match self {
            Self::Regular => "p:regular",
            Self::Bold => "p:bold",
            Self::Italic => "p:italic",
            Self::BoldItalic => "p:boldItalic",
        }
    }

    pub fn local_tag(self) -> &'static str {
        match self {
            Self::Regular => "regular",
            Self::Bold => "bold",
            Self::Italic => "italic",
            Self::BoldItalic => "boldItalic",
        }
    }

    pub fn flags(self) -> (bool, bool) {
        match self {
            Self::Regular => (false, false),
            Self::Bold => (true, false),
            Self::Italic => (false, true),
            Self::BoldItalic => (true, true),
        }
    }
}

fn deterministic_guid_from_seed(seed: &str, bytes: &[u8]) -> ([u8; 16], String) {
    let mut buf = Vec::with_capacity(seed.len() + 32);
    buf.extend_from_slice(seed.as_bytes());
    let sample_len = bytes.len().min(64);
    buf.extend_from_slice(&bytes[..sample_len]);
    let digest = sha1_digest_20(&buf);
    let mut g = [0u8; 16];
    g.copy_from_slice(&digest[..16]);
    g[6] = (g[6] & 0x0F) | 0x40;
    g[8] = (g[8] & 0x3F) | 0x80;
    let formatted = format!(
        "{{{:02X}{:02X}{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}}}",
        g[0], g[1], g[2], g[3], g[4], g[5], g[6], g[7], g[8], g[9], g[10], g[11], g[12], g[13], g[14], g[15]
    );
    (g, formatted)
}

pub fn obfuscate_sfnt_to_odttf(sfnt: &[u8], guid: &[u8; 16]) -> Vec<u8> {
    let mut out = sfnt.to_vec();
    let limit = out.len().min(32);
    for i in 0..limit {
        out[i] ^= guid[15 - (i % 16)];
    }
    out
}

fn ensure_ct_default(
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

fn ensure_ct_override(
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

fn append_external_relationship(
    pkg: &OpcPackage,
    tx: &mut PartTransaction,
    owner_part: &str,
    rel_type: &str,
    external_url: &str,
) -> Result<String, EngineError> {
    let rpath = rels_path_for(owner_part);
    let mut doc = match tx.read_current(pkg, &rpath) {
        Some(raw) => {
            let s = std::str::from_utf8(&raw)
                .map_err(|_| EngineError::MissingStructure("non-utf8 rels"))?;
            parse_xml(s)?
        }
        None => {
            let mut root = XmlElement::new("Relationships");
            root.set_attr(
                "xmlns",
                "http://schemas.openxmlformats.org/package/2006/relationships",
            );
            XmlDocument {
                declaration: Some(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string(),
                ),
                root,
            }
        }
    };
    let mut idx = 1usize;
    let rid = loop {
        let cand = format!("rId{}", idx);
        let taken = doc
            .root
            .child_elements()
            .any(|e| e.attr("Id") == Some(cand.as_str()));
        if !taken {
            break cand;
        }
        idx += 1;
    };
    let mut rel = XmlElement::new("Relationship");
    rel.set_attr("Id", rid.clone());
    rel.set_attr("Type", rel_type);
    rel.set_attr("Target", external_url);
    rel.set_attr("TargetMode", "External");
    doc.root.children.push(XmlNode::Element(rel));
    tx.write_part(pkg, &rpath, serialize_xml(&doc).into_bytes());
    Ok(rid)
}

fn ordered_slide_id_pairs(
    pres_doc: &XmlDocument,
    pres_rels: &std::collections::BTreeMap<String, (String, String)>,
) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    if let Some(lst) = pres_doc.root.find_child("sldIdLst") {
        for el in lst.child_elements() {
            if el.local_name() == "sldId" {
                let sid = el.attr_u32("id").unwrap_or(256);
                if let Some(rid) = el.attr("r:id").or_else(|| el.attr("id")) {
                    if let Some((_, tgt)) = pres_rels.get(rid) {
                        out.push((sid, tgt.clone()));
                    }
                }
            }
        }
    }
    out
}

const SECTION_EXT_URI: &str = "{521415D9-36F7-43E2-AB2F-B90AF26B5E84}";

impl PresentationSession {
    pub fn list_sections(&self) -> Result<Vec<SlideSectionInfo>, EngineError> {
        let pres_doc = parse_xml(self.package.get_part_str("ppt/presentation.xml")?)?;
        let pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
        let id_pairs = ordered_slide_id_pairs(&pres_doc, &pres_rels);

        let mut sections = Vec::new();
        let ext_lst = match pres_doc.root.find_child("extLst") {
            Some(e) => e,
            None => return Ok(sections),
        };
        for ext in ext_lst.child_elements() {
            if ext.local_name() != "ext" {
                continue;
            }
            if let Some(sec_lst) = ext.find_child("sectionLst") {
                for sec in sec_lst.child_elements() {
                    if sec.local_name() != "section" {
                        continue;
                    }
                    let name = sec.attr("name").unwrap_or("").to_string();
                    let id_guid = sec.attr("id").unwrap_or("").to_string();
                    let mut slide_ids = Vec::new();
                    let mut slide_indices = Vec::new();
                    if let Some(sld_lst) = sec.find_child("sldIdLst") {
                        for sld in sld_lst.child_elements() {
                            if sld.local_name() == "sldId" {
                                if let Some(sid) = sld.attr_u32("id") {
                                    slide_ids.push(sid);
                                    if let Some(pos) = id_pairs.iter().position(|(k, _)| *k == sid)
                                    {
                                        slide_indices.push(pos);
                                    }
                                }
                            }
                        }
                    }
                    sections.push(SlideSectionInfo {
                        id_guid,
                        name,
                        slide_ids,
                        slide_indices,
                    });
                }
            }
        }
        Ok(sections)
    }

    pub fn add_section(
        &mut self,
        name: &str,
        slide_indices: &[usize],
    ) -> Result<String, EngineError> {
        self.flush_dirty_slide_docs();
        let mut pres_doc = parse_xml(self.package.get_part_str("ppt/presentation.xml")?)?;
        let pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
        let id_pairs = ordered_slide_id_pairs(&pres_doc, &pres_rels);

        let mut target_sids = Vec::new();
        for &idx in slide_indices {
            let (sid, _) = id_pairs
                .get(idx)
                .ok_or(EngineError::InvalidSlideIndex(idx))?;
            if !target_sids.contains(sid) {
                target_sids.push(*sid);
            }
        }
        let (_, guid_str) = deterministic_guid_from_seed(name, name.as_bytes());

        if pres_doc.root.find_child("extLst").is_none() {
            pres_doc
                .root
                .children
                .push(XmlNode::Element(XmlElement::new("p:extLst")));
        }
        let ext_lst = pres_doc
            .root
            .find_child_mut("extLst")
            .ok_or(EngineError::MissingStructure("missing p:extLst"))?;
        let has_sec_ext = ext_lst.child_elements().any(|e| {
            e.attr("uri") == Some(SECTION_EXT_URI) || e.find_child("sectionLst").is_some()
        });
        if !has_sec_ext {
            let mut ext = XmlElement::new("p:ext");
            ext.set_attr("uri", SECTION_EXT_URI);
            let mut sl = XmlElement::new("p14:sectionLst");
            sl.set_attr(
                "xmlns:p14",
                "http://schemas.microsoft.com/office/powerpoint/2010/main",
            );
            ext.children.push(XmlNode::Element(sl));
            ext_lst.children.push(XmlNode::Element(ext));
        }

        for node in &mut ext_lst.children {
            if let XmlNode::Element(ext) = node {
                if let Some(sec_lst) = ext.find_child_mut("sectionLst") {
                    for existing_node in &mut sec_lst.children {
                        if let XmlNode::Element(esec) = existing_node {
                            if let Some(eslds) = esec.find_child_mut("sldIdLst") {
                                eslds.children.retain(|n| match n {
                                    XmlNode::Element(el) => el
                                        .attr_u32("id")
                                        .map_or(true, |id| !target_sids.contains(&id)),
                                    XmlNode::Text(_) => true,
                                });
                            }
                        }
                    }
                    let mut sec = XmlElement::new("p14:section");
                    sec.set_attr("name", name);
                    sec.set_attr("id", guid_str.clone());
                    let mut sld_lst = XmlElement::new("p14:sldIdLst");
                    for sid in &target_sids {
                        let mut item = XmlElement::new("p14:sldId");
                        item.set_attr("id", sid.to_string());
                        sld_lst.children.push(XmlNode::Element(item));
                    }
                    sec.children.push(XmlNode::Element(sld_lst));
                    sec_lst.children.push(XmlNode::Element(sec));
                    break;
                }
            }
        }
        canonicalize_ooxml_element(&mut pres_doc.root);
        let mut tx = PartTransaction::new();
        tx.write_part(
            &self.package,
            "ppt/presentation.xml",
            serialize_xml(&pres_doc).into_bytes(),
        );
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(guid_str)
    }

    pub fn rename_section(
        &mut self,
        section_id_or_name: &str,
        new_name: &str,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let mut pres_doc = parse_xml(self.package.get_part_str("ppt/presentation.xml")?)?;
        let mut matched = false;
        if let Some(ext_lst) = pres_doc.root.find_child_mut("extLst") {
            for node in &mut ext_lst.children {
                if let XmlNode::Element(ext) = node {
                    if let Some(sec_lst) = ext.find_child_mut("sectionLst") {
                        for snode in &mut sec_lst.children {
                            if let XmlNode::Element(sec) = snode {
                                if sec.local_name() == "section"
                                    && (sec.attr("id") == Some(section_id_or_name)
                                        || sec.attr("name") == Some(section_id_or_name))
                                {
                                    sec.set_attr("name", new_name);
                                    matched = true;
                                }
                            }
                        }
                    }
                }
            }
        }
        if !matched {
            return Err(EngineError::MissingStructure("section not found"));
        }
        let mut tx = PartTransaction::new();
        tx.write_part(
            &self.package,
            "ppt/presentation.xml",
            serialize_xml(&pres_doc).into_bytes(),
        );
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn remove_section(&mut self, section_id_or_name: &str) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let mut pres_doc = parse_xml(self.package.get_part_str("ppt/presentation.xml")?)?;
        let mut removed = false;
        if let Some(ext_lst) = pres_doc.root.find_child_mut("extLst") {
            for node in &mut ext_lst.children {
                if let XmlNode::Element(ext) = node {
                    if let Some(sec_lst) = ext.find_child_mut("sectionLst") {
                        let before = sec_lst.children.len();
                        sec_lst.children.retain(|n| match n {
                            XmlNode::Element(sec) if sec.local_name() == "section" => {
                                !(sec.attr("id") == Some(section_id_or_name)
                                    || sec.attr("name") == Some(section_id_or_name))
                            }
                            _ => true,
                        });
                        if sec_lst.children.len() < before {
                            removed = true;
                        }
                    }
                }
            }
        }
        if !removed {
            return Err(EngineError::MissingStructure("section not found"));
        }
        let mut tx = PartTransaction::new();
        tx.write_part(
            &self.package,
            "ppt/presentation.xml",
            serialize_xml(&pres_doc).into_bytes(),
        );
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn list_comment_authors(&self) -> Vec<CommentAuthorInfo> {
        let raw = match self.package.get_part_str("ppt/commentAuthors.xml") {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let doc = match parse_xml(raw) {
            Ok(d) => d,
            Err(_) => return Vec::new(),
        };
        let mut out = Vec::new();
        for el in doc.root.child_elements() {
            if el.local_name() == "cmAuthor" {
                out.push(CommentAuthorInfo {
                    author_id: el.attr_u32("id").unwrap_or(0),
                    name: el.attr("name").unwrap_or("").to_string(),
                    initials: el.attr("initials").unwrap_or("").to_string(),
                    color_index: el.attr_u32("clrIdx").unwrap_or(0),
                    last_idx: el.attr_u32("lastIdx").unwrap_or(0),
                });
            }
        }
        out
    }

    pub fn slide_comments(&self, slide_index: usize) -> Result<Vec<SlideCommentInfo>, EngineError> {
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?;
        let s_rels = read_rels_map(&self.package, slide_path);
        let cm_path = match find_related_by_suffix(&s_rels, "/comments") {
            Some(p) => p,
            None => return Ok(Vec::new()),
        };
        let authors = self.list_comment_authors();
        let doc = parse_xml(self.package.get_part_str(&cm_path)?)?;
        let mut out = Vec::new();
        for cm in doc.root.child_elements() {
            if cm.local_name() != "cm" {
                continue;
            }
            let author_id = cm.attr_u32("authorId").unwrap_or(0);
            let (author_name, author_initials) = authors
                .iter()
                .find(|a| a.author_id == author_id)
                .map(|a| (a.name.clone(), a.initials.clone()))
                .unwrap_or_else(|| (String::new(), String::new()));
            let idx = cm.attr_u32("idx").unwrap_or(1);
            let dt_iso = cm.attr("dt").unwrap_or("").to_string();
            let (pos_x_pt, pos_y_pt) = cm
                .find_child("pos")
                .map(|p| {
                    let x = p.attr_i64("x").unwrap_or(0) as f64 / 8.0;
                    let y = p.attr_i64("y").unwrap_or(0) as f64 / 8.0;
                    (x, y)
                })
                .unwrap_or((0.0, 0.0));
            let text = cm
                .find_child("text")
                .map(|t| t.text_content())
                .unwrap_or_default();
            out.push(SlideCommentInfo {
                author_id,
                author_name,
                author_initials,
                idx,
                dt_iso,
                pos_x_pt,
                pos_y_pt,
                text,
            });
        }
        Ok(out)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_slide_comment(
        &mut self,
        slide_index: usize,
        author_name: &str,
        author_initials: &str,
        pos_x_pt: f64,
        pos_y_pt: f64,
        text: &str,
        dt_iso: Option<&str>,
    ) -> Result<u32, EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut tx = PartTransaction::new();

        let authors_path = "ppt/commentAuthors.xml";
        let mut authors_doc = match tx.read_current(&self.package, authors_path) {
            Some(raw) => parse_xml(
                std::str::from_utf8(&raw)
                    .map_err(|_| EngineError::MissingStructure("non-utf8 commentAuthors"))?,
            )?,
            None => {
                let mut root = XmlElement::new("p:cmAuthorLst");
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
                let mut pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
                if find_related_by_suffix(&pres_rels, "/commentAuthors").is_none() {
                    let _ = append_slide_relationship(
                        &self.package,
                        &mut tx,
                        "ppt/presentation.xml",
                        &mut pres_rels,
                        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/commentAuthors",
                        "commentAuthors.xml",
                        authors_path,
                    )?;
                }
                ensure_ct_override(
                    &self.package,
                    &mut tx,
                    authors_path,
                    "application/vnd.openxmlformats-officedocument.presentationml.commentAuthors+xml",
                )?;
                XmlDocument {
                    declaration: Some(
                        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>".to_string(),
                    ),
                    root,
                }
            }
        };

        let mut found_author: Option<(u32, u32)> = None;
        let mut max_aid = 0u32;
        let mut count_authors = 0u32;
        for node in &mut authors_doc.root.children {
            if let XmlNode::Element(el) = node {
                if el.local_name() == "cmAuthor" {
                    count_authors += 1;
                    let aid = el.attr_u32("id").unwrap_or(0);
                    max_aid = max_aid.max(aid + 1);
                    if el.attr("name") == Some(author_name) {
                        let next_idx = el.attr_u32("lastIdx").unwrap_or(0) + 1;
                        el.set_attr("lastIdx", next_idx.to_string());
                        found_author = Some((aid, next_idx));
                    }
                }
            }
        }
        let (author_id, comment_idx) = match found_author {
            Some(pair) => pair,
            None => {
                let aid = max_aid;
                let mut ca = XmlElement::new("p:cmAuthor");
                ca.set_attr("id", aid.to_string());
                ca.set_attr("name", author_name);
                ca.set_attr("initials", author_initials);
                ca.set_attr("lastIdx", "1");
                ca.set_attr("clrIdx", (count_authors % 6).to_string());
                authors_doc.root.children.push(XmlNode::Element(ca));
                (aid, 1u32)
            }
        };
        tx.write_part(
            &self.package,
            authors_path,
            serialize_xml(&authors_doc).into_bytes(),
        );

        let mut slide_rels = read_rels_map(&self.package, &slide_path);
        let cm_part_path = match find_related_by_suffix(&slide_rels, "/comments") {
            Some(existing) => existing,
            None => {
                let mut n = 1usize;
                let p = loop {
                    let cand = format!("ppt/comments/comment{}.xml", n);
                    if tx.read_current(&self.package, &cand).is_none() {
                        break cand;
                    }
                    n += 1;
                };
                let fname = p.rsplit('/').next().unwrap_or("comment1.xml");
                let _ = append_slide_relationship(
                    &self.package,
                    &mut tx,
                    &slide_path,
                    &mut slide_rels,
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments",
                    &format!("../comments/{}", fname),
                    &p,
                )?;
                ensure_ct_override(
                    &self.package,
                    &mut tx,
                    &p,
                    "application/vnd.openxmlformats-officedocument.presentationml.comments+xml",
                )?;
                p
            }
        };

        let mut cm_doc = match tx.read_current(&self.package, &cm_part_path) {
            Some(raw) => parse_xml(
                std::str::from_utf8(&raw)
                    .map_err(|_| EngineError::MissingStructure("non-utf8 comment xml"))?,
            )?,
            None => {
                let mut root = XmlElement::new("p:cmLst");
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
            }
        };

        let mut cm_el = XmlElement::new("p:cm");
        cm_el.set_attr("authorId", author_id.to_string());
        cm_el.set_attr("dt", dt_iso.unwrap_or("2026-01-01T00:00:00.000"));
        cm_el.set_attr("idx", comment_idx.to_string());
        let mut pos_el = XmlElement::new("p:pos");
        pos_el.set_attr("x", ((pos_x_pt * 8.0).round() as i64).to_string());
        pos_el.set_attr("y", ((pos_y_pt * 8.0).round() as i64).to_string());
        cm_el.children.push(XmlNode::Element(pos_el));
        let mut txt_el = XmlElement::new("p:text");
        txt_el.children.push(XmlNode::Text(text.to_string()));
        cm_el.children.push(XmlNode::Element(txt_el));
        cm_doc.root.children.push(XmlNode::Element(cm_el));

        tx.write_part(
            &self.package,
            &cm_part_path,
            serialize_xml(&cm_doc).into_bytes(),
        );
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(comment_idx)
    }

    pub fn delete_slide_comment(
        &mut self,
        slide_index: usize,
        author_id: u32,
        comment_idx: u32,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let s_rels = read_rels_map(&self.package, &slide_path);
        let cm_path = find_related_by_suffix(&s_rels, "/comments")
            .ok_or(EngineError::MissingStructure("slide has no comments part"))?;
        let mut cm_doc = parse_xml(self.package.get_part_str(&cm_path)?)?;
        let before = cm_doc.root.children.len();
        cm_doc.root.children.retain(|n| match n {
            XmlNode::Element(el) if el.local_name() == "cm" => {
                !(el.attr_u32("authorId") == Some(author_id)
                    && el.attr_u32("idx") == Some(comment_idx))
            }
            _ => true,
        });
        if cm_doc.root.children.len() == before {
            return Err(EngineError::MissingStructure("comment not found"));
        }
        let mut tx = PartTransaction::new();
        tx.write_part(&self.package, &cm_path, serialize_xml(&cm_doc).into_bytes());
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn list_custom_shows(&self) -> Result<Vec<CustomShowInfo>, EngineError> {
        let pres_doc = parse_xml(self.package.get_part_str("ppt/presentation.xml")?)?;
        let pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
        let mut out = Vec::new();
        let lst = match pres_doc.root.find_child("custShowLst") {
            Some(l) => l,
            None => return Ok(out),
        };
        for cs in lst.child_elements() {
            if cs.local_name() != "custShow" {
                continue;
            }
            let show_id = cs.attr_u32("id").unwrap_or(0);
            let name = cs.attr("name").unwrap_or("").to_string();
            let mut slide_indices = Vec::new();
            if let Some(sl) = cs.find_child("sldLst") {
                for sref in sl.child_elements() {
                    if sref.local_name() == "sld" {
                        if let Some(rid) = sref.attr("r:id").or_else(|| sref.attr("id")) {
                            if let Some((_, tgt)) = pres_rels.get(rid) {
                                if let Some(idx) = self.slide_paths.iter().position(|p| p == tgt) {
                                    slide_indices.push(idx);
                                }
                            }
                        }
                    }
                }
            }
            out.push(CustomShowInfo {
                show_id,
                name,
                slide_indices,
            });
        }
        Ok(out)
    }

    pub fn add_custom_show(
        &mut self,
        name: &str,
        slide_indices: &[usize],
    ) -> Result<u32, EngineError> {
        self.flush_dirty_slide_docs();
        let mut pres_doc = parse_xml(self.package.get_part_str("ppt/presentation.xml")?)?;
        let mut rids_for_slides = Vec::new();
        if let Some(sld_id_lst) = pres_doc.root.find_child("sldIdLst") {
            let entries: Vec<&XmlElement> = sld_id_lst
                .child_elements()
                .filter(|e| e.local_name() == "sldId")
                .collect();
            for &idx in slide_indices {
                let entry = entries
                    .get(idx)
                    .ok_or(EngineError::InvalidSlideIndex(idx))?;
                let rid = entry
                    .attr("r:id")
                    .or_else(|| entry.attr("id"))
                    .ok_or(EngineError::MissingStructure("missing sldId r:id"))?;
                rids_for_slides.push(rid.to_string());
            }
        }
        if pres_doc.root.find_child("custShowLst").is_none() {
            pres_doc
                .root
                .children
                .push(XmlNode::Element(XmlElement::new("p:custShowLst")));
        }
        let mut next_show_id = 0u32;
        if let Some(lst) = pres_doc.root.find_child("custShowLst") {
            for el in lst.child_elements() {
                if let Some(id) = el.attr_u32("id") {
                    next_show_id = next_show_id.max(id + 1);
                }
            }
        }
        if let Some(lst_mut) = pres_doc.root.find_child_mut("custShowLst") {
            let mut cs = XmlElement::new("p:custShow");
            cs.set_attr("name", name);
            cs.set_attr("id", next_show_id.to_string());
            let mut sld_lst = XmlElement::new("p:sldLst");
            for rid in rids_for_slides {
                let mut s = XmlElement::new("p:sld");
                s.set_attr("r:id", rid);
                sld_lst.children.push(XmlNode::Element(s));
            }
            cs.children.push(XmlNode::Element(sld_lst));
            lst_mut.children.push(XmlNode::Element(cs));
        }
        canonicalize_ooxml_element(&mut pres_doc.root);
        let mut tx = PartTransaction::new();
        tx.write_part(
            &self.package,
            "ppt/presentation.xml",
            serialize_xml(&pres_doc).into_bytes(),
        );
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(next_show_id)
    }

    pub fn remove_custom_show(&mut self, show_id: u32) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let mut pres_doc = parse_xml(self.package.get_part_str("ppt/presentation.xml")?)?;
        let lst = pres_doc
            .root
            .find_child_mut("custShowLst")
            .ok_or(EngineError::MissingStructure("no custShowLst"))?;
        let before = lst.children.len();
        lst.children.retain(|n| match n {
            XmlNode::Element(e) if e.local_name() == "custShow" => {
                e.attr_u32("id") != Some(show_id)
            }
            _ => true,
        });
        if lst.children.len() == before {
            return Err(EngineError::MissingStructure("custom show id not found"));
        }
        let mut tx = PartTransaction::new();
        tx.write_part(
            &self.package,
            "ppt/presentation.xml",
            serialize_xml(&pres_doc).into_bytes(),
        );
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn presentation_show_props(&self) -> PresentationShowProps {
        let mut props = PresentationShowProps::default();
        if let Ok(raw) = self.package.get_part_str("ppt/presProps.xml") {
            if let Ok(doc) = parse_xml(raw) {
                if let Some(sp) = doc.root.find_child("showPr") {
                    props.loop_continuously = sp.attr_bool("loop").unwrap_or(false);
                    props.show_without_narration =
                        sp.attr_bool("showNarration").map(|b| !b).unwrap_or(false);
                    props.show_without_animation =
                        sp.attr_bool("showAnimation").map(|b| !b).unwrap_or(false);
                    props.use_timings = sp.attr_bool("useTimings").unwrap_or(true);
                    props.kiosk_browse_mode = sp.find_child("kiosk").is_some();
                    if let Some(pc) = sp
                        .find_child("penClr")
                        .and_then(|p| p.find_child("srgbClr"))
                    {
                        if let Some(hex) = pc.attr("val") {
                            if hex.len() == 6 {
                                if let (Ok(r), Ok(g), Ok(b)) = (
                                    u8::from_str_radix(&hex[0..2], 16),
                                    u8::from_str_radix(&hex[2..4], 16),
                                    u8::from_str_radix(&hex[4..6], 16),
                                ) {
                                    props.pen_color = RgbColor { r, g, b };
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Ok(vraw) = self.package.get_part_str("ppt/viewProps.xml") {
            if let Ok(vdoc) = parse_xml(vraw) {
                if let Some(lv) = vdoc.root.attr("lastView") {
                    props.last_view = lv.to_string();
                }
                if let Some(sc) = vdoc.root.attr_bool("showComments") {
                    props.show_comments = sc;
                }
            }
        }
        props
    }

    pub fn set_presentation_show_props(
        &mut self,
        props: &PresentationShowProps,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let mut tx = PartTransaction::new();
        let mut pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");

        if find_related_by_suffix(&pres_rels, "/presProps").is_none() {
            let _ = append_slide_relationship(
                &self.package,
                &mut tx,
                "ppt/presentation.xml",
                &mut pres_rels,
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/presProps",
                "presProps.xml",
                "ppt/presProps.xml",
            )?;
        }
        if find_related_by_suffix(&pres_rels, "/viewProps").is_none() {
            let _ = append_slide_relationship(
                &self.package,
                &mut tx,
                "ppt/presentation.xml",
                &mut pres_rels,
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/viewProps",
                "viewProps.xml",
                "ppt/viewProps.xml",
            )?;
        }

        ensure_ct_override(
            &self.package,
            &mut tx,
            "ppt/presProps.xml",
            "application/vnd.openxmlformats-officedocument.presentationml.presProps+xml",
        )?;
        ensure_ct_override(
            &self.package,
            &mut tx,
            "ppt/viewProps.xml",
            "application/vnd.openxmlformats-officedocument.presentationml.viewProps+xml",
        )?;

        let mode_tag = if props.kiosk_browse_mode {
            "<p:kiosk/>"
        } else {
            "<p:present/>"
        };
        let pres_props_xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:presentationPr xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:showPr loop="{lp}" showNarration="{nar}" showAnimation="{anim}" useTimings="{tim}">
    {mode_tag}
    <p:penClr><a:srgbClr val="{pr:02X}{pg:02X}{pb:02X}"/></p:penClr>
  </p:showPr>
</p:presentationPr>"#,
            lp = if props.loop_continuously { "1" } else { "0" },
            nar = if props.show_without_narration {
                "0"
            } else {
                "1"
            },
            anim = if props.show_without_animation {
                "0"
            } else {
                "1"
            },
            tim = if props.use_timings { "1" } else { "0" },
            mode_tag = mode_tag,
            pr = props.pen_color.r,
            pg = props.pen_color.g,
            pb = props.pen_color.b,
        );
        let view_props_xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:viewPr xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" lastView="{lv}" showComments="{sc}">
  <p:normalViewPr><p:restoredLeft sz="15620"/><p:restoredTop sz="94660"/></p:normalViewPr>
  <p:slideViewPr><p:cSldViewPr><p:cViewPr varScale="1"><p:scale><a:sx n="100" d="100"/><a:sy n="100" d="100"/></p:scale><p:origin x="0" y="0"/></p:cViewPr></p:cSldViewPr></p:slideViewPr>
</p:viewPr>"#,
            lv = props.last_view,
            sc = if props.show_comments { "1" } else { "0" },
        );

        tx.write_part(
            &self.package,
            "ppt/presProps.xml",
            pres_props_xml.into_bytes(),
        );
        tx.write_part(
            &self.package,
            "ppt/viewProps.xml",
            view_props_xml.into_bytes(),
        );
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn ensure_notes_and_handout_masters(&mut self) -> Result<(String, String), EngineError> {
        self.flush_dirty_slide_docs();
        let mut tx = PartTransaction::new();
        let notes_path = "ppt/notesMasters/notesMaster1.xml".to_string();
        let handout_path = "ppt/handoutMasters/handoutMaster1.xml".to_string();

        let notes_xml = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:notesMaster xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
      <p:sp><p:nvSpPr><p:cNvPr id="2" name="Slide Image Placeholder 1"/><p:cNvSpPr/><p:nvPr><p:ph type="sldImg"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="1143000" y="685800"/><a:ext cx="4572000" cy="3429000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr></p:sp>
      <p:sp><p:nvSpPr><p:cNvPr id="3" name="Notes Placeholder 2"/><p:cNvSpPr/><p:nvPr><p:ph type="body" idx="1"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="685800" y="4343400"/><a:ext cx="5486400" cy="4114800"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:endParaRPr lang="en-US"/></a:p></p:txBody></p:sp>
    </p:spTree>
  </p:cSld>
  <p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>
</p:notesMaster>"#;

        let handout_xml = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:handoutMaster xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
    </p:spTree>
  </p:cSld>
  <p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>
</p:handoutMaster>"#;

        let master_theme_rels = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="../theme/theme1.xml"/>
</Relationships>"#;

        tx.write_part(&self.package, &notes_path, notes_xml.to_vec());
        tx.write_part(
            &self.package,
            &rels_path_for(&notes_path),
            master_theme_rels.to_vec(),
        );
        tx.write_part(&self.package, &handout_path, handout_xml.to_vec());
        tx.write_part(
            &self.package,
            &rels_path_for(&handout_path),
            master_theme_rels.to_vec(),
        );

        ensure_ct_override(
            &self.package,
            &mut tx,
            &notes_path,
            "application/vnd.openxmlformats-officedocument.presentationml.notesMaster+xml",
        )?;
        ensure_ct_override(
            &self.package,
            &mut tx,
            &handout_path,
            "application/vnd.openxmlformats-officedocument.presentationml.handoutMaster+xml",
        )?;

        let mut pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
        let nm_rid = append_slide_relationship(
            &self.package,
            &mut tx,
            "ppt/presentation.xml",
            &mut pres_rels,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesMaster",
            "notesMasters/notesMaster1.xml",
            &notes_path,
        )?;
        let hm_rid = append_slide_relationship(
            &self.package,
            &mut tx,
            "ppt/presentation.xml",
            &mut pres_rels,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/handoutMaster",
            "handoutMasters/handoutMaster1.xml",
            &handout_path,
        )?;

        let pres_raw = tx
            .read_current(&self.package, "ppt/presentation.xml")
            .ok_or_else(|| {
                EngineError::Opc(OpcError::PartNotFound("ppt/presentation.xml".to_string()))
            })?
            .to_vec();
        let mut pres_doc = parse_xml(
            std::str::from_utf8(&pres_raw)
                .map_err(|_| EngineError::MissingStructure("non-utf8 presentation.xml"))?,
        )?;
        if pres_doc.root.find_child("notesMasterIdLst").is_none() {
            let mut nml = XmlElement::new("p:notesMasterIdLst");
            let mut nmi = XmlElement::new("p:notesMasterId");
            nmi.set_attr("r:id", nm_rid);
            nml.children.push(XmlNode::Element(nmi));
            pres_doc.root.children.push(XmlNode::Element(nml));
        }
        if pres_doc.root.find_child("handoutMasterIdLst").is_none() {
            let mut hml = XmlElement::new("p:handoutMasterIdLst");
            let mut hmi = XmlElement::new("p:handoutMasterId");
            hmi.set_attr("r:id", hm_rid);
            hml.children.push(XmlNode::Element(hmi));
            pres_doc.root.children.push(XmlNode::Element(hml));
        }
        canonicalize_ooxml_element(&mut pres_doc.root);
        tx.write_part(
            &self.package,
            "ppt/presentation.xml",
            serialize_xml(&pres_doc).into_bytes(),
        );
        let committed = tx.finish(&mut self.package);
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok((notes_path, handout_path))
    }

    pub fn set_shape_action_setting(
        &mut self,
        slide_index: usize,
        shape_id: u32,
        trigger: ActionTriggerKind,
        action: &ActionSetting,
    ) -> Result<(), EngineError> {
        self.flush_dirty_slide_docs();
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let mut tx = PartTransaction::new();
        let mut live_rels = read_rels_map(&self.package, &slide_path);

        let tag_name = match trigger {
            ActionTriggerKind::MouseClick => "a:hlinkClick",
            ActionTriggerKind::MouseHover => "a:hlinkHover",
        };
        let local_tag = match trigger {
            ActionTriggerKind::MouseClick => "hlinkClick",
            ActionTriggerKind::MouseHover => "hlinkHover",
        };

        let built_el: Option<XmlElement> = match action {
            ActionSetting::None => None,
            ActionSetting::NextSlide => {
                let mut el = XmlElement::new(tag_name);
                el.set_attr("r:id", "");
                el.set_attr("action", "ppaction://hlinkshowjump?jump=nextslide");
                Some(el)
            }
            ActionSetting::PreviousSlide => {
                let mut el = XmlElement::new(tag_name);
                el.set_attr("r:id", "");
                el.set_attr("action", "ppaction://hlinkshowjump?jump=previousslide");
                Some(el)
            }
            ActionSetting::FirstSlide => {
                let mut el = XmlElement::new(tag_name);
                el.set_attr("r:id", "");
                el.set_attr("action", "ppaction://hlinkshowjump?jump=firstslide");
                Some(el)
            }
            ActionSetting::LastSlide => {
                let mut el = XmlElement::new(tag_name);
                el.set_attr("r:id", "");
                el.set_attr("action", "ppaction://hlinkshowjump?jump=lastslide");
                Some(el)
            }
            ActionSetting::LastSlideViewed => {
                let mut el = XmlElement::new(tag_name);
                el.set_attr("r:id", "");
                el.set_attr("action", "ppaction://hlinkshowjump?jump=lastslideviewed");
                Some(el)
            }
            ActionSetting::EndShow => {
                let mut el = XmlElement::new(tag_name);
                el.set_attr("r:id", "");
                el.set_attr("action", "ppaction://hlinkshowjump?jump=endshow");
                Some(el)
            }
            ActionSetting::JumpToSlide(target_idx) => {
                let target_slide_path = self
                    .slide_paths
                    .get(*target_idx)
                    .ok_or(EngineError::InvalidSlideIndex(*target_idx))?
                    .clone();
                let fname = target_slide_path.rsplit('/').next().unwrap_or("slide1.xml");
                let rid = append_slide_relationship(
                    &self.package,
                    &mut tx,
                    &slide_path,
                    &mut live_rels,
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide",
                    fname,
                    &target_slide_path,
                )?;
                let mut el = XmlElement::new(tag_name);
                el.set_attr("r:id", rid);
                el.set_attr("action", "ppaction://hlinksldjump");
                Some(el)
            }
            ActionSetting::CustomShow {
                show_id,
                return_to_caller,
            } => {
                let mut el = XmlElement::new(tag_name);
                el.set_attr("r:id", "");
                el.set_attr(
                    "action",
                    format!(
                        "ppaction://customshow?id={}&return={}",
                        show_id,
                        if *return_to_caller { "true" } else { "false" }
                    ),
                );
                Some(el)
            }
            ActionSetting::ExternalUrl(url) => {
                let rid = append_external_relationship(
                    &self.package,
                    &mut tx,
                    &slide_path,
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink",
                    url,
                )?;
                let mut el = XmlElement::new(tag_name);
                el.set_attr("r:id", rid);
                Some(el)
            }
            ActionSetting::MailTo(addr) => {
                let full = if addr.starts_with("mailto:") {
                    addr.clone()
                } else {
                    format!("mailto:{}", addr)
                };
                let rid = append_external_relationship(
                    &self.package,
                    &mut tx,
                    &slide_path,
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink",
                    &full,
                )?;
                let mut el = XmlElement::new(tag_name);
                el.set_attr("r:id", rid);
                Some(el)
            }
            ActionSetting::FileLink(path) => {
                let rid = append_external_relationship(
                    &self.package,
                    &mut tx,
                    &slide_path,
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink",
                    path,
                )?;
                let mut el = XmlElement::new(tag_name);
                el.set_attr("r:id", rid);
                el.set_attr("action", "ppaction://hlinkfile");
                Some(el)
            }
            ActionSetting::RunProgram(cmd) => {
                let rid = append_external_relationship(
                    &self.package,
                    &mut tx,
                    &slide_path,
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink",
                    cmd,
                )?;
                let mut el = XmlElement::new(tag_name);
                el.set_attr("r:id", rid);
                el.set_attr("action", "ppaction://program");
                Some(el)
            }
            ActionSetting::RunMacro(macro_name) => {
                let mut el = XmlElement::new(tag_name);
                el.set_attr("r:id", "");
                el.set_attr("action", format!("ppaction://macro?name={}", macro_name));
                Some(el)
            }
            ActionSetting::OleVerb(verb) => {
                let mut el = XmlElement::new(tag_name);
                el.set_attr("r:id", "");
                el.set_attr("action", format!("ppaction://ole?verb={}", verb));
                Some(el)
            }
            ActionSetting::PlaySoundOnly {
                sound_name,
                wav_bytes,
            } => {
                let mut s_idx = 1usize;
                let media_path = loop {
                    let cand = format!("ppt/media/audio{}.wav", s_idx);
                    if tx.read_current(&self.package, &cand).is_none() {
                        break cand;
                    }
                    s_idx += 1;
                };
                ensure_ct_default(&self.package, &mut tx, "wav", "audio/wav")?;
                tx.write_part(&self.package, &media_path, wav_bytes.clone());
                let fname = media_path.rsplit('/').next().unwrap_or("audio1.wav");
                let snd_rid = append_slide_relationship(
                    &self.package,
                    &mut tx,
                    &slide_path,
                    &mut live_rels,
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/audio",
                    &format!("../media/{}", fname),
                    &media_path,
                )?;
                let mut el = XmlElement::new(tag_name);
                el.set_attr("r:id", "");
                el.set_attr("action", "ppaction://noaction");
                let mut snd = XmlElement::new("a:snd");
                snd.set_attr("r:embed", snd_rid);
                snd.set_attr("name", sound_name.clone());
                el.children.push(XmlNode::Element(snd));
                Some(el)
            }
        };

        let mut doc = parse_xml(self.package.get_part_str(&slide_path)?)?;
        {
            let sp_tree = doc
                .root
                .find_child_mut("cSld")
                .and_then(|c| c.find_child_mut("spTree"))
                .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
            let target = find_shape_recursive_mut(sp_tree, shape_id)
                .ok_or(EngineError::ShapeNotFound(shape_id))?;
            let nv = target
                .children
                .iter_mut()
                .filter_map(|n| match n {
                    XmlNode::Element(e)
                        if matches!(
                            e.local_name(),
                            "nvSpPr" | "nvPicPr" | "nvCxnSpPr" | "nvGraphicFramePr" | "nvGrpSpPr"
                        ) =>
                    {
                        Some(e)
                    }
                    _ => None,
                })
                .next()
                .ok_or(EngineError::MissingStructure("missing nv*Pr"))?;
            let cnv = nv
                .find_child_mut("cNvPr")
                .ok_or(EngineError::MissingStructure("missing cNvPr"))?;
            cnv.children.retain(|n| match n {
                XmlNode::Element(e) => e.local_name() != local_tag,
                XmlNode::Text(_) => true,
            });
            if let Some(el) = built_el {
                cnv.children.push(XmlNode::Element(el));
                canonicalize_ooxml_element(cnv);
            }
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

    pub fn get_shape_action_setting(
        &self,
        slide_index: usize,
        shape_id: u32,
        trigger: ActionTriggerKind,
    ) -> Result<ActionSetting, EngineError> {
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
        let sp_tree = doc
            .root
            .find_child("cSld")
            .and_then(|c| c.find_child("spTree"))
            .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
        let target = find_shape_recursive_ref(sp_tree, shape_id)
            .ok_or(EngineError::ShapeNotFound(shape_id))?;
        let nv = target
            .find_child("nvSpPr")
            .or_else(|| target.find_child("nvPicPr"))
            .or_else(|| target.find_child("nvCxnSpPr"))
            .or_else(|| target.find_child("nvGraphicFramePr"))
            .or_else(|| target.find_child("nvGrpSpPr"))
            .ok_or(EngineError::MissingStructure("missing nv*Pr"))?;
        let cnv = nv
            .find_child("cNvPr")
            .ok_or(EngineError::MissingStructure("missing cNvPr"))?;
        let local_tag = match trigger {
            ActionTriggerKind::MouseClick => "hlinkClick",
            ActionTriggerKind::MouseHover => "hlinkHover",
        };
        let hl = match cnv.find_child(local_tag) {
            Some(h) => h,
            None => return Ok(ActionSetting::None),
        };
        let action_attr = hl.attr("action").unwrap_or("");
        let rid = hl.attr("r:id").or_else(|| hl.attr("id")).unwrap_or("");
        let slide_rels = read_rels_map(&self.package, &slide_path);

        if action_attr == "ppaction://hlinkshowjump?jump=nextslide" {
            return Ok(ActionSetting::NextSlide);
        }
        if action_attr == "ppaction://hlinkshowjump?jump=previousslide" {
            return Ok(ActionSetting::PreviousSlide);
        }
        if action_attr == "ppaction://hlinkshowjump?jump=firstslide" {
            return Ok(ActionSetting::FirstSlide);
        }
        if action_attr == "ppaction://hlinkshowjump?jump=lastslide" {
            return Ok(ActionSetting::LastSlide);
        }
        if action_attr == "ppaction://hlinkshowjump?jump=lastslideviewed" {
            return Ok(ActionSetting::LastSlideViewed);
        }
        if action_attr == "ppaction://hlinkshowjump?jump=endshow" {
            return Ok(ActionSetting::EndShow);
        }
        if action_attr == "ppaction://hlinksldjump" {
            if let Some((_, tgt)) = slide_rels.get(rid) {
                if let Some(pos) = self.slide_paths.iter().position(|p| p == tgt) {
                    return Ok(ActionSetting::JumpToSlide(pos));
                }
            }
        }
        if let Some(rest) = action_attr.strip_prefix("ppaction://customshow?") {
            let mut sid = 0u32;
            let mut ret = false;
            for kv in rest.split('&') {
                if let Some(v) = kv.strip_prefix("id=") {
                    sid = v.parse::<u32>().unwrap_or(0);
                } else if let Some(v) = kv.strip_prefix("return=") {
                    ret = v == "true" || v == "1";
                }
            }
            return Ok(ActionSetting::CustomShow {
                show_id: sid,
                return_to_caller: ret,
            });
        }
        if let Some(m) = action_attr.strip_prefix("ppaction://macro?name=") {
            return Ok(ActionSetting::RunMacro(m.to_string()));
        }
        if let Some(v) = action_attr.strip_prefix("ppaction://ole?verb=") {
            return Ok(ActionSetting::OleVerb(v.to_string()));
        }
        if action_attr == "ppaction://noaction" {
            if let Some(snd) = hl.find_child("snd") {
                let s_name = snd.attr("name").unwrap_or("").to_string();
                let s_rid = snd.attr("r:embed").unwrap_or("");
                let wav_bytes = slide_rels
                    .get(s_rid)
                    .and_then(|(_, p)| self.package.get_part(p))
                    .map(|b| b.to_vec())
                    .unwrap_or_default();
                return Ok(ActionSetting::PlaySoundOnly {
                    sound_name: s_name,
                    wav_bytes,
                });
            }
        }
        if let Some((_, tgt)) = slide_rels.get(rid) {
            if action_attr == "ppaction://program" {
                return Ok(ActionSetting::RunProgram(tgt.clone()));
            }
            if action_attr == "ppaction://hlinkfile" {
                return Ok(ActionSetting::FileLink(tgt.clone()));
            }
            if tgt.starts_with("mailto:") {
                return Ok(ActionSetting::MailTo(tgt.clone()));
            }
            return Ok(ActionSetting::ExternalUrl(tgt.clone()));
        }
        Ok(ActionSetting::None)
    }

    pub fn add_embedded_font_odttf(
        &mut self,
        typeface: &str,
        style_slot: EmbeddedFontStyleSlot,
        sfnt_bytes: &[u8],
    ) -> Result<String, EngineError> {
        if sfnt_bytes.len() < 32 {
            return Err(EngineError::MissingStructure(
                "sfnt font payload must be at least 32 bytes",
            ));
        }
        self.flush_dirty_slide_docs();
        let seed = format!("{}::{:?}", typeface, style_slot);
        let (guid_16, guid_braced) = deterministic_guid_from_seed(&seed, sfnt_bytes);
        let odttf_bytes = obfuscate_sfnt_to_odttf(sfnt_bytes, &guid_16);
        let font_part_path = format!("ppt/fonts/{}.odttf", guid_braced);
        let rel_target = format!("fonts/{}.odttf", guid_braced);

        let mut tx = PartTransaction::new();
        ensure_ct_default(
            &self.package,
            &mut tx,
            "odttf",
            "application/vnd.openxmlformats-officedocument.obfuscatedFont",
        )?;
        ensure_ct_default(&self.package, &mut tx, "fntdata", "application/x-fontdata")?;
        tx.write_part(&self.package, &font_part_path, odttf_bytes);

        let mut pres_rels = read_rels_map(&self.package, "ppt/presentation.xml");
        let rid = append_slide_relationship(
            &self.package,
            &mut tx,
            "ppt/presentation.xml",
            &mut pres_rels,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/font",
            &rel_target,
            &font_part_path,
        )?;

        let pres_raw = tx
            .read_current(&self.package, "ppt/presentation.xml")
            .ok_or_else(|| {
                EngineError::Opc(OpcError::PartNotFound("ppt/presentation.xml".to_string()))
            })?
            .to_vec();
        let mut pres_doc = parse_xml(
            std::str::from_utf8(&pres_raw)
                .map_err(|_| EngineError::MissingStructure("non-utf8 presentation.xml"))?,
        )?;
        if pres_doc.root.find_child("embeddedFontLst").is_none() {
            pres_doc
                .root
                .children
                .push(XmlNode::Element(XmlElement::new("p:embeddedFontLst")));
        }
        if let Some(emb_lst) = pres_doc.root.find_child_mut("embeddedFontLst") {
            let mut target_emb: Option<&mut XmlElement> = None;
            for node in &mut emb_lst.children {
                if let XmlNode::Element(el) = node {
                    if el.local_name() == "embeddedFont"
                        && el
                            .find_child("font")
                            .and_then(|f| f.attr("typeface"))
                            .is_some_and(|tf| tf.eq_ignore_ascii_case(typeface))
                    {
                        target_emb = Some(el);
                        break;
                    }
                }
            }
            if let Some(existing) = target_emb {
                existing.children.retain(|n| match n {
                    XmlNode::Element(e) => e.local_name() != style_slot.local_tag(),
                    XmlNode::Text(_) => true,
                });
                let mut slot_el = XmlElement::new(style_slot.ooxml_tag());
                slot_el.set_attr("r:id", rid);
                existing.children.push(XmlNode::Element(slot_el));
                canonicalize_ooxml_element(existing);
            } else {
                let mut emb = XmlElement::new("p:embeddedFont");
                let mut f_el = XmlElement::new("p:font");
                f_el.set_attr("typeface", typeface);
                emb.children.push(XmlNode::Element(f_el));
                let mut slot_el = XmlElement::new(style_slot.ooxml_tag());
                slot_el.set_attr("r:id", rid);
                emb.children.push(XmlNode::Element(slot_el));
                canonicalize_ooxml_element(&mut emb);
                emb_lst.children.push(XmlNode::Element(emb));
            }
        }
        canonicalize_ooxml_element(&mut pres_doc.root);
        tx.write_part(
            &self.package,
            "ppt/presentation.xml",
            serialize_xml(&pres_doc).into_bytes(),
        );
        let committed = tx.finish(&mut self.package);
        let (is_b, is_i) = style_slot.flags();
        let _ = self.register_font_bytes(typeface, 0, is_b, is_i, sfnt_bytes.to_vec());
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(font_part_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart_authoring::{
        CategoryChartData, CategorySeriesAuthor, ChartAuthorLayoutOpts, ComboChartAuthorSpec,
        XlChartType, XL_CHART_TYPE_ALL_73,
    };
    use crate::table_authoring::{HtmlTableImportOpts, TableCellBorderBox};
    use crate::{DashPreset, Emu, PresetId, StrokeStyle};

    #[test]
    fn all_73_chart_types_combo_table_crud_html_sections_comments_actions_and_odttf_roundtrip() {
        assert_eq!(XL_CHART_TYPE_ALL_73.len(), 73);
        for &ct in &XL_CHART_TYPE_ALL_73 {
            assert_eq!(XlChartType::from_xl_code(ct.xl_code()), Some(ct));
        }

        let mut sess = PresentationSession::new_widescreen_16x9().expect("new session");
        let s1 = sess.add_slide(1).expect("add slide 1");

        let cat_data = CategoryChartData::with_two_level_categories(
            vec![
                "FY25".to_string(),
                "FY25".to_string(),
                "FY26".to_string(),
                "FY26".to_string(),
            ],
            vec![
                "H1".to_string(),
                "H2".to_string(),
                "H1".to_string(),
                "H2".to_string(),
            ],
        )
        .add_series(
            CategorySeriesAuthor::new("Bookings", vec![120.0, 145.0, 168.0, 210.0])
                .num_fmt("$#,##0")
                .data_labels(true),
        );
        let opts = ChartAuthorLayoutOpts {
            title: Some("Bookings & Margin".to_string()),
            show_data_table: true,
            ..Default::default()
        };

        let combo = ComboChartAuthorSpec {
            primary_type: XlChartType::ColumnClustered,
            primary_data: cat_data,
            secondary_type: XlChartType::LineMarkers,
            secondary_series: vec![CategorySeriesAuthor::new(
                "Gross Margin",
                vec![0.68, 0.71, 0.74, 0.77],
            )
            .num_fmt("0.0%")],
            secondary_value_num_fmt: Some("0%".to_string()),
            opts: opts.clone(),
        };
        let combo_sid = sess
            .add_combo_chart(
                0,
                &combo,
                Emu(457_200),
                Emu(685_800),
                Emu(5_486_400),
                Emu(4_114_800),
            )
            .expect("combo chart");
        assert!(combo_sid > 0);

        let pie3d_data = CategoryChartData::new(vec![
            "Cloud".to_string(),
            "Edge".to_string(),
            "On-Prem".to_string(),
        ])
        .add_series(CategorySeriesAuthor::new("Mix", vec![62.0, 24.0, 14.0]));
        let pie_sid = sess
            .add_chart_73(
                0,
                XlChartType::ConeColClustered,
                &pie3d_data,
                &opts,
                Emu(6_200_000),
                Emu(685_800),
                Emu(5_000_000),
                Emu(4_114_800),
            )
            .expect("cone3d chart");
        assert!(pie_sid > combo_sid);

        let html = r#"
        <table>
          <thead><tr><th>Region</th><th>Q1</th><th>Q2</th></tr></thead>
          <tbody>
            <tr><td style="font-weight:bold;color:#1e3a8a">APAC</td><td>$42M</td><td>$51M</td></tr>
            <tr><td>EMEA</td><td colspan="2" align="center">$98M Combined</td></tr>
          </tbody>
        </table>"#;
        let imported = sess
            .import_html_table_to_slides(html, &HtmlTableImportOpts::default())
            .expect("html table");
        assert_eq!(imported.len(), 1);
        let (tbl_slide, tbl_id) = imported[0];
        let r_added = sess
            .add_table_row(
                tbl_slide,
                tbl_id,
                Emu(365_760),
                &[
                    "Americas".to_string(),
                    "$84M".to_string(),
                    "$96M".to_string(),
                ],
            )
            .expect("add row");
        assert_eq!(r_added, 3);
        sess.add_table_column(
            tbl_slide,
            tbl_id,
            Emu(1_371_600),
            &[
                "YoY".to_string(),
                "+21%".to_string(),
                "+18%".to_string(),
                "+25%".to_string(),
            ],
        )
        .expect("add col");
        let diag_stroke = StrokeStyle {
            color: RgbColor {
                r: 0xDC,
                g: 0x26,
                b: 0x26,
            },
            alpha: 255,
            width: Emu(12_700),
            dash: DashPreset::Solid,
            head_end: crate::ArrowEndKind::None,
            tail_end: crate::ArrowEndKind::None,
        };
        let bbox = TableCellBorderBox::uniform_outline(diag_stroke)
            .with_diagonals(Some(diag_stroke), None);
        sess.set_table_cell_borders(tbl_slide, tbl_id, 0, 0, &bbox)
            .expect("diag border");

        let sec_guid = sess
            .add_section("Executive Summary", &[0, s1])
            .expect("add section");
        assert_eq!(sess.list_sections().unwrap().len(), 1);
        sess.rename_section(&sec_guid, "Board Overview")
            .expect("rename section");
        assert_eq!(sess.list_sections().unwrap()[0].name, "Board Overview");

        let cm_idx = sess
            .add_slide_comment(0, "Jin Park", "JP", 48.0, 64.0, "Verify APAC FX rate", None)
            .expect("add comment");
        assert_eq!(cm_idx, 1);
        assert_eq!(
            sess.slide_comments(0).unwrap()[0].text,
            "Verify APAC FX rate"
        );

        let cs_id = sess
            .add_custom_show("Short Pitch", &[0, tbl_slide])
            .expect("custom show");
        assert_eq!(sess.list_custom_shows().unwrap().len(), 1);

        let btn_id = sess
            .add_preset_shape(
                0,
                PresetId::RECT,
                Emu(457_200),
                Emu(5_486_400),
                Emu(1_828_800),
                Emu(548_640),
                Some(RgbColor {
                    r: 0x25,
                    g: 0x63,
                    b: 0xEB,
                }),
                Some("Next"),
            )
            .expect("button");
        sess.set_shape_action_setting(
            0,
            btn_id,
            ActionTriggerKind::MouseClick,
            &ActionSetting::CustomShow {
                show_id: cs_id,
                return_to_caller: true,
            },
        )
        .expect("set action");
        assert_eq!(
            sess.get_shape_action_setting(0, btn_id, ActionTriggerKind::MouseClick)
                .unwrap(),
            ActionSetting::CustomShow {
                show_id: cs_id,
                return_to_caller: true,
            }
        );

        let mut fake_sfnt = vec![0u8; 64];
        fake_sfnt[0..4].copy_from_slice(&0x0001_0000u32.to_be_bytes());
        let fpath = sess
            .add_embedded_font_odttf("CleanSans", EmbeddedFontStyleSlot::Regular, &fake_sfnt)
            .expect("embed odttf");
        let raw_odttf = sess.package().get_part(&fpath).expect("odttf part");
        assert_ne!(&raw_odttf[0..4], &fake_sfnt[0..4]);
        let deob = crate::deobfuscate_odttf_bytes(&raw_odttf, &fpath).expect("deobfuscate");
        assert_eq!(deob, fake_sfnt);
    }
}
