#![forbid(unsafe_code)]
//! Phase 6 Incremental Dirty-Rect Editor Engine:
//! Combines 64-bit `DirtyTileBitboard(u64)` disjoint scanline run coalescing,
//! effect-size-aware halo padding (outer shadow, glow, stroke, reflection, 3D extrusion),
//! true XML FNV-1a/SplitMix64 content signatures, `SceneQuery::in_viewport` optimizer pushdown,
//! scissor-clipped 4x4 MSAA partial tile updates, optional single-framebuffer mode (zero RGBA mirror
//! overhead when driving WebGPU / Tauri / QuickLook), and Undo/Redo media synchronization.

use crate::{EditCommand, EngineError, PresentationSession};
use pptx5_model::{AabbEmu, DirtyTileBitboard, Emu, FillStyle, PackedRgba, PixelScissor, RgbColor};
use pptx5_query::{CompiledSceneNode, SceneQuery};
use pptx5_raster::{
    compile_webgpu_batch, decode_image_rgba_sized, rasterize_compiled_scene_into_scissor_with_bg,
    rasterize_compiled_scene_with_bg_shader, DecodedImage, RasterSurface, SlideBackgroundShader,
    WebGpuBatchBuffer,
};
use std::collections::HashMap;

const BASE_HALO_EXPAND_EMU: i64 = 190_500;

