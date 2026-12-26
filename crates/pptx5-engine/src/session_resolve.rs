use crate::xml_builders::*;
use crate::*;
use pptx5_model::{
    apply_color_map_override, extract_bg_fill, parse_chart_space_xml, parse_color_map,
    parse_non_placeholder_template_nodes, parse_scene_tree_children, parse_smartart_dsp_drawing,
    synthesize_smartart_from_data_model, ExtraShapeEffects, GeometrySource, MasterTextStyles,
    NineLevelStyleSheet, RawSceneNode, RawShapeStyle, RawSmartArtRef, RawTableStylesXml,
    ThemePalette,
};
use pptx5_query::{execute_hierarchical_query_with_text, TextQueryContext};
use pptx5_xml::{canonicalize_ooxml_element, parse_xml, serialize_xml, XmlElement, XmlNode};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

fn prefix_scene_node_rel_ids(node: &mut RawSceneNode, prefix: &str) {
    match node {
        RawSceneNode::Leaf(leaf) => {
            if let Some(ref mut f) = leaf.fill {
                f.prefix_rel_ids(prefix);
            }
            for p in &mut leaf.paragraphs {
                if let Some(pptx5_model::BulletMode::Picture { ref mut rel_id }) =
                    p.p_style.bullet_mode
                {
                    if !rel_id.is_empty() && !rel_id.contains("::") {
                        *rel_id = format!("{}::{}", prefix, rel_id);
                    }
                }
            }
        }
        RawSceneNode::Group(grp) => {
            if let Some(ref mut gf) = grp.group_fill {
                gf.prefix_rel_ids(prefix);
            }
            for ch in &mut grp.children {
                prefix_scene_node_rel_ids(ch, prefix);
            }
        }
        RawSceneNode::Table(tbl) => {
            for cell in &mut tbl.cells {
                if let Some(ref mut cf) = cell.fill {
                    cf.prefix_rel_ids(prefix);
                }
                for p in &mut cell.paragraphs {
                    if let Some(pptx5_model::BulletMode::Picture { ref mut rel_id }) =
                        p.p_style.bullet_mode
                    {
                        if !rel_id.is_empty() && !rel_id.contains("::") {
                            *rel_id = format!("{}::{}", prefix, rel_id);
                        }
                    }
                }
            }
        }
        RawSceneNode::Chart(_) | RawSceneNode::SmartArt(_) => {}
    }
}

/// Options controlling how a [`PresentationSession`] is opened.
///
/// Hosts that supply their own font database (or run inside a sandbox) can set
/// `isolated_fonts = true` together with `shared_font_db` so that opening, laying out,
/// rasterizing, and exporting PDF never probe the host filesystem for fonts.
#[non_exhaustive]
#[derive(Clone, Default)]
pub struct OpenOptions {
    pub zip_policy: ZipSecurityPolicy,
    pub isolated_fonts: bool,
    pub shared_font_db: Option<Arc<dyn SharedFontDb>>,
}

impl std::fmt::Debug for OpenOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenOptions")
            .field("zip_policy", &self.zip_policy)
            .field("isolated_fonts", &self.isolated_fonts)
            .field("has_shared_font_db", &self.shared_font_db.is_some())
            .finish()
    }
}

impl OpenOptions {
    /// Applies [`ArchiveLimits`] to the underlying ZIP security policy.
    #[must_use]
    pub fn with_limits(mut self, limits: ArchiveLimits) -> Self {
        self.zip_policy = ZipSecurityPolicy::from(limits);
        self
    }

    /// Sets an explicit [`ZipSecurityPolicy`].
    #[must_use]
    pub fn with_zip_policy(mut self, policy: ZipSecurityPolicy) -> Self {
        self.zip_policy = policy;
        self
    }

    /// Disables all host filesystem font probing during open, layout, rasterization, and PDF export.
    #[must_use]
    pub fn with_isolated_fonts(mut self, isolated: bool) -> Self {
        self.isolated_fonts = isolated;
        self
    }

    /// Injects a host [`SharedFontDb`] into the session's [`FontRegistry`] before embedded fonts
    /// are loaded.
    #[must_use]
    pub fn with_shared_font_db(mut self, db: Arc<dyn SharedFontDb>) -> Self {
        self.shared_font_db = Some(db);
        self
    }
}

impl PresentationSession {
    /// Opens a decrypted `.pptx`/`.ppsx`/`.potx` package with the default
    /// [`ZipSecurityPolicy`] derived from `limits` (external relationships quarantined).
    pub fn open(bytes: &[u8], limits: ArchiveLimits) -> Result<Self, EngineError> {
        Self::open_with_policy(bytes, ZipSecurityPolicy::from(limits))
    }

    /// Opens a decrypted package with an explicit ZIP / relationship security policy.
    ///
    /// Encryption is the host's concern: pass the already-decrypted package bytes here and
    /// encrypt the bytes returned by [`PresentationSession::export_pptx`] if required.
    pub fn open_with_policy(bytes: &[u8], policy: ZipSecurityPolicy) -> Result<Self, EngineError> {
        Self::open_with_options(bytes, &OpenOptions::default().with_zip_policy(policy))
    }

    /// Opens a decrypted package with explicit ZIP security, font isolation, and host font DB options.
    pub fn open_with_options(bytes: &[u8], options: &OpenOptions) -> Result<Self, EngineError> {
        Self::from_package_with_options(
            OpcPackage::from_bytes_with_policy(bytes, options.zip_policy)?,
            options,
        )
    }

    /// Builds a session over an already-opened (and policy-checked) package.
    pub fn from_package(package: OpcPackage) -> Result<Self, EngineError> {
        Self::from_package_with_options(package, &OpenOptions::default())
    }

