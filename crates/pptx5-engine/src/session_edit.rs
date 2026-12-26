use crate::xml_builders::*;
use crate::*;
use pptx5_model::{parse_graphic_frame, parse_leaf_shape, RawSceneNode};
use pptx5_opc::{normalize_opc_path, rels_path_for};
use pptx5_xml::{canonicalize_ooxml_element, parse_xml, serialize_xml, XmlElement, XmlNode};
use std::collections::BTreeMap;
use std::sync::Arc;

impl PresentationSession {
    pub fn apply(&mut self, cmd: EditCommand) -> Result<(), EngineError> {
        self.apply_batch(std::slice::from_ref(&cmd))
    }

    pub fn apply_patch(&mut self, patch: ShapePatchBuilder) -> Result<(), EngineError> {
        let cmds = patch.into_commands();
        self.apply_batch(&cmds)
    }

    pub fn apply_table(&mut self, table: TableBuilder) -> Result<(), EngineError> {
        self.apply(table.into_command())
    }

    pub fn apply_table_cell_patch(
        &mut self,
        patch: TableCellPatchBuilder,
    ) -> Result<(), EngineError> {
        self.apply(patch.into_command())
    }

    pub fn apply_chart(&mut self, chart: ChartBuilder) -> Result<(), EngineError> {
        self.apply(chart.into_command())
    }

    pub fn apply_chart_value_patch(
        &mut self,
        patch: ChartValuePatchBuilder,
    ) -> Result<(), EngineError> {
        self.apply(patch.into_command())
    }