#[derive(Debug, Clone)]
pub struct IncrementalFrameStats {
    pub dirty_bitboard: DirtyTileBitboard,
    pub dirty_tiles: u32,
    pub dirty_pixels: u32,
    pub total_pixels: u32,
    pub bounding_scissor: PixelScissor,
    pub disjoint_rects: Vec<PixelScissor>,
    pub nodes_compiled: usize,
    pub table_cells_pruned: usize,
    pub chart_points_pruned: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CachedShapeSignature {
    aabb: AabbEmu,
    halo_emu: i64,
    content_hash: u64,
}

pub struct IncrementalSlideEditor {
    slide_index: usize,
    slide_size: (Emu, Emu),
    dpi: f64,
    background: RgbColor,
    bg_shader: SlideBackgroundShader,
    surface: RasterSurface,
    rgba_bytes: Vec<u8>,
    rgba_mirror_enabled: bool,
    shape_sigs: HashMap<u32, CachedShapeSignature>,
    decoded_media: HashMap<String, DecodedImage>,
    last_stats: IncrementalFrameStats,
    webgpu_batch: Option<WebGpuBatchBuffer>,
}

fn splitmix64_mix(mut h: u64, v: u64) -> u64 {
    h ^= v.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

#[inline]
fn compute_node_effect_halo_emu(node: &CompiledSceneNode) -> i64 {
    let mut halo = BASE_HALO_EXPAND_EMU;
    if let Some(ref st) = node.stroke {
        halo = halo.max(st.width.0.saturating_mul(2) + 95_250);
    }
    if let Some(ref sh) = node.shadow {
        let sh_ext = sh
            .dist
            .0
            .abs()
            .saturating_add(sh.blur_rad.0.abs().saturating_mul(2))
            .saturating_add(95_250);
        halo = halo.max(sh_ext);
    }
    if let Some(ref gl) = node.extra_effects.glow {
        halo = halo.max(gl.rad.0.abs().saturating_mul(2) + 95_250);
    }
    if let Some(ref rf) = node.extra_effects.reflection {
        let h_node = (node.world_aabb.max_y - node.world_aabb.min_y).max(0);
        let refl_ext = rf
            .dist
            .0
            .abs()
            .saturating_add(rf.blur_rad.0.abs())
            .saturating_add(h_node / 2)
            .saturating_add(95_250);
        halo = halo.max(refl_ext);
    }
    if let Some(ref b3d) = node.extra_effects.bevel_3d {
        let ext_3d = b3d
            .extrusion_h
            .0
            .abs()
            .saturating_add(b3d.top_w.0.abs().max(b3d.bot_w.0.abs()))
            .saturating_add(b3d.top_h.0.abs().max(b3d.bot_h.0.abs()))
            .saturating_add(127_000);
        halo = halo.max(ext_3d);
    }
    halo.min(4_572_000)
}

fn compute_node_signature(node: &CompiledSceneNode, xml_hash: u64) -> CachedShapeSignature {
    let mut h = splitmix64_mix(0x517C_C1B7_2722_0A95, node.id as u64);
    h = splitmix64_mix(h, node.z_order as u64);
    h = splitmix64_mix(h, node.world_aabb.min_x as u64);
    h = splitmix64_mix(h, node.world_aabb.min_y as u64);
    h = splitmix64_mix(h, node.world_aabb.max_x as u64);
    h = splitmix64_mix(h, node.world_aabb.max_y as u64);
    h = splitmix64_mix(h, xml_hash);
    CachedShapeSignature {
        aabb: node.world_aabb,
        halo_emu: compute_node_effect_halo_emu(node),
        content_hash: h,
    }
}

fn snapshot_shape_signatures(
    session: &PresentationSession,
    slide_index: usize,
) -> Result<HashMap<u32, CachedShapeSignature>, EngineError> {
    let raw_slide_hashes = session.resolve_slide_raw_xml_hash(slide_index)?;
    let out = session.query(slide_index).bounds_only().run()?;
    let mut map = HashMap::with_capacity(out.nodes.len());
    for n in &out.nodes {
        if n.flags.has(pptx5_model::ShapeFlags::IS_TEMPLATE_BG) {
            continue;
        }
        let xml_h = raw_slide_hashes.get(&n.id).copied().unwrap_or(0);
        map.insert(n.id, compute_node_signature(n, xml_h));
    }
    Ok(map)
}

fn refine_disjoint_tile_scissors(
    board: DirtyTileBitboard,
    raw_scissors: &[PixelScissor],
    canvas_w: u32,
    canvas_h: u32,
) -> Vec<PixelScissor> {
    let coarse = board.coalesce_disjoint_scissors(canvas_w, canvas_h);
    if raw_scissors.is_empty() {
        return coarse;
    }
    let mut refined = Vec::with_capacity(coarse.len());
    for tile_sc in coarse {
        let mut tight_union = PixelScissor::EMPTY;
        for &raw_sc in raw_scissors {
            if tile_sc.overlaps(raw_sc) {
                tight_union = tight_union.union(tile_sc.intersect(raw_sc));
            }
        }
        if !tight_union.is_empty() {
            refined.push(tight_union);
        }
    }
    refined
}

impl IncrementalSlideEditor {
    pub fn new(
        session: &PresentationSession,
        slide_index: usize,
        dpi: f64,
    ) -> Result<Self, EngineError> {
        Self::new_with_mode(session, slide_index, dpi, true)
    }

    /// Single-framebuffer constructor (`rgba_bytes` = 0 bytes allocated) for WebGPU, Tauri, and QuickLook hosts.
    pub fn new_single_framebuffer(
        session: &PresentationSession,
        slide_index: usize,
        dpi: f64,
    ) -> Result<Self, EngineError> {
        Self::new_with_mode(session, slide_index, dpi, false)
    }

    fn new_with_mode(
        session: &PresentationSession,
        slide_index: usize,
        dpi: f64,
        rgba_mirror_enabled: bool,
    ) -> Result<Self, EngineError> {
        let slide_size = session.slide_dimensions();
        let background = session.slide_background_color(slide_index)?;
        let bg_shader = session.slide_background_shader(slide_index)?;
        let render_out = session.execute_render_query(slide_index, &SceneQuery::full_render())?;
        let decoded_media = session.decode_slide_media_map_at_dpi(slide_index, dpi)?;
        let surface = rasterize_compiled_scene_with_bg_shader(
            slide_size,
            &bg_shader,
            &render_out.nodes,
            &render_out.arena,
            &decoded_media,
            dpi,
        );
        let total_px = surface.width.saturating_mul(surface.height);
        let mut rgba_bytes = if rgba_mirror_enabled {
            vec![0u8; (total_px as usize) * 4]
        } else {
            Vec::new()
        };
        if rgba_mirror_enabled {
            sync_rgba_scissor(
                &surface,
                &mut rgba_bytes,
                PixelScissor::full(surface.width, surface.height),
            );
        }

        let shape_sigs = snapshot_shape_signatures(session, slide_index)?;
        let full_sc = PixelScissor::full(surface.width, surface.height);
        let last_stats = IncrementalFrameStats {
            dirty_bitboard: DirtyTileBitboard::FULL,
            dirty_tiles: 64,
            dirty_pixels: total_px,
            total_pixels: total_px,
            bounding_scissor: full_sc,
            disjoint_rects: vec![full_sc],
            nodes_compiled: render_out.nodes.len(),
            table_cells_pruned: 0,
            chart_points_pruned: 0,
        };

        Ok(Self {
            slide_index,
            slide_size,
            dpi,
            background,
            bg_shader,
            surface,
            rgba_bytes,
            rgba_mirror_enabled,
            shape_sigs,
            decoded_media,
            last_stats,
            webgpu_batch: None,
        })
    }

    /// Enables the RGBA8 mirror lazily on demand when a Canvas2D host requests `rgba_bytes`.
    pub fn ensure_rgba_mirror(&mut self) -> &[u8] {
        if !self.rgba_mirror_enabled {
            let total_px = self.surface.width.saturating_mul(self.surface.height) as usize;
            self.rgba_bytes.resize(total_px * 4, 0);
            sync_rgba_scissor(
                &self.surface,
                &mut self.rgba_bytes,
                PixelScissor::full(self.surface.width, self.surface.height),
            );
            self.rgba_mirror_enabled = true;
        }
        &self.rgba_bytes
    }

    #[inline]
    pub fn width(&self) -> u32 {
        self.surface.width
    }

    #[inline]
    pub fn height(&self) -> u32 {
        self.surface.height
    }

    #[inline]
    pub fn dpi(&self) -> f64 {
        self.dpi
    }

    #[inline]
    pub fn slide_index(&self) -> usize {
        self.slide_index
    }

    #[inline]
    pub fn surface(&self) -> &RasterSurface {
        &self.surface
    }

    /// `[R, G, B, A]` linear-memory framebuffer ready for HTML5 `Canvas2D` `ImageData`.
    #[inline]
    pub fn rgba_bytes(&self) -> &[u8] {
        &self.rgba_bytes
    }

    /// Canonical single-framebuffer `PackedRgba` (`bgra8unorm` on little-endian targets) for WebGPU `writeTexture`.
    #[inline]
    pub fn bgra_words(&self) -> &[PackedRgba] {
        &self.surface.pixels
    }

    #[inline]
    pub fn last_stats(&self) -> &IncrementalFrameStats {
        &self.last_stats
    }

    pub fn build_webgpu_batch(
        &mut self,
        session: &PresentationSession,
    ) -> Result<&WebGpuBatchBuffer, EngineError> {
        let resolved = session.resolve_slide(self.slide_index)?;
        let batch = compile_webgpu_batch(
            self.slide_size,
            resolved.background,
            &resolved.nodes,
            &resolved.arena,
            self.dpi,
        );
        Ok(self.webgpu_batch.insert(batch))
    }

    #[inline]
    pub fn cached_webgpu_batch(&self) -> Option<&WebGpuBatchBuffer> {
        self.webgpu_batch.as_ref()
    }

    pub fn apply_incremental(
        &mut self,
        session: &mut PresentationSession,
        cmds: &[EditCommand],
    ) -> Result<IncrementalFrameStats, EngineError> {
        if cmds.is_empty() {
            let empty_stats = IncrementalFrameStats {
                dirty_bitboard: DirtyTileBitboard::EMPTY,
                dirty_tiles: 0,
                dirty_pixels: 0,
                total_pixels: self.surface.width * self.surface.height,
                bounding_scissor: PixelScissor::EMPTY,
                disjoint_rects: Vec::new(),
                nodes_compiled: 0,
                table_cells_pruned: 0,
                chart_points_pruned: 0,
            };
            self.last_stats = empty_stats.clone();
            return Ok(empty_stats);
        }

        let w = self.surface.width;
        let h = self.surface.height;
        let mut dirty_board = DirtyTileBitboard::EMPTY;
        let mut raw_scissors = Vec::with_capacity(cmds.len() * 2);

        for cmd in cmds {
            if cmd.slide_index() == self.slide_index {
                if let Some(sig) = self.shape_sigs.get(&cmd.shape_id()) {
                    let expanded = sig.aabb.expand(sig.halo_emu);
                    dirty_board = dirty_board
                        .union(DirtyTileBitboard::from_emu_aabb(expanded, self.dpi, w, h));
                    let sc = PixelScissor::from_emu_aabb(expanded, self.dpi, w, h);
                    if !sc.is_empty() {
                        raw_scissors.push(sc);
                    }
                }
            }
        }

        session.apply_batch(cmds)?;
        let raw_xml_hashes = session.resolve_slide_raw_xml_hash(self.slide_index)?;

        for cmd in cmds {
            if cmd.slide_index() == self.slide_index {
                let sid = cmd.shape_id();
                let single_out = session
                    .query(self.slide_index)
                    .only_shape(sid)
                    .bounds_only()
                    .run()?;
                if let Some(node) = single_out.nodes.first() {
                    let xml_h = raw_xml_hashes.get(&sid).copied().unwrap_or(0);
                    let new_sig = compute_node_signature(node, xml_h);
                    let expanded = new_sig.aabb.expand(new_sig.halo_emu);
                    dirty_board = dirty_board
                        .union(DirtyTileBitboard::from_emu_aabb(expanded, self.dpi, w, h));
                    let sc = PixelScissor::from_emu_aabb(expanded, self.dpi, w, h);
                    if !sc.is_empty() {
                        raw_scissors.push(sc);
                    }
                    self.shape_sigs.insert(sid, new_sig);
                }
            }
        }

        self.repaint_dirty_regions(session, dirty_board, &raw_scissors)
    }

    pub fn undo_incremental(
        &mut self,
        session: &mut PresentationSession,
    ) -> Result<Option<IncrementalFrameStats>, EngineError> {
        let before = self.shape_sigs.clone();
        if !session.undo() {
            return Ok(None);
        }
        if self.slide_index >= session.slide_count() {
            self.slide_index = session.slide_count().saturating_sub(1);
        }
        self.decoded_media = session.decode_slide_media_map_at_dpi(self.slide_index, self.dpi)?;
        let after = snapshot_shape_signatures(session, self.slide_index)?;
        let (board, raw_scissors) = diff_signatures_to_regions(
            &before,
            &after,
            self.dpi,
            self.surface.width,
            self.surface.height,
        );
        self.shape_sigs = after;
        Ok(Some(self.repaint_dirty_regions(
            session,
            board,
            &raw_scissors,
        )?))
    }

    pub fn redo_incremental(
        &mut self,
        session: &mut PresentationSession,
    ) -> Result<Option<IncrementalFrameStats>, EngineError> {
        let before = self.shape_sigs.clone();
        if !session.redo() {
            return Ok(None);
        }
        if self.slide_index >= session.slide_count() {
            self.slide_index = session.slide_count().saturating_sub(1);
        }
        self.decoded_media = session.decode_slide_media_map_at_dpi(self.slide_index, self.dpi)?;
        let after = snapshot_shape_signatures(session, self.slide_index)?;
        let (board, raw_scissors) = diff_signatures_to_regions(
            &before,
            &after,
            self.dpi,
            self.surface.width,
            self.surface.height,
        );
        self.shape_sigs = after;
        Ok(Some(self.repaint_dirty_regions(
            session,
            board,
            &raw_scissors,
        )?))
    }

    fn repaint_dirty_regions(
        &mut self,
        session: &PresentationSession,
        board: DirtyTileBitboard,
        raw_scissors: &[PixelScissor],
    ) -> Result<IncrementalFrameStats, EngineError> {
        let w = self.surface.width;
        let h = self.surface.height;
        let total_px = w.saturating_mul(h);
        if board.is_empty() {
            let stats = IncrementalFrameStats {
                dirty_bitboard: DirtyTileBitboard::EMPTY,
                dirty_tiles: 0,
                dirty_pixels: 0,
                total_pixels: total_px,
                bounding_scissor: PixelScissor::EMPTY,
                disjoint_rects: Vec::new(),
                nodes_compiled: 0,
                table_cells_pruned: 0,
                chart_points_pruned: 0,
            };
            self.last_stats = stats.clone();
            return Ok(stats);
        }

        self.background = session.slide_background_color(self.slide_index)?;
        let rects = refine_disjoint_tile_scissors(board, raw_scissors, w, h);
        let mut bounding = PixelScissor::EMPTY;
        for &r in &rects {
            bounding = bounding.union(r);
        }

        let max_halo = self
            .shape_sigs
            .values()
            .map(|s| s.halo_emu)
            .max()
            .unwrap_or(BASE_HALO_EXPAND_EMU);

        let mut dirty_px = 0u32;
        let mut nodes_compiled = 0usize;
        let mut table_cells_pruned = 0usize;
        let mut chart_points_pruned = 0usize;

        for &sc in &rects {
            dirty_px = dirty_px.saturating_add(sc.pixel_area());
            let vp_emu = sc.to_emu_aabb(self.dpi).expand(max_halo);
            let q = SceneQuery::full_render().in_viewport(vp_emu);
            let out = session.execute_render_query(self.slide_index, &q)?;
            nodes_compiled += out.nodes.len();
            table_cells_pruned += out.explain.table_cells_pruned_by_viewport;
            chart_points_pruned += out.explain.chart_points_pruned_by_viewport;

            for node in &out.nodes {
                if let FillStyle::Blip(ref b) = node.fill {
                    let key = if !b.rel_id.is_empty() {
                        &b.rel_id
                    } else if let Some(ref sr) = b.svg_rel_id {
                        sr
                    } else {
                        continue;
                    };
                    if !self.decoded_media.contains_key(key) {
                        let chosen = b.svg_rel_id.as_deref().unwrap_or(&b.rel_id);
                        if let Some(bytes) =
                            session.resolve_slide_rel_bytes(self.slide_index, chosen)
                        {
                            if let Some(img) = decode_image_rgba_sized(&bytes, 1024) {
                                self.decoded_media.insert(key.clone(), img);
                            }
                        } else if let Some(bytes) =
                            session.resolve_slide_rel_bytes(self.slide_index, &b.rel_id)
                        {
                            if let Some(img) = decode_image_rgba_sized(&bytes, 1024) {
                                self.decoded_media.insert(key.clone(), img);
                            }
                        }
                    }
                }
            }

            self.bg_shader = session.slide_background_shader(self.slide_index)?;
            rasterize_compiled_scene_into_scissor_with_bg(
                &mut self.surface,
                &self.bg_shader,
                &out.nodes,
                &out.arena,
                &self.decoded_media,
                self.dpi,
                sc,
            );
            if self.rgba_mirror_enabled {
                sync_rgba_scissor(&self.surface, &mut self.rgba_bytes, sc);
            }
        }

        self.webgpu_batch = None;
        let stats = IncrementalFrameStats {
            dirty_bitboard: board,
            dirty_tiles: board.tile_count(),
            dirty_pixels: dirty_px,
            total_pixels: total_px,
            bounding_scissor: bounding,
            disjoint_rects: rects,
            nodes_compiled,
            table_cells_pruned,
            chart_points_pruned,
        };
        self.last_stats = stats.clone();
        Ok(stats)
    }
}

fn diff_signatures_to_regions(
    before: &HashMap<u32, CachedShapeSignature>,
    after: &HashMap<u32, CachedShapeSignature>,
    dpi: f64,
    w: u32,
    h: u32,
) -> (DirtyTileBitboard, Vec<PixelScissor>) {
    let mut board = DirtyTileBitboard::EMPTY;
    let mut raw = Vec::new();
    let mut push_aabb = |aabb: AabbEmu, halo: i64| {
        let exp = aabb.expand(halo);
        board = board.union(DirtyTileBitboard::from_emu_aabb(exp, dpi, w, h));
        let sc = PixelScissor::from_emu_aabb(exp, dpi, w, h);
        if !sc.is_empty() {
            raw.push(sc);
        }
    };
    for (id, b_sig) in before {
        match after.get(id) {
            Some(a_sig) if a_sig == b_sig => {}
            Some(a_sig) => {
                push_aabb(b_sig.aabb, b_sig.halo_emu);
                push_aabb(a_sig.aabb, a_sig.halo_emu);
            }
            None => {
                push_aabb(b_sig.aabb, b_sig.halo_emu);
            }
        }
    }
    for (id, a_sig) in after {
        if !before.contains_key(id) {
            push_aabb(a_sig.aabb, a_sig.halo_emu);
        }
    }
    (board, raw)
}

fn sync_rgba_scissor(surface: &RasterSurface, rgba_bytes: &mut [u8], scissor: PixelScissor) {
    let sc = scissor.clamp_to(surface.width, surface.height);
    if sc.is_empty() {
        return;
    }
    let stride = surface.width as usize;
    let x0 = sc.min_x as usize;
    let x1 = sc.max_x as usize;
    for py in (sc.min_y as usize)..(sc.max_y as usize) {
        let row_base = py * stride;
        for px in x0..x1 {
            let idx = row_base + px;
            let bytes = surface.pixels[idx].to_rgba_bytes();
            let dst_off = idx * 4;
            rgba_bytes[dst_off] = bytes[0];
            rgba_bytes[dst_off + 1] = bytes[1];
            rgba_bytes[dst_off + 2] = bytes[2];
            rgba_bytes[dst_off + 3] = bytes[3];
        }
    }
}