    /// Builds a session over an already-opened package with explicit font isolation and host font DB.
    pub fn from_package_with_options(
        package: OpcPackage,
        options: &OpenOptions,
    ) -> Result<Self, EngineError> {
        let pres_xml = package.get_part_str("ppt/presentation.xml")?;
        let pres_doc = parse_xml(pres_xml)?;
        let pres_rels = read_rels_map(&package, "ppt/presentation.xml");

        let mut slide_width = Emu(9_144_000);
        let mut slide_height = Emu(6_858_000);
        if let Some(sz) = pres_doc.root.find_child("sldSz") {
            if let Some(cx) = sz.attr_i64("cx") {
                slide_width = Emu(cx);
            }
            if let Some(cy) = sz.attr_i64("cy") {
                slide_height = Emu(cy);
            }
        }

        let raw_default_text_style = pres_doc.root.find_child("defaultTextStyle").cloned();

        let table_styles_path = find_related_by_suffix(&pres_rels, "/tableStyles")
            .unwrap_or_else(|| "ppt/tableStyles.xml".to_string());
        let raw_table_styles = package
            .get_part_str(&table_styles_path)
            .ok()
            .and_then(|s| parse_xml(s).ok())
            .map(|doc| RawTableStylesXml::from_xml(&doc.root));

        let pres_scope = pres_doc.root_namespace_scope();
        let mut slide_paths = Vec::new();
        if let Some(id_lst) = pres_doc
            .root
            .find_child_ns(pptx5_xml::ns::PML, "sldIdLst", &pres_scope)
            .or_else(|| pres_doc.root.find_child("sldIdLst"))
        {
            let id_lst_scope = pres_scope.child_for(id_lst);
            for sld_id in id_lst.child_elements() {
                if sld_id.local_name() == "sldId" {
                    if let Some(rid) = sld_id
                        .attr_ns(pptx5_xml::ns::REL, "id", &id_lst_scope)
                        .or_else(|| sld_id.attr("r:id"))
                        .or_else(|| sld_id.attr("id"))
                    {
                        if let Some((_, target)) = pres_rels.get(rid) {
                            slide_paths.push(target.clone());
                        }
                    }
                }
            }
        }

        let mut font_reg = if options.isolated_fonts {
            match options.shared_font_db.as_ref() {
                Some(db) => FontRegistry::with_isolated_shared_font_db(Arc::clone(db)),
                None => FontRegistry::new_isolated(),
            }
        } else {
            match options.shared_font_db.as_ref() {
                Some(db) => FontRegistry::with_shared_font_db(Arc::clone(db)),
                None => FontRegistry::new(),
            }
        };
        if let Some(emb_lst) = pres_doc
            .root
            .find_child_ns(pptx5_xml::ns::PML, "embeddedFontLst", &pres_scope)
            .or_else(|| pres_doc.root.find_child("embeddedFontLst"))
        {
            let emb_lst_scope = pres_scope.child_for(emb_lst);
            for emb_font in emb_lst.child_elements() {
                if emb_font.local_name() != "embeddedFont" {
                    continue;
                }
                let emb_font_scope = emb_lst_scope.child_for(emb_font);
                let typeface = emb_font
                    .find_child("font")
                    .and_then(|f| f.attr("typeface"))
                    .unwrap_or("")
                    .trim();
                if typeface.is_empty() {
                    continue;
                }
                for &(tag, is_b, is_i) in &[
                    ("regular", false, false),
                    ("bold", true, false),
                    ("italic", false, true),
                    ("boldItalic", true, true),
                ] {
                    if let Some(face_el) = emb_font.find_child(tag) {
                        if let Some(rid) = face_el
                            .attr_ns(pptx5_xml::ns::REL, "id", &emb_font_scope)
                            .or_else(|| face_el.attr("r:id"))
                            .or_else(|| face_el.attr("id"))
                        {
                            if let Some((_, target)) = pres_rels.get(rid) {
                                if let Some(raw_fnt) = package.get_part(target) {
                                    if let Some(sfnt) = decode_embedded_font_bytes(&raw_fnt, target)
                                    {
                                        let _ = font_reg
                                            .register_font_bytes(typeface, 0, is_b, is_i, sfnt);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(Self {
            package,
            slide_width,
            slide_height,
            slide_paths,
            raw_default_text_style,
            raw_table_styles,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_undo_steps: DEFAULT_MAX_UNDO_STEPS,
            max_cached_slides: DEFAULT_MAX_CACHED_SLIDES,
            slide_cache: SyncCell::new(HashMap::new()),
            live_slide_docs: SyncCell::new(HashMap::new()),
            dirty_slide_xml: SyncCell::new(HashMap::new()),
            font_registry: SyncCell::new(font_reg),
        })
    }

    pub fn slide_count(&self) -> usize {
        self.slide_paths.len()
    }

    pub fn slide_dimensions(&self) -> (Emu, Emu) {
        (self.slide_width, self.slide_height)
    }

    pub fn package(&self) -> &OpcPackage {
        &self.package
    }

    pub fn register_font_bytes(
        &self,
        family_hint: &str,
        face_index: usize,
        bold: bool,
        italic: bool,
        bytes: Vec<u8>,
    ) -> bool {
        let ok = self
            .font_registry
            .borrow_mut()
            .register_font_bytes(family_hint, face_index, bold, italic, bytes)
            .is_some();
        if ok {
            self.slide_cache.borrow_mut().clear();
        }
        ok
    }

    pub fn set_shared_font_db(&self, db: Arc<dyn SharedFontDb>) {
        self.font_registry.borrow_mut().set_shared_font_db(db);
        self.slide_cache.borrow_mut().clear();
    }

    /// Enables or disables isolated font mode (disabling all host filesystem font probing).
    pub fn set_isolated_fonts(&self, isolated: bool) {
        self.font_registry.borrow_mut().set_isolated_fonts(isolated);
        self.slide_cache.borrow_mut().clear();
    }

    /// Returns `true` when this session's font registry has filesystem probing disabled.
    pub fn is_isolated_fonts(&self) -> bool {
        self.font_registry.borrow().is_isolated()
    }

    pub fn set_max_undo_steps(&mut self, max_steps: usize) {
        self.max_undo_steps = max_steps.max(1);
        if self.undo_stack.len() > self.max_undo_steps {
            let excess = self.undo_stack.len() - self.max_undo_steps;
            self.undo_stack.drain(0..excess);
        }
    }

    pub(crate) fn push_undo_entry(&mut self, entry: UndoEntry) {
        if self.undo_stack.len() >= self.max_undo_steps {
            let excess = self.undo_stack.len() + 1 - self.max_undo_steps;
            self.undo_stack.drain(0..excess);
        }
        self.undo_stack.push(entry);
    }

    pub(crate) fn slide_background_color(&self, index: usize) -> Result<RgbColor, EngineError> {
        Ok(self.get_cached_slide_context(index)?.background)
    }

    pub fn slide_background_fill(&self, index: usize) -> Result<FillStyle, EngineError> {
        Ok(self
            .get_cached_slide_context(index)?
            .background_fill
            .clone())
    }

    pub fn slide_background_shader(
        &self,
        index: usize,
    ) -> Result<pptx5_raster::SlideBackgroundShader, EngineError> {
        let ctx = self.get_cached_slide_context(index)?;
        Ok(pptx5_raster::SlideBackgroundShader::new(
            ctx.background_fill.clone(),
            ctx.background,
            self.slide_width,
            self.slide_height,
        ))
    }

    pub fn slide_header_footer(&self, index: usize) -> Result<HeaderFooterVisibility, EngineError> {
        Ok(self.get_cached_slide_context(index)?.header_footer)
    }

    pub fn set_slide_header_footer(
        &mut self,
        index: usize,
        visibility: HeaderFooterVisibility,
    ) -> Result<(), EngineError> {
        self.ensure_live_slide_doc(index)?;
        {
            let mut docs = self.live_slide_docs.borrow_mut();
            let doc = docs
                .get_mut(&index)
                .ok_or(EngineError::InvalidSlideIndex(index))?;
            doc.root
                .children
                .retain(|n| !matches!(n, XmlNode::Element(e) if e.local_name() == "hf"));
            let attrs = visibility.to_ooxml_hf_attributes();
            if !attrs.is_empty() {
                let mut hf_el = XmlElement::new("p:hf");
                for (k, v) in attrs {
                    hf_el.set_attr(k, v);
                }
                doc.root.children.push(XmlNode::Element(hf_el));
                canonicalize_ooxml_element(&mut doc.root);
            }
        }
        self.dirty_slide_xml.borrow_mut().insert(index, true);
        self.slide_cache.borrow_mut().remove(&index);
        self.flush_dirty_slide_docs();
        Ok(())
    }

    pub(crate) fn resolve_slide_rel_bytes(&self, index: usize, rel_id: &str) -> Option<Vec<u8>> {
        let ctx = self.get_cached_slide_context(index).ok()?;
        let (_, target_path) = ctx.slide_rels.get(rel_id)?;
        self.package.get_part(target_path).map(|b| b.to_vec())
    }

    #[allow(dead_code)]
    pub(crate) fn decode_slide_media_map(
        &self,
        index: usize,
    ) -> Result<HashMap<String, DecodedImage>, EngineError> {
        self.decode_slide_media_map_at_dpi(index, 96.0)
    }

    pub(crate) fn decode_slide_media_map_at_dpi(
        &self,
        index: usize,
        dpi: f64,
    ) -> Result<HashMap<String, DecodedImage>, EngineError> {
        let ctx = self.get_cached_slide_context(index)?;
        let out = self.run_render_query_with_ctx(&ctx, &SceneQuery::full_render());
        self.decode_slide_media_for_nodes(&ctx, &out.nodes, dpi)
    }

    pub(crate) fn decode_slide_media_for_nodes(
        &self,
        ctx: &SlideContextData,
        nodes: &[pptx5_query::CompiledSceneNode],
        dpi: f64,
    ) -> Result<HashMap<String, DecodedImage>, EngineError> {
        let safe_dpi = if dpi.is_finite() && dpi > 0.0 {
            dpi.clamp(1.0, 2_400.0)
        } else {
            96.0
        };
        let emu_to_px = safe_dpi / 914_400.0;
        let emu_box_to_target_px = |w_emu: i64, h_emu: i64| -> u32 {
            let max_emu = w_emu.abs().max(h_emu.abs()).max(91_440) as f64;
            ((max_emu * emu_to_px).ceil() as u32).clamp(64, 2048)
        };

        let mut rids: Vec<(String, Option<String>, u32)> = Vec::new();
        if let FillStyle::Blip(ref b) = ctx.background_fill {
            rids.push((
                b.rel_id.clone(),
                b.svg_rel_id.clone(),
                emu_box_to_target_px(self.slide_width.0, self.slide_height.0),
            ));
        }
        for node in nodes {
            let node_target_px = emu_box_to_target_px(
                node.world_aabb
                    .max_x
                    .saturating_sub(node.world_aabb.min_x)
                    .max(node.local_size.0 .0),
                node.world_aabb
                    .max_y
                    .saturating_sub(node.world_aabb.min_y)
                    .max(node.local_size.1 .0),
            );
            if let FillStyle::Blip(ref b) = node.fill {
                rids.push((b.rel_id.clone(), b.svg_rel_id.clone(), node_target_px));
            }
            if let Some(ref tl) = node.text_layout {
                for pb in &tl.pic_bullets {
                    let pb_px = emu_box_to_target_px(pb.w_emu as i64, pb.h_emu as i64);
                    rids.push((pb.rel_id.clone(), None, pb_px));
                }
            }
            if let Some(ref tbl) = node.table {
                if let FillStyle::Blip(ref b) = tbl.table_bg {
                    rids.push((b.rel_id.clone(), b.svg_rel_id.clone(), node_target_px));
                }
                for cell in &tbl.cells {
                    let cell_px = emu_box_to_target_px(cell.w_emu, cell.h_emu);
                    if let FillStyle::Blip(ref b) = cell.fill {
                        rids.push((b.rel_id.clone(), b.svg_rel_id.clone(), cell_px));
                    }
                    if let Some(ref tl) = cell.text_layout {
                        for pb in &tl.pic_bullets {
                            let pb_px = emu_box_to_target_px(pb.w_emu as i64, pb.h_emu as i64);
                            rids.push((pb.rel_id.clone(), None, pb_px));
                        }
                    }
                }
            }
            if let Some(ref ch) = node.chart {
                for prim in &ch.primitives {
                    if let pptx5_query::ChartPrimitive::Path {
                        fill: FillStyle::Blip(ref b),
                        ..
                    } = prim
                    {
                        rids.push((b.rel_id.clone(), b.svg_rel_id.clone(), node_target_px));
                    }
                }
            }
        }

        let mut max_px_by_key: HashMap<String, (String, Option<String>, u32)> = HashMap::new();
        for (primary_rid, svg_rid_opt, target_px) in rids {
            let key = if !primary_rid.is_empty() {
                primary_rid.clone()
            } else if let Some(ref sr) = svg_rid_opt {
                sr.clone()
            } else {
                continue;
            };
            let entry = max_px_by_key
                .entry(key)
                .or_insert_with(|| (primary_rid.clone(), svg_rid_opt.clone(), target_px));
            if target_px > entry.2 {
                entry.2 = target_px;
            }
            if entry.1.is_none() && svg_rid_opt.is_some() {
                entry.1 = svg_rid_opt;
            }
        }

        let mut decoded_media = HashMap::with_capacity(max_px_by_key.len());
        for (key, (primary_rid, svg_rid_opt, target_px)) in max_px_by_key {
            let mut decoded = None;
            if let Some(ref sr) = svg_rid_opt {
                if let Some((_, svg_target)) = ctx.slide_rels.get(sr) {
                    if let Some(svg_bytes) = self.package.get_part(svg_target) {
                        decoded = decode_image_rgba_sized(&svg_bytes, target_px);
                    }
                }
            }
            if decoded.is_none() && !primary_rid.is_empty() {
                if let Some((_, target_path)) = ctx.slide_rels.get(&primary_rid) {
                    if let Some(bytes) = self.package.get_part(target_path) {
                        decoded = decode_image_rgba_sized(&bytes, target_px);
                    }
                }
            }
            if let Some(img) = decoded {
                decoded_media.insert(key, img);
            }
        }
        Ok(decoded_media)
    }

    pub(crate) fn ensure_live_slide_doc(&self, index: usize) -> Result<(), EngineError> {
        if self.live_slide_docs.borrow().contains_key(&index) {
            return Ok(());
        }
        let slide_path = self
            .slide_paths
            .get(index)
            .ok_or(EngineError::InvalidSlideIndex(index))?;
        let slide_xml = self.package.get_part_str(slide_path)?;
        let doc = parse_xml(slide_xml)?;
        let dirty_snapshot: Vec<usize> = self
            .dirty_slide_xml
            .borrow()
            .iter()
            .filter_map(|(&k, &v)| if v { Some(k) } else { None })
            .collect();
        let mut docs = self.live_slide_docs.borrow_mut();
        if docs.len() >= self.max_cached_slides {
            if let Some(&evict_k) = docs
                .keys()
                .find(|&&k| k != index && !dirty_snapshot.contains(&k))
            {
                docs.remove(&evict_k);
            }
        }
        docs.insert(index, doc);
        Ok(())
    }

    pub(crate) fn flush_dirty_slide_docs(&mut self) {
        let dirty_indices: Vec<usize> = self
            .dirty_slide_xml
            .borrow()
            .iter()
            .filter_map(|(&idx, &d)| if d { Some(idx) } else { None })
            .collect();
        if dirty_indices.is_empty() {
            return;
        }
        let docs = self.live_slide_docs.borrow();
        for idx in dirty_indices {
            if let (Some(slide_path), Some(doc)) = (self.slide_paths.get(idx), docs.get(&idx)) {
                self.package
                    .set_part(slide_path, serialize_xml(doc).into_bytes());
            }
        }
        self.dirty_slide_xml.borrow_mut().clear();
    }

    pub(crate) fn resolve_slide_raw_xml_hash(
        &self,
        index: usize,
    ) -> Result<HashMap<u32, u64>, EngineError> {
        self.ensure_live_slide_doc(index)?;
        let slide_path = self
            .slide_paths
            .get(index)
            .ok_or(EngineError::InvalidSlideIndex(index))?;
        let docs = self.live_slide_docs.borrow();
        let doc = docs
            .get(&index)
            .ok_or(EngineError::InvalidSlideIndex(index))?;
        let mut map = HashMap::new();
        if let Some(sp_tree) = doc
            .root
            .find_child("cSld")
            .and_then(|c| c.find_child("spTree"))
        {
            hash_shapes_in_element(
                sp_tree,
                &self.package,
                &read_rels_map(&self.package, slide_path),
                &mut map,
            );
        }
        Ok(map)
    }

    pub fn query(&self, slide_index: usize) -> SlideQueryBuilder<'_> {
        SlideQueryBuilder::new(self, slide_index)
    }

    pub(crate) fn get_cached_slide_context(
        &self,
        index: usize,
    ) -> Result<Arc<SlideContextData>, EngineError> {
        if let Some(hit) = self.slide_cache.borrow().get(&index) {
            return Ok(Arc::clone(hit));
        }
        let built = Arc::new(self.parse_slide_context(index)?);
        let mut cache = self.slide_cache.borrow_mut();
        if cache.len() >= self.max_cached_slides {
            if let Some(&evict_k) = cache.keys().find(|&&k| k != index) {
                cache.remove(&evict_k);
            }
        }
        cache.insert(index, Arc::clone(&built));
        Ok(built)
    }

    pub(crate) fn invalidate_part_cache(&self, part_path: &str) {
        if let Some(idx) = self.slide_paths.iter().position(|p| p == part_path) {
            self.slide_cache.borrow_mut().remove(&idx);
            self.live_slide_docs.borrow_mut().remove(&idx);
            self.dirty_slide_xml.borrow_mut().remove(&idx);
        } else {
            self.slide_cache.borrow_mut().clear();
            self.live_slide_docs.borrow_mut().clear();
            self.dirty_slide_xml.borrow_mut().clear();
        }
    }

    pub(crate) fn resolve_smartart_node(
        &self,
        sa: &RawSmartArtRef,
        slide_rels: &mut BTreeMap<String, (String, String)>,
        theme: &ThemePalette,
        color_map: &BTreeMap<String, String>,
    ) -> Option<RawSceneNode> {
        let dm_path = sa
            .dm_rel_id
            .as_deref()
            .and_then(|rid| slide_rels.get(rid))
            .map(|(_, t)| t.clone())
            .or_else(|| find_related_by_suffix(slide_rels, "/diagramData"));

        let mut candidate_drawing_paths: Vec<String> = Vec::new();
        if let Some(ref dr_rid) = sa.drawing_rel_id {
            if let Some((_, target)) = slide_rels.get(dr_rid) {
                candidate_drawing_paths.push(target.clone());
            }
        }
        if let Some(ref dp) = dm_path {
            if let Some(num) = extract_trailing_digits(dp) {
                let paired = format!("ppt/diagrams/drawing{}.xml", num);
                if !candidate_drawing_paths.contains(&paired) {
                    candidate_drawing_paths.push(paired);
                }
            }
        }
        if let Some(any_drw) = find_related_by_suffix(slide_rels, "/diagramDrawing") {
            if !candidate_drawing_paths.contains(&any_drw) {
                candidate_drawing_paths.push(any_drw);
            }
        }

        for drw_path in &candidate_drawing_paths {
            if let Ok(drw_xml) = self.package.get_part_str(drw_path) {
                if let Ok(drw_doc) = parse_xml(drw_xml) {
                    if let Some(grp) = parse_smartart_dsp_drawing(
                        &drw_doc.root,
                        sa.id,
                        &sa.name,
                        sa.flags,
                        sa.xfrm,
                        theme,
                        color_map,
                    ) {
                        if !grp.children.is_empty() {
                            let mut expanded = RawSceneNode::Group(grp);
                            let drw_rels = read_rels_map(&self.package, drw_path);
                            if !drw_rels.is_empty() {
                                let ns_prefix = format!("dgm_{}", sa.id);
                                for (k, v) in drw_rels {
                                    slide_rels.insert(format!("{}::{}", ns_prefix, k), v);
                                }
                                prefix_scene_node_rel_ids(&mut expanded, &ns_prefix);
                            }
                            return Some(expanded);
                        }
                    }
                }
            }
        }

        let lo_doc = sa
            .lo_rel_id
            .as_deref()
            .and_then(|rid| slide_rels.get(rid))
            .map(|(_, t)| t.clone())
            .or_else(|| find_related_by_suffix(slide_rels, "/diagramLayout"))
            .and_then(|p| self.package.get_part_str(&p).ok())
            .and_then(|x| parse_xml(x).ok());
        let cs_doc = sa
            .cs_rel_id
            .as_deref()
            .and_then(|rid| slide_rels.get(rid))
            .map(|(_, t)| t.clone())
            .or_else(|| find_related_by_suffix(slide_rels, "/diagramColors"))
            .and_then(|p| self.package.get_part_str(&p).ok())
            .and_then(|x| parse_xml(x).ok());

        if let Some(ref dp) = dm_path {
            if let Ok(dm_xml) = self.package.get_part_str(dp) {
                if let Ok(dm_doc) = parse_xml(dm_xml) {
                    if let Some(grp) = pptx5_layout::compile_smartart_diagram(
                        &dm_doc.root,
                        lo_doc.as_ref().map(|d| &d.root),
                        cs_doc.as_ref().map(|d| &d.root),
                        sa.id,
                        &sa.name,
                        sa.flags,
                        sa.xfrm,
                        theme,
                        color_map,
                    ) {
                        return Some(RawSceneNode::Group(grp));
                    }
                    if let Some(grp) = synthesize_smartart_from_data_model(
                        &dm_doc.root,
                        sa.id,
                        &sa.name,
                        sa.flags,
                        sa.xfrm,
                        theme,
                        color_map,
                    ) {
                        return Some(RawSceneNode::Group(grp));
                    }
                }
            }
        }

        None
    }

    /// Invalidates cached `ppt/diagrams/drawing*.xml` parts referenced by `slide_index`
    /// so subsequent layout/rendering runs the live 11-family SmartArt solver directly from
    /// `dgm:dataModel` + `dgm:layoutDef` + `dgm:colorsDef`. Returns the count of removed
    /// cached drawing parts.
    pub fn rebuild_smartart_layouts(&mut self, slide_index: usize) -> Result<usize, EngineError> {
        let slide_path = self
            .slide_paths
            .get(slide_index)
            .ok_or(EngineError::InvalidSlideIndex(slide_index))?
            .clone();
        let slide_rels = read_rels_map(&self.package, &slide_path);
        let mut to_remove: Vec<String> = Vec::new();
        for (rtype, target) in slide_rels.values() {
            if rtype.ends_with("/diagramDrawing") && !to_remove.contains(target) {
                to_remove.push(target.clone());
            } else if rtype.ends_with("/diagramData") {
                if let Some(num) = extract_trailing_digits(target) {
                    let paired = format!("ppt/diagrams/drawing{}.xml", num);
                    if self.package.get_part(&paired).is_some() && !to_remove.contains(&paired) {
                        to_remove.push(paired);
                    }
                }
            }
        }
        let mut removed = 0usize;
        for part in &to_remove {
            if self.package.get_part(part).is_some() {
                self.package.remove_part(part);
                removed += 1;
            }
        }
        self.slide_cache.borrow_mut().remove(&slide_index);
        Ok(removed)
    }

    pub(crate) fn hydrate_tiled_blip_dpi(
        &self,
        fill: &mut FillStyle,
        rels: &BTreeMap<String, (String, String)>,
    ) {
        if let FillStyle::Blip(ref mut spec) = fill {
            if spec.tile.is_some() && spec.dpi == 0 && !spec.rel_id.is_empty() {
                if let Some((_, target_path)) = rels.get(&spec.rel_id) {
                    if let Some(bytes) = self.package.get_part(target_path) {
                        if let Some(dpi) = pptx5_raster::probe_image_dpi(&bytes) {
                            spec.dpi = dpi;
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn hydrate_tree_tiled_blip_dpi(
        &self,
        nodes: &mut [RawSceneNode],
        rels: &BTreeMap<String, (String, String)>,
    ) {
        for node in nodes {
            match node {
                RawSceneNode::Leaf(sh) => {
                    if let Some(ref mut f) = sh.fill {
                        self.hydrate_tiled_blip_dpi(f, rels);
                    }
                }
                RawSceneNode::Group(grp) => {
                    if let Some(ref mut f) = grp.group_fill {
                        self.hydrate_tiled_blip_dpi(f, rels);
                    }
                    self.hydrate_tree_tiled_blip_dpi(&mut grp.children, rels);
                }
                RawSceneNode::Table(tbl) => {
                    for cell in &mut tbl.cells {
                        if let Some(ref mut f) = cell.fill {
                            self.hydrate_tiled_blip_dpi(f, rels);
                        }
                    }
                }
                RawSceneNode::Chart(_) | RawSceneNode::SmartArt(_) => {}
            }
        }
    }

    pub(crate) fn materialize_smartart_tree(
        &self,
        nodes: Vec<RawSceneNode>,
        slide_rels: &mut BTreeMap<String, (String, String)>,
        theme: &ThemePalette,
        color_map: &BTreeMap<String, String>,
    ) -> Vec<RawSceneNode> {
        let mut out = Vec::with_capacity(nodes.len());
        for node in nodes {
            match node {
                RawSceneNode::SmartArt(sa) => {
                    if let Some(expanded) =
                        self.resolve_smartart_node(&sa, slide_rels, theme, color_map)
                    {
                        out.push(expanded);
                    } else {
                        out.push(RawSceneNode::SmartArt(sa));
                    }
                }
                RawSceneNode::Group(mut grp) => {
                    grp.children =
                        self.materialize_smartart_tree(grp.children, slide_rels, theme, color_map);
                    out.push(RawSceneNode::Group(grp));
                }
                other => out.push(other),
            }
        }
        out
    }

    pub(crate) fn parse_slide_context(
        &self,
        index: usize,
    ) -> Result<SlideContextData, EngineError> {
        let slide_path = self
            .slide_paths
            .get(index)
            .ok_or(EngineError::InvalidSlideIndex(index))?
            .clone();
        self.ensure_live_slide_doc(index)?;
        let live_docs_guard = self.live_slide_docs.borrow();
        let slide_doc = live_docs_guard
            .get(&index)
            .ok_or(EngineError::InvalidSlideIndex(index))?;
        let slide_rels = read_rels_map(&self.package, &slide_path);
        let mut diagnostics = Vec::new();

        let layout_path = find_related_by_suffix(&slide_rels, "/slideLayout");
        if layout_path.is_none() {
            diagnostics.push(Diagnostic {
                code: DiagCode::BrokenPlaceholderChain,
                severity: DiagSeverity::Warning,
                part_path: slide_path.clone(),
                shape_id: None,
                message: "slide has no slideLayout relationship".to_string(),
                hint: "Add a slideLayout relationship in ppt/slides/_rels/slideN.xml.rels",
            });
        }
        let layout_doc = layout_path
            .as_deref()
            .and_then(|p| self.package.get_part_str(p).ok())
            .and_then(|s| parse_xml(s).ok());
        let layout_rels = layout_path
            .as_deref()
            .map(|p| read_rels_map(&self.package, p))
            .unwrap_or_default();

        let master_path = find_related_by_suffix(&layout_rels, "/slideMaster");
        let master_doc = master_path
            .as_deref()
            .and_then(|p| self.package.get_part_str(p).ok())
            .and_then(|s| parse_xml(s).ok());
        let master_rels = master_path
            .as_deref()
            .map(|p| read_rels_map(&self.package, p))
            .unwrap_or_default();

        let mut slide_rels = slide_rels;
        for (k, v) in &master_rels {
            slide_rels.insert(format!("master::{}", k), v.clone());
        }
        for (k, v) in &layout_rels {
            slide_rels.insert(format!("layout::{}", k), v.clone());
        }

        let theme_path = find_related_by_suffix(&master_rels, "/theme")
            .or_else(|| find_related_by_suffix(&layout_rels, "/theme"))
            .or_else(|| find_related_by_suffix(&slide_rels, "/theme"));
        let mut theme = theme_path
            .as_deref()
            .and_then(|p| self.package.get_part_str(p).ok())
            .and_then(|s| parse_xml(s).ok())
            .map(|d| ThemePalette::from_theme_xml(&d.root))
            .unwrap_or_default();
        if let Some(ovr_p) = find_related_by_suffix(&layout_rels, "/themeOverride") {
            if let Ok(ovr_xml) = self.package.get_part_str(&ovr_p) {
                if let Ok(ovr_doc) = parse_xml(ovr_xml) {
                    theme.apply_theme_override(&ovr_doc.root);
                }
            }
        }
        if let Some(ovr_p) = find_related_by_suffix(&slide_rels, "/themeOverride") {
            if let Ok(ovr_xml) = self.package.get_part_str(&ovr_p) {
                if let Ok(ovr_doc) = parse_xml(ovr_xml) {
                    theme.apply_theme_override(&ovr_doc.root);
                }
            }
        }

        let master_clr_map = parse_color_map(
            master_doc
                .as_ref()
                .and_then(|d| d.root.find_child("clrMap")),
        );
        let layout_clr_map = apply_color_map_override(
            &master_clr_map,
            layout_doc
                .as_ref()
                .and_then(|d| d.root.find_child("clrMapOvr")),
        );
        let color_map =
            apply_color_map_override(&layout_clr_map, slide_doc.root.find_child("clrMapOvr"));

        let default_text_style = self
            .raw_default_text_style
            .as_ref()
            .map(|el| NineLevelStyleSheet::from_style_container(Some(el), &theme, &color_map));
        let master_tx_styles = master_doc
            .as_ref()
            .map(|d| MasterTextStyles::from_master_xml(&d.root, &theme, &color_map));

        let master_shapes = master_doc
            .as_ref()
            .map(|d| extract_flat_placeholders(d, &theme, &master_clr_map))
            .unwrap_or_default();
        let layout_shapes = layout_doc
            .as_ref()
            .map(|d| extract_flat_placeholders(d, &theme, &layout_clr_map))
            .unwrap_or_default();

        let slide_show_master = slide_doc.root.attr_bool("showMasterSp").unwrap_or(true);
        let layout_show_master = layout_doc
            .as_ref()
            .map(|d| d.root.attr_bool("showMasterSp").unwrap_or(true))
            .unwrap_or(true);

        let mut combined_raw_tree: Vec<RawSceneNode> = Vec::new();

        let mut resolved_bg_fill = extract_bg_fill(&slide_doc.root, &theme, &color_map)
            .or_else(|| {
                layout_doc.as_ref().and_then(|d| {
                    let mut f = extract_bg_fill(&d.root, &theme, &layout_clr_map)?;
                    f.prefix_rel_ids("layout");
                    Some(f)
                })
            })
            .or_else(|| {
                master_doc.as_ref().and_then(|d| {
                    let mut f = extract_bg_fill(&d.root, &theme, &master_clr_map)?;
                    f.prefix_rel_ids("master");
                    Some(f)
                })
            });
        if let Some(ref mut bg_f) = resolved_bg_fill {
            self.hydrate_tiled_blip_dpi(bg_f, &slide_rels);
        }

        let default_bg = theme
            .resolve_slot("bg1", &color_map)
            .unwrap_or(RgbColor::WHITE);

        let background_fill = resolved_bg_fill
            .clone()
            .unwrap_or_else(|| FillStyle::solid_opaque(default_bg));
        let background = match resolved_bg_fill {
            Some(FillStyle::Solid { color, alpha: 255 }) => color,
            Some(FillStyle::None) | None => default_bg,
            Some(rich_bg) => {
                let mut bg_mask = PropMask::default();
                bg_mask.set(PropMask::XFRM | PropMask::GEOM | PropMask::FILL | PropMask::STROKE);
                let mut bg_flags = ShapeFlags::default();
                bg_flags.set(ShapeFlags::NO_STROKE, true);
                bg_flags.set(ShapeFlags::IS_TEMPLATE_BG, true);
                combined_raw_tree.push(RawSceneNode::leaf(RawShapeStyle {
                    id: 0xFFFF_FFFE,
                    name: "__slide_bg__".to_string(),
                    prop_mask: bg_mask,
                    flags: bg_flags,
                    placeholder: None,
                    xfrm: Some(Transform2D {
                        x: Emu(0),
                        y: Emu(0),
                        cx: self.slide_width,
                        cy: self.slide_height,
                        rot: Angle60k(0),
                        flip_h: false,
                        flip_v: false,
                    }),
                    geom: Some(GeometrySource::Preset {
                        preset: PresetId::RECT,
                        adjustments: Vec::new(),
                    }),
                    fill: Some(rich_bg),
                    stroke: None,
                    shadow: None,
                    extra_effects: ExtraShapeEffects::default(),
                    style_font_color: None,
                    style_font_family: None,
                    body_props: None,
                    lst_style: None,
                    paragraphs: Vec::new(),
                }));
                default_bg
            }
        };

        if slide_show_master && layout_show_master {
            if let Some(ref md) = master_doc {
                combined_raw_tree.extend(parse_non_placeholder_template_nodes(
                    &md.root,
                    &theme,
                    &master_clr_map,
                    "master",
                    0x8000_0000,
                ));
            }
        }
        if slide_show_master {
            if let Some(ref ld) = layout_doc {
                combined_raw_tree.extend(parse_non_placeholder_template_nodes(
                    &ld.root,
                    &theme,
                    &layout_clr_map,
                    "layout",
                    0x4000_0000,
                ));
            }
        }

        let mut header_footer = HeaderFooterVisibility::ALL_VISIBLE;
        if let Some(ref md) = master_doc {
            header_footer = parse_hf_from_root(&md.root, header_footer);
        }
        if let Some(ref ld) = layout_doc {
            header_footer = parse_hf_from_root(&ld.root, header_footer);
        }
        header_footer = parse_hf_from_root(&slide_doc.root, header_footer);

        let mut template_tree =
            self.materialize_smartart_tree(combined_raw_tree, &mut slide_rels, &theme, &color_map);
        let slide_raw_tree = slide_doc
            .root
            .find_child("cSld")
            .and_then(|c| c.find_child("spTree"))
            .map(|sp_tree| {
                filter_nodes_by_hf(
                    parse_scene_tree_children(sp_tree, &theme, &color_map),
                    header_footer,
                )
            })
            .unwrap_or_default();
        let mut tree =
            self.materialize_smartart_tree(slide_raw_tree, &mut slide_rels, &theme, &color_map);
        self.hydrate_tree_tiled_blip_dpi(&mut template_tree, &slide_rels);
        self.hydrate_tree_tiled_blip_dpi(&mut tree, &slide_rels);

        let mut chart_refs = Vec::new();
        collect_chart_refs(&tree, &mut chart_refs);
        let mut chart_models = HashMap::new();
        let mut chart_extra_rels: Vec<(String, (String, String))> = Vec::new();
        for (shape_id, rid) in chart_refs {
            if rid.is_empty() {
                continue;
            }
            if chart_models.contains_key(&rid) {
                continue;
            }
            match slide_rels.get(&rid) {
                Some((_, target_path)) => match self.package.get_part_str(target_path) {
                    Ok(chart_xml) => {
                        if let Ok(chart_doc) = parse_xml(chart_xml) {
                            if let Some(mut model) =
                                parse_chart_space_xml(&chart_doc.root, &theme, &color_map)
                            {
                                let chart_rels = read_rels_map(&self.package, target_path);
                                if !chart_rels.is_empty() {
                                    let ns_prefix = format!("chart_{}", rid);
                                    for (k, v) in chart_rels {
                                        chart_extra_rels.push((format!("{}::{}", ns_prefix, k), v));
                                    }
                                    if let Some(ref mut f) = model.chart_bg {
                                        f.prefix_rel_ids(&ns_prefix);
                                    }
                                    if let Some(ref mut f) = model.plot_bg {
                                        f.prefix_rel_ids(&ns_prefix);
                                    }
                                    for pg in &mut model.plots {
                                        for ser in &mut pg.series {
                                            if let Some(ref mut f) = ser.fill {
                                                f.prefix_rel_ids(&ns_prefix);
                                            }
                                            for (_, pf) in &mut ser.point_fills {
                                                pf.prefix_rel_ids(&ns_prefix);
                                            }
                                        }
                                    }
                                }
                                chart_models.insert(rid, model);
                            }
                        }
                    }
                    Err(_) => {
                        diagnostics.push(Diagnostic {
                            code: DiagCode::MissingRelationship,
                            severity: DiagSeverity::Warning,
                            part_path: slide_path.clone(),
                            shape_id: Some(shape_id),
                            message: format!("missing chart part {}", target_path),
                            hint: "Ensure c:chart relationship target exists in ppt/charts/",
                        });
                    }
                },
                None => {
                    diagnostics.push(Diagnostic {
                        code: DiagCode::MissingRelationship,
                        severity: DiagSeverity::Warning,
                        part_path: slide_path.clone(),
                        shape_id: Some(shape_id),
                        message: format!("missing chart relationship {}", rid),
                        hint: "Ensure c:chart r:id points to a Relationship in slide rels",
                    });
                }
            }
        }

        for (k, v) in chart_extra_rels {
            slide_rels.insert(k, v);
        }
        for model in chart_models.values_mut() {
            if let Some(ref mut f) = model.chart_bg {
                self.hydrate_tiled_blip_dpi(f, &slide_rels);
            }
            if let Some(ref mut f) = model.plot_bg {
                self.hydrate_tiled_blip_dpi(f, &slide_rels);
            }
            for pg in &mut model.plots {
                for ser in &mut pg.series {
                    if let Some(ref mut f) = ser.fill {
                        self.hydrate_tiled_blip_dpi(f, &slide_rels);
                    }
                    for (_, pf) in &mut ser.point_fills {
                        self.hydrate_tiled_blip_dpi(pf, &slide_rels);
                    }
                }
            }
        }

        Ok(SlideContextData {
            slide_number: (index + 1) as u32,
            slide_path,
            slide_rels,
            chart_models,
            background,
            background_fill,
            theme,
            color_map,
            default_text_style,
            master_tx_styles,
            template_tree,
            tree,
            header_footer,
            layout_shapes,
            master_shapes,
            diagnostics,
        })
    }

    pub(crate) fn execute_render_query(
        &self,
        index: usize,
        query: &SceneQuery,
    ) -> Result<QueryOutput, EngineError> {
        let ctx = self.get_cached_slide_context(index)?;
        Ok(self.run_render_query_with_ctx(&ctx, query))
    }

    pub(crate) fn run_render_query_with_ctx(
        &self,
        ctx: &SlideContextData,
        query: &SceneQuery,
    ) -> QueryOutput {
        if ctx.template_tree.is_empty() || query.shape_id_filter.is_some() {
            return self.run_query_with_ctx(ctx, query);
        }
        let mut combined = Vec::with_capacity(ctx.template_tree.len() + ctx.tree.len());
        combined.extend(ctx.template_tree.iter().cloned());
        combined.extend(ctx.tree.iter().cloned());
        let mut fonts = self.font_registry.borrow_mut();
        let mut tctx = TextQueryContext {
            slide_number: ctx.slide_number,
            default_text_style: ctx.default_text_style.as_ref(),
            master_tx_styles: ctx.master_tx_styles.as_ref(),
            slide_rels: Some(&ctx.slide_rels),
            chart_models: Some(&ctx.chart_models),
            table_styles: self.raw_table_styles.as_ref(),
            theme: Some(&ctx.theme),
            color_map: Some(&ctx.color_map),
            theme_minor_font: &ctx.theme.minor_font,
            theme_major_font: &ctx.theme.major_font,
            fonts: &mut fonts,
        };
        execute_hierarchical_query_with_text(
            (self.slide_width, self.slide_height),
            &combined,
            &ctx.layout_shapes,
            &ctx.master_shapes,
            query,
            Some(&mut tctx),
        )
    }

    pub(crate) fn run_query_with_ctx(
        &self,
        ctx: &SlideContextData,
        query: &SceneQuery,
    ) -> QueryOutput {
        let mut fonts = self.font_registry.borrow_mut();
        let mut tctx = TextQueryContext {
            slide_number: ctx.slide_number,
            default_text_style: ctx.default_text_style.as_ref(),
            master_tx_styles: ctx.master_tx_styles.as_ref(),
            slide_rels: Some(&ctx.slide_rels),
            chart_models: Some(&ctx.chart_models),
            table_styles: self.raw_table_styles.as_ref(),
            theme: Some(&ctx.theme),
            color_map: Some(&ctx.color_map),
            theme_minor_font: &ctx.theme.minor_font,
            theme_major_font: &ctx.theme.major_font,
            fonts: &mut fonts,
        };
        execute_hierarchical_query_with_text(
            (self.slide_width, self.slide_height),
            &ctx.tree,
            &ctx.layout_shapes,
            &ctx.master_shapes,
            query,
            Some(&mut tctx),
        )
    }

    pub fn execute_query(
        &self,
        index: usize,
        query: &SceneQuery,
    ) -> Result<QueryOutput, EngineError> {
        let ctx = self.get_cached_slide_context(index)?;
        Ok(self.run_query_with_ctx(&ctx, query))
    }

    pub fn resolve_slide(&self, index: usize) -> Result<ResolvedSlide, EngineError> {
        let ctx = self.get_cached_slide_context(index)?;
        let mut diags = ctx.diagnostics.clone();
        let out = self.run_query_with_ctx(&ctx, &SceneQuery::full_render());

        for node in &out.nodes {
            if let FillStyle::Blip(ref b) = node.fill {
                if !ctx.slide_rels.contains_key(&b.rel_id) {
                    diags.push(Diagnostic {
                        code: DiagCode::MissingRelationship,
                        severity: DiagSeverity::Warning,
                        part_path: ctx.slide_path.clone(),
                        shape_id: Some(node.id),
                        message: format!("missing blip relationship {}", b.rel_id),
                        hint: "Ensure r:embed points to an existing Relationship Id in slide rels",
                    });
                }
            }
        }

        Ok(ResolvedSlide {
            index,
            part_path: ctx.slide_path.clone(),
            width: self.slide_width,
            height: self.slide_height,
            background: ctx.background,
            background_fill: ctx.background_fill.clone(),
            nodes: out.nodes,
            arena: out.arena,
            explain: out.explain,
            diagnostics: diags,
        })
    }

    pub fn hit_test(
        &self,
        slide_index: usize,
        world_x: Emu,
        world_y: Emu,
    ) -> Result<Option<HitTestMatch>, EngineError> {
        let eps = 25_400i64;
        let out = self
            .query(slide_index)
            .in_rect_emu(world_x.0 - eps, world_y.0 - eps, eps * 2, eps * 2)
            .hit_test_mode()
            .run()?;
        Ok(hit_test_compiled_scene(
            &out.nodes, &out.arena, world_x.0, world_y.0,
        ))
    }

    pub fn build_spatial_index(
        &self,
        slide_index: usize,
    ) -> Result<MortonSpatialIndex, EngineError> {
        let out = self.query(slide_index).bounds_only().run()?;
        Ok(MortonSpatialIndex::build(
            (self.slide_width, self.slide_height),
            &out.nodes,
        ))
    }

    pub fn render_slide_svg(&self, index: usize) -> Result<String, EngineError> {
        let ctx = self.get_cached_slide_context(index)?;
        let out = self.run_render_query_with_ctx(&ctx, &SceneQuery::full_render());
        let mut raw_media = HashMap::new();
        let mut svg_rids: Vec<(String, Option<String>)> = Vec::new();
        if let FillStyle::Blip(ref b) = ctx.background_fill {
            svg_rids.push((b.rel_id.clone(), b.svg_rel_id.clone()));
        }
        for node in &out.nodes {
            if let FillStyle::Blip(ref b) = node.fill {
                svg_rids.push((b.rel_id.clone(), b.svg_rel_id.clone()));
            }
            if let Some(ref tl) = node.text_layout {
                for pb in &tl.pic_bullets {
                    svg_rids.push((pb.rel_id.clone(), None));
                }
            }
            if let Some(ref tbl) = node.table {
                if let FillStyle::Blip(ref b) = tbl.table_bg {
                    svg_rids.push((b.rel_id.clone(), b.svg_rel_id.clone()));
                }
                for cell in &tbl.cells {
                    if let FillStyle::Blip(ref b) = cell.fill {
                        svg_rids.push((b.rel_id.clone(), b.svg_rel_id.clone()));
                    }
                    if let Some(ref tl) = cell.text_layout {
                        for pb in &tl.pic_bullets {
                            svg_rids.push((pb.rel_id.clone(), None));
                        }
                    }
                }
            }
        }
        for (primary_rid, svg_rid_opt) in svg_rids {
            let key = if !primary_rid.is_empty() {
                primary_rid.clone()
            } else if let Some(ref sr) = svg_rid_opt {
                sr.clone()
            } else {
                continue;
            };
            if raw_media.contains_key(&key) {
                continue;
            }
            let chosen_rid = svg_rid_opt
                .as_ref()
                .filter(|sr| ctx.slide_rels.contains_key(*sr))
                .unwrap_or(&primary_rid);
            if let Some((_, target_path)) = ctx.slide_rels.get(chosen_rid) {
                if let Some(bytes) = self.package.get_part(target_path) {
                    let lower = target_path.to_ascii_lowercase();
                    if lower.ends_with(".emf")
                        || lower.ends_with(".wmf")
                        || lower.ends_with(".tif")
                        || lower.ends_with(".tiff")
                    {
                        if let Some(dec) = decode_image_rgba_sized(&bytes, 1024) {
                            if let Ok(png_bytes) =
                                encode_png_rgba(dec.width, dec.height, &dec.pixels)
                            {
                                raw_media.insert(key, ("image/png".to_string(), png_bytes));
                                continue;
                            }
                        }
                    }
                    raw_media.insert(
                        key,
                        (mime_for_media_path(target_path).to_string(), bytes.to_vec()),
                    );
                }
            }
        }
        Ok(svg_writer::render_compiled_scene_to_svg(
            (self.slide_width, self.slide_height),
            ctx.background,
            &out.nodes,
            &out.arena,
            &raw_media,
        ))
    }

    pub fn render_slide_png(&self, index: usize, dpi: f64) -> Result<Vec<u8>, EngineError> {
        self.render_slide_png_with_rounding(
            index,
            dpi,
            pptx5_raster::CanvasRoundingMode::ExactOoxml,
        )
    }

    #[doc(hidden)]
    pub fn render_slide_png_with_rounding(
        &self,
        index: usize,
        dpi: f64,
        rounding: pptx5_raster::CanvasRoundingMode,
    ) -> Result<Vec<u8>, EngineError> {
        let surface = self.render_slide_raster_with_rounding(index, dpi, rounding)?;
        Ok(surface.to_png_bytes()?)
    }

    pub fn render_slide_raster(
        &self,
        index: usize,
        dpi: f64,
    ) -> Result<RasterSurface, EngineError> {
        self.render_slide_raster_with_rounding(
            index,
            dpi,
            pptx5_raster::CanvasRoundingMode::ExactOoxml,
        )
    }

    #[doc(hidden)]
    pub fn render_slide_raster_with_rounding(
        &self,
        index: usize,
        dpi: f64,
        rounding: pptx5_raster::CanvasRoundingMode,
    ) -> Result<RasterSurface, EngineError> {
        let ctx = self.get_cached_slide_context(index)?;
        let out = self.run_render_query_with_ctx(&ctx, &SceneQuery::full_render());
        let decoded_media = self.decode_slide_media_for_nodes(&ctx, &out.nodes, dpi)?;
        let bg_shader = pptx5_raster::SlideBackgroundShader::new(
            ctx.background_fill.clone(),
            ctx.background,
            self.slide_width,
            self.slide_height,
        );
        let safe_dpi = pptx5_raster::sanitize_render_dpi(dpi);
        let (width, height) = pptx5_raster::compute_canvas_dimensions(
            (self.slide_width, self.slide_height),
            safe_dpi,
            rounding,
        );
        let fallback = bg_shader.flat_color_or_fallback();
        let mut surface = RasterSurface::new(width, height, PackedRgba::from_rgb(fallback, 255));
        let full_sc = pptx5_model::PixelScissor::full(width, height);
        pptx5_raster::rasterize_compiled_scene_into_scissor_with_bg(
            &mut surface,
            &bg_shader,
            &out.nodes,
            &out.arena,
            &decoded_media,
            safe_dpi,
            full_sc,
        );
        Ok(surface)
    }
}