    fn sync_cached_shapes_from_elements<'a, I>(&self, slide_idx: usize, pairs: I)
    where
        I: IntoIterator<Item = (u32, &'a XmlElement)>,
    {
        let mut cache = self.slide_cache.borrow_mut();
        let rc_ctx = match cache.get_mut(&slide_idx) {
            Some(c) => c,
            None => return,
        };
        let ctx = Arc::make_mut(rc_ctx);
        for (sid, xml_el) in pairs {
            let updated_node = match xml_el.local_name() {
                "sp" | "cxnSp" | "pic" => {
                    parse_leaf_shape(xml_el, &ctx.theme, &ctx.color_map).map(RawSceneNode::leaf)
                }
                "graphicFrame" => parse_graphic_frame(xml_el, &ctx.theme, &ctx.color_map),
                _ => None,
            };
            match updated_node {
                Some(node) => {
                    if !replace_raw_node_by_id(&mut ctx.tree, sid, node) {
                        cache.remove(&slide_idx);
                        return;
                    }
                }
                None => {
                    cache.remove(&slide_idx);
                    return;
                }
            }
        }
    }

    pub fn apply_batch(&mut self, cmds: &[EditCommand]) -> Result<(), EngineError> {
        if cmds.is_empty() {
            return Ok(());
        }
        let slide_idx = cmds[0].slide_index();
        let slide_path = self
            .slide_paths
            .get(slide_idx)
            .ok_or(EngineError::InvalidSlideIndex(slide_idx))?
            .clone();

        for cmd in cmds {
            if cmd.slide_index() != slide_idx {
                return Err(EngineError::MissingStructure(
                    "apply_batch requires commands on the same slide",
                ));
            }
        }

        let all_in_slide_leaf_or_table = cmds.iter().all(|c| {
            !matches!(
                c,
                EditCommand::AddTable { .. }
                    | EditCommand::AddChart { .. }
                    | EditCommand::PatchChartValue { .. }
            )
        });

        if all_in_slide_leaf_or_table {
            self.ensure_live_slide_doc(slide_idx)?;
            let mut deltas: Vec<ShapeXmlDelta> = Vec::with_capacity(cmds.len());
            {
                let mut docs = self.live_slide_docs.borrow_mut();
                let doc = docs
                    .get_mut(&slide_idx)
                    .ok_or(EngineError::InvalidSlideIndex(slide_idx))?;
                let sp_tree = doc
                    .root
                    .find_child_mut("cSld")
                    .and_then(|c| c.find_child_mut("spTree"))
                    .ok_or(EngineError::MissingStructure("missing p:spTree"))?;

                for cmd in cmds {
                    let sid = cmd.shape_id();
                    if find_shape_recursive_ref(sp_tree, sid).is_none() {
                        return Err(EngineError::ShapeNotFound(sid));
                    }
                }

                for cmd in cmds {
                    let sid = cmd.shape_id();
                    let target_sp = find_shape_recursive_mut(sp_tree, sid)
                        .ok_or(EngineError::ShapeNotFound(sid))?;
                    if let Some(existing) = deltas.iter_mut().find(|d| d.shape_id == sid) {
                        apply_cmd_to_element(target_sp, cmd)?;
                        existing.after_el = target_sp.clone();
                    } else {
                        let before_el = target_sp.clone();
                        apply_cmd_to_element(target_sp, cmd)?;
                        let after_el = target_sp.clone();
                        deltas.push(ShapeXmlDelta {
                            shape_id: sid,
                            before_el,
                            after_el,
                        });
                    }
                }
            }
            let was_dirty_before = self
                .dirty_slide_xml
                .borrow()
                .get(&slide_idx)
                .copied()
                .unwrap_or(false);
            self.sync_cached_shapes_from_elements(
                slide_idx,
                deltas.iter().map(|d| (d.shape_id, &d.after_el)),
            );
            self.dirty_slide_xml.borrow_mut().insert(slide_idx, true);
            self.push_undo_entry(UndoEntry::FastSlideShapes {
                slide_index: slide_idx,
                was_dirty_before,
                deltas,
            });
            self.redo_stack.clear();
            return Ok(());
        }

        self.flush_dirty_slide_docs();

        let mut tx = PartTransaction::new();
        let slide_before = self
            .package
            .get_part(&slide_path)
            .ok_or_else(|| EngineError::Opc(OpcError::PartNotFound(slide_path.clone())))?
            .to_vec();
        let slide_before_str = std::str::from_utf8(&slide_before)
            .map_err(|_| EngineError::MissingStructure("non-utf8 slide xml"))?;
        let mut doc = parse_xml(slide_before_str)?;

        let mut live_rels = read_rels_map(&self.package, &slide_path);

        for cmd in cmds {
            match *cmd {
                EditCommand::AddTable {
                    shape_id, ref spec, ..
                } => {
                    let sp_tree = doc
                        .root
                        .find_child_mut("cSld")
                        .and_then(|c| c.find_child_mut("spTree"))
                        .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
                    let gf_el = build_table_graphic_frame_xml(shape_id, spec);
                    sp_tree.children.push(XmlNode::Element(gf_el));
                }
                EditCommand::AddChart {
                    shape_id, ref spec, ..
                } => {
                    let chart_idx = next_available_chart_index(&self.package, &tx);
                    let chart_part_path = format!("ppt/charts/chart{}.xml", chart_idx);
                    let rel_target = format!("../charts/chart{}.xml", chart_idx);
                    let rid = append_slide_relationship(
                        &self.package,
                        &mut tx,
                        &slide_path,
                        &mut live_rels,
                        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart",
                        &rel_target,
                        &chart_part_path,
                    )?;
                    ensure_chart_content_type(&self.package, &mut tx, &chart_part_path)?;
                    let mut chart_doc = build_chart_space_document(spec);
                    let xlsx_bytes = sync_chart_doc_to_xlsx_bytes(&chart_doc.root)?;
                    write_chart_embedded_workbook(
                        &self.package,
                        &mut tx,
                        &chart_part_path,
                        chart_idx,
                        xlsx_bytes,
                    );
                    let mut ext_data = XmlElement::new("c:externalData");
                    ext_data.set_attr("r:id", "rId1");
                    ext_data
                        .children
                        .push(XmlNode::Element(c_val_el("c:autoUpdate", "0")));
                    chart_doc.root.children.push(XmlNode::Element(ext_data));
                    canonicalize_ooxml_element(&mut chart_doc.root);
                    let chart_bytes = serialize_xml(&chart_doc).into_bytes();
                    tx.write_part(&self.package, &chart_part_path, chart_bytes);

                    let sp_tree = doc
                        .root
                        .find_child_mut("cSld")
                        .and_then(|c| c.find_child_mut("spTree"))
                        .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
                    let gf_el = build_chart_graphic_frame_xml(shape_id, spec, &rid);
                    sp_tree.children.push(XmlNode::Element(gf_el));
                }
                EditCommand::PatchChartValue {
                    shape_id,
                    ref patch,
                    ..
                } => {
                    let sp_tree = doc
                        .root
                        .find_child_mut("cSld")
                        .and_then(|c| c.find_child_mut("spTree"))
                        .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
                    let gf = find_shape_recursive_mut(sp_tree, shape_id)
                        .ok_or(EngineError::ShapeNotFound(shape_id))?;
                    let rid = extract_chart_rel_id(gf)
                        .ok_or(EngineError::MissingStructure("target is not a c:chart"))?;
                    let (_, chart_part_path) = live_rels
                        .get(&rid)
                        .cloned()
                        .ok_or(EngineError::MissingStructure("missing chart relationship"))?;
                    let chart_raw = tx
                        .read_current(&self.package, &chart_part_path)
                        .ok_or_else(|| {
                            EngineError::Opc(OpcError::PartNotFound(chart_part_path.clone()))
                        })?
                        .to_vec();
                    let chart_str = std::str::from_utf8(&chart_raw)
                        .map_err(|_| EngineError::MissingStructure("non-utf8 chart xml"))?;
                    let mut chart_doc = parse_xml(chart_str)?;
                    apply_chart_value_patch_to_doc(&mut chart_doc.root, patch)?;
                    let chart_rels_path = rels_path_for(&chart_part_path);
                    if let Some(crels_raw) = tx.read_current(&self.package, &chart_rels_path) {
                        if let Ok(crels_str) = std::str::from_utf8(&crels_raw) {
                            if let Ok(crels_doc) = parse_xml(crels_str) {
                                let mut target_xlsx: Option<String> = None;
                                for rel in crels_doc.root.child_elements() {
                                    if rel.local_name() == "Relationship" {
                                        if let Some(tgt) = rel.attr("Target") {
                                            if tgt.to_ascii_lowercase().ends_with(".xlsx") {
                                                target_xlsx =
                                                    Some(normalize_opc_path(&chart_part_path, tgt));
                                                break;
                                            }
                                        }
                                    }
                                }
                                if let Some(xp) = target_xlsx {
                                    let synced_xlsx =
                                        sync_chart_doc_to_xlsx_bytes(&chart_doc.root)?;
                                    tx.write_part(&self.package, &xp, synced_xlsx);
                                }
                            }
                        }
                    }
                    let updated_chart = serialize_xml(&chart_doc).into_bytes();
                    tx.write_part(&self.package, &chart_part_path, updated_chart);
                }
                ref other_cmd => {
                    let sp_tree = doc
                        .root
                        .find_child_mut("cSld")
                        .and_then(|c| c.find_child_mut("spTree"))
                        .ok_or(EngineError::MissingStructure("missing p:spTree"))?;
                    let target_sp = find_shape_recursive_mut(sp_tree, other_cmd.shape_id())
                        .ok_or_else(|| EngineError::ShapeNotFound(other_cmd.shape_id()))?;
                    apply_cmd_to_element(target_sp, other_cmd)?;
                }
            }
        }

        let slide_after = serialize_xml(&doc).into_bytes();
        tx.write_part(&self.package, &slide_path, slide_after);
        let committed = tx.finish(&mut self.package);
        for snap in &committed {
            self.invalidate_part_cache(&snap.part_path);
        }
        self.push_undo_entry(UndoEntry::Parts(committed));
        self.redo_stack.clear();
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        match self.undo_stack.pop() {
            Some(UndoEntry::FastSlideShapes {
                slide_index,
                was_dirty_before,
                deltas,
            }) => {
                {
                    let mut docs = self.live_slide_docs.borrow_mut();
                    if let Some(doc) = docs.get_mut(&slide_index) {
                        if let Some(sp_tree) = doc
                            .root
                            .find_child_mut("cSld")
                            .and_then(|c| c.find_child_mut("spTree"))
                        {
                            for d in deltas.iter().rev() {
                                if let Some(slot) = find_shape_recursive_mut(sp_tree, d.shape_id) {
                                    *slot = d.before_el.clone();
                                }
                            }
                        }
                    }
                }
                self.sync_cached_shapes_from_elements(
                    slide_index,
                    deltas.iter().map(|d| (d.shape_id, &d.before_el)),
                );
                if was_dirty_before {
                    self.dirty_slide_xml.borrow_mut().insert(slide_index, true);
                } else {
                    self.dirty_slide_xml.borrow_mut().remove(&slide_index);
                }
                self.redo_stack.push(UndoEntry::FastSlideShapes {
                    slide_index,
                    was_dirty_before,
                    deltas,
                });
                true
            }
            Some(UndoEntry::Parts(snaps)) => {
                self.flush_dirty_slide_docs();
                let mut touches_slide_list = false;
                for snap in snaps.iter().rev() {
                    if snap.part_path.contains("presentation.xml")
                        || snap.part_path.starts_with("ppt/slides/")
                    {
                        touches_slide_list = true;
                    }
                    match snap.before {
                        Some(ref bytes) => self.package.set_part(&snap.part_path, bytes.clone()),
                        None => {
                            self.package.remove_part(&snap.part_path);
                        }
                    }
                    self.invalidate_part_cache(&snap.part_path);
                }
                if touches_slide_list {
                    let _ = self.rebuild_slide_paths_from_presentation();
                }
                self.redo_stack.push(UndoEntry::Parts(snaps));
                true
            }
            None => false,
        }
    }

    pub fn redo(&mut self) -> bool {
        match self.redo_stack.pop() {
            Some(UndoEntry::FastSlideShapes {
                slide_index,
                was_dirty_before,
                deltas,
            }) => {
                {
                    let mut docs = self.live_slide_docs.borrow_mut();
                    if let Some(doc) = docs.get_mut(&slide_index) {
                        if let Some(sp_tree) = doc
                            .root
                            .find_child_mut("cSld")
                            .and_then(|c| c.find_child_mut("spTree"))
                        {
                            for d in &deltas {
                                if let Some(slot) = find_shape_recursive_mut(sp_tree, d.shape_id) {
                                    *slot = d.after_el.clone();
                                }
                            }
                        }
                    }
                }
                self.sync_cached_shapes_from_elements(
                    slide_index,
                    deltas.iter().map(|d| (d.shape_id, &d.after_el)),
                );
                self.dirty_slide_xml.borrow_mut().insert(slide_index, true);
                self.push_undo_entry(UndoEntry::FastSlideShapes {
                    slide_index,
                    was_dirty_before,
                    deltas,
                });
                true
            }
            Some(UndoEntry::Parts(snaps)) => {
                self.flush_dirty_slide_docs();
                let mut touches_slide_list = false;
                for snap in &snaps {
                    if snap.part_path.contains("presentation.xml")
                        || snap.part_path.starts_with("ppt/slides/")
                    {
                        touches_slide_list = true;
                    }
                    match snap.after {
                        Some(ref bytes) => self.package.set_part(&snap.part_path, bytes.clone()),
                        None => {
                            self.package.remove_part(&snap.part_path);
                        }
                    }
                    self.invalidate_part_cache(&snap.part_path);
                }
                if touches_slide_list {
                    let _ = self.rebuild_slide_paths_from_presentation();
                }
                self.push_undo_entry(UndoEntry::Parts(snaps));
                true
            }
            None => false,
        }
    }

    pub fn export_pptx(&self) -> Result<Vec<u8>, EngineError> {
        let dirty = self.dirty_slide_xml.borrow();
        if dirty.is_empty() {
            return Ok(self.package.to_bytes()?);
        }
        let docs = self.live_slide_docs.borrow();
        let mut overrides = BTreeMap::new();
        for (&idx, &is_dirty) in dirty.iter() {
            if is_dirty {
                if let (Some(path), Some(doc)) = (self.slide_paths.get(idx), docs.get(&idx)) {
                    overrides.insert(
                        path.trim_start_matches('/').to_string(),
                        serialize_xml(doc).into_bytes(),
                    );
                }
            }
        }
        Ok(self.package.to_bytes_with_overrides(&overrides)?)
    }

    /// Returns `true` when this package's `[Content_Types].xml` marks `/ppt/presentation.xml`
    /// as an OOXML slide show (`.ppsx`, `presentationml.slideshow.main+xml`).
    pub fn is_slideshow_package(&self) -> bool {
        self.package
            .get_part_str("[Content_Types].xml")
            .map(|ct| ct.contains("presentationml.slideshow.main+xml"))
            .unwrap_or(false)
    }

    /// Exports the presentation as an OOXML slide show (`.ppsx`) package by writing
    /// `application/vnd.openxmlformats-officedocument.presentationml.slideshow.main+xml` for
    /// `/ppt/presentation.xml` in `[Content_Types].xml`.
    pub fn export_ppsx(&self) -> Result<Vec<u8>, EngineError> {
        const PRES_CT: &str =
            "application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml";
        const SHOW_CT: &str =
            "application/vnd.openxmlformats-officedocument.presentationml.slideshow.main+xml";
        const TMPL_CT: &str =
            "application/vnd.openxmlformats-officedocument.presentationml.template.main+xml";

        let mut overrides = BTreeMap::new();
        {
            let dirty = self.dirty_slide_xml.borrow();
            let docs = self.live_slide_docs.borrow();
            for (&idx, &is_dirty) in dirty.iter() {
                if is_dirty {
                    if let (Some(path), Some(doc)) = (self.slide_paths.get(idx), docs.get(&idx)) {
                        overrides.insert(
                            path.trim_start_matches('/').to_string(),
                            serialize_xml(doc).into_bytes(),
                        );
                    }
                }
            }
        }

        let ct_str = self.package.get_part_str("[Content_Types].xml")?;
        let mut ct_doc = parse_xml(&*ct_str)?;
        let mut updated = false;
        for node in &mut ct_doc.root.children {
            if let XmlNode::Element(child) = node {
                if child.local_name() == "Override" {
                    let part = child.attr("PartName").unwrap_or("");
                    if part.eq_ignore_ascii_case("/ppt/presentation.xml") {
                        child.set_attr("ContentType", SHOW_CT);
                        updated = true;
                    }
                }
            }
        }
        if !updated {
            let rewritten = ct_str.replace(PRES_CT, SHOW_CT).replace(TMPL_CT, SHOW_CT);
            overrides.insert("[Content_Types].xml".to_string(), rewritten.into_bytes());
        } else {
            overrides.insert(
                "[Content_Types].xml".to_string(),
                serialize_xml(&ct_doc).into_bytes(),
            );
        }
        Ok(self.package.to_bytes_with_overrides(&overrides)?)
    }
}
