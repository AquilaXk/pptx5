use super::*;
use crate::{
    append_slide_relationship, decode_image_rgba, encode_png_rgba, find_shape_recursive_mut,
    read_rels_map, EditCommand, Emu, EngineError, PartTransaction, PresentationSession, RgbColor,
    TableCellSpec, TableFlags, TableSpec, TextAlign, UndoEntry,
};
use pptx5_opc::{rels_path_for, OpcPackage};
use pptx5_xml::{
    canonicalize_ooxml_element, parse_xml, serialize_xml, XmlDocument, XmlElement, XmlNode,
};
use std::collections::BTreeMap;

impl PresentationSession {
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
