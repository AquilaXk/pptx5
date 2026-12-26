//! Pure-Rust TrueType / OpenType CFF / TTC (SFNT) binary font parser
//! supporting `head`, `hhea`, `maxp`, `OS/2`, `post`, `cmap` (Format 4 & 12),
//! `hmtx`, `kern` (Format 0), `loca`+`glyf`, and `CFF ` Type 2 CharStrings.

use crate::cff::CffTableMeta;
use crate::gpos_kern::KerningEngine;
use crate::gsub_shaper::GsubEngine;
use pptx5_geom::{ArenaPathRef, PathArena, SubpathBuilder, SubpathFlags, SubpathShade};
use std::sync::Arc;

#[inline]
fn rd_u16(buf: &[u8], off: usize) -> Option<u16> {
    let b = buf.get(off..off + 2)?;
    Some(u16::from_be_bytes([b[0], b[1]]))
}

#[inline]
fn rd_i16(buf: &[u8], off: usize) -> Option<i16> {
    let b = buf.get(off..off + 2)?;
    Some(i16::from_be_bytes([b[0], b[1]]))
}

#[inline]
fn rd_u32(buf: &[u8], off: usize) -> Option<u32> {
    let b = buf.get(off..off + 4)?;
    Some(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

#[derive(Debug, Clone, Copy)]
struct TableRecord {
    tag: [u8; 4],
    offset: usize,
    length: usize,
}

#[derive(Debug, Clone, Copy)]
enum CmapSubtable {
    Format4 {
        offset: usize,
        seg_count: usize,
        is_symbol: bool,
    },
    Format12 {
        offset: usize,
        num_groups: usize,
    },
}

#[derive(Debug, Clone, Copy)]
struct FontTransform2x3 {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    dx: f64,
    dy: f64,
}

impl FontTransform2x3 {
    const IDENTITY: Self = Self {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        dx: 0.0,
        dy: 0.0,
    };

    #[inline]
    fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        (
            self.a * x + self.c * y + self.dx,
            self.b * x + self.d * y + self.dy,
        )
    }

    #[inline]
    fn compose(&self, child: &Self) -> Self {
        let (dx, dy) = self.apply(child.dx, child.dy);
        Self {
            a: self.a * child.a + self.c * child.b,
            b: self.b * child.a + self.d * child.b,
            c: self.a * child.c + self.c * child.d,
            d: self.b * child.c + self.d * child.d,
            dx,
            dy,
        }
    }
}

#[derive(Debug, Clone)]
enum OutlineBackend {
    TrueType {
        loca_is_long: bool,
        loca_range: (usize, usize),
        glyf_range: (usize, usize),
    },
    Cff(CffTableMeta),
}

#[derive(Debug, Clone)]
pub struct SfntFont {
    data: Arc<[u8]>,
    face_index: usize,
    pub units_per_em: u16,
    pub ascender: i16,
    pub descender: i16,
    pub line_gap: i16,
    pub win_ascent: u16,
    pub win_descent: u16,
    pub underline_pos: i16,
    pub underline_thick: i16,
    pub strikeout_pos: i16,
    pub strikeout_thick: i16,
    pub num_glyphs: u16,
    num_h_metrics: u16,
    hmtx_range: (usize, usize),
    outlines: OutlineBackend,
    cmap_primary: Option<CmapSubtable>,
    cmap_bmp_fallback: Option<CmapSubtable>,
    kerning: KerningEngine,
    pub gsub: GsubEngine,
}

impl SfntFont {
    pub fn parse(raw: Arc<[u8]>, face_index: usize) -> Option<Self> {
        if raw.len() < 12 {
            return None;
        }
        let dir_offset = if &raw[0..4] == b"ttcf" {
            let num_fonts = rd_u32(&raw, 8)? as usize;
            if face_index >= num_fonts {
                return None;
            }
            rd_u32(&raw, 12 + face_index * 4)? as usize
        } else {
            if face_index != 0 {
                return None;
            }
            0
        };

        let sfnt_ver = rd_u32(&raw, dir_offset)?;
        if sfnt_ver != 0x0001_0000 && sfnt_ver != 0x7472_7565 && sfnt_ver != 0x4F54_544F {
            return None;
        }
        let num_tables = rd_u16(&raw, dir_offset + 4)? as usize;
        let rec_base = dir_offset + 12;
        if rec_base + num_tables * 16 > raw.len() {
            return None;
        }

        let mut tables = Vec::with_capacity(num_tables);
        for i in 0..num_tables {
            let p = rec_base + i * 16;
            let tag = [raw[p], raw[p + 1], raw[p + 2], raw[p + 3]];
            let offset = rd_u32(&raw, p + 8)? as usize;
            let length = rd_u32(&raw, p + 12)? as usize;
            if offset.saturating_add(length) <= raw.len() {
                tables.push(TableRecord {
                    tag,
                    offset,
                    length,
                });
            }
        }

        let find_tbl = |name: &[u8; 4]| -> Option<(usize, usize)> {
            tables
                .iter()
                .find(|t| &t.tag == name)
                .map(|t| (t.offset, t.length))
        };

        let (head_off, head_len) = find_tbl(b"head")?;
        if head_len < 54 {
            return None;
        }
        let units_per_em = rd_u16(&raw, head_off + 18)?.max(64);
        let index_to_loc_format = rd_i16(&raw, head_off + 50)?;
        let loca_is_long = index_to_loc_format != 0;

        let (hhea_off, hhea_len) = find_tbl(b"hhea")?;
        if hhea_len < 36 {
            return None;
        }
        let hhea_asc = rd_i16(&raw, hhea_off + 4)?;
        let hhea_desc = rd_i16(&raw, hhea_off + 6)?;
        let hhea_gap = rd_i16(&raw, hhea_off + 8)?;
        let num_h_metrics = rd_u16(&raw, hhea_off + 34)?.max(1);

        let (maxp_off, maxp_len) = find_tbl(b"maxp")?;
        if maxp_len < 6 {
            return None;
        }
        let num_glyphs = rd_u16(&raw, maxp_off + 4)?.max(1);

        let hmtx_range = find_tbl(b"hmtx")?;

        let outlines =
            if let (Some(loca_range), Some(glyf_range)) = (find_tbl(b"loca"), find_tbl(b"glyf")) {
                OutlineBackend::TrueType {
                    loca_is_long,
                    loca_range,
                    glyf_range,
                }
            } else if let Some((cff_off, cff_len)) = find_tbl(b"CFF ") {
                OutlineBackend::Cff(CffTableMeta::parse(&raw, cff_off, cff_len)?)
            } else {
                return None;
            };

        let mut ascender = hhea_asc;
        let mut descender = hhea_desc;
        let mut line_gap = hhea_gap;
        let mut win_ascent = hhea_asc.max(0) as u16;
        let mut win_descent = (-hhea_desc).max(0) as u16;
        let mut strikeout_thick = ((units_per_em as i32) / 20).max(1) as i16;
        let mut strikeout_pos = ((units_per_em as i32) * 3 / 10) as i16;

        if let Some((os2_off, os2_len)) = find_tbl(b"OS/2") {
            if os2_len >= 78 {
                strikeout_thick = rd_i16(&raw, os2_off + 26).unwrap_or(strikeout_thick).max(1);
                strikeout_pos = rd_i16(&raw, os2_off + 28).unwrap_or(strikeout_pos);
                let typo_asc = rd_i16(&raw, os2_off + 68).unwrap_or(hhea_asc);
                let typo_desc = rd_i16(&raw, os2_off + 70).unwrap_or(hhea_desc);
                let typo_gap = rd_i16(&raw, os2_off + 72).unwrap_or(hhea_gap);
                let w_asc = rd_u16(&raw, os2_off + 74).unwrap_or(win_ascent);
                let w_desc = rd_u16(&raw, os2_off + 76).unwrap_or(win_descent);
                if w_asc > 0 {
                    win_ascent = w_asc;
                    win_descent = w_desc;
                }
                if typo_asc > 0 {
                    ascender = typo_asc;
                    descender = typo_desc;
                    line_gap = typo_gap;
                }
            }
        }

        let mut underline_pos = -(((units_per_em as i32) / 10) as i16);
        let mut underline_thick = ((units_per_em as i32) / 16).max(1) as i16;
        if let Some((post_off, post_len)) = find_tbl(b"post") {
            if post_len >= 12 {
                let up = rd_i16(&raw, post_off + 8).unwrap_or(underline_pos);
                let ut = rd_i16(&raw, post_off + 10).unwrap_or(underline_thick);
                if ut > 0 {
                    underline_pos = up;
                    underline_thick = ut;
                }
            }
        }

        let (cmap_primary, cmap_bmp_fallback) = match find_tbl(b"cmap") {
            Some((cmap_off, cmap_len)) => parse_cmap_directory(&raw, cmap_off, cmap_len),
            None => (None, None),
        };

        let kerning = KerningEngine::parse(Arc::clone(&raw), find_tbl(b"kern"), find_tbl(b"GPOS"));
        let gsub = GsubEngine::parse(Arc::clone(&raw), find_tbl(b"GSUB"));

        Some(Self {
            data: raw,
            face_index,
            units_per_em,
            ascender,
            descender,
            line_gap,
            win_ascent,
            win_descent,
            underline_pos,
            underline_thick,
            strikeout_pos,
            strikeout_thick,
            num_glyphs,
            num_h_metrics,
            hmtx_range,
            outlines,
            cmap_primary,
            cmap_bmp_fallback,
            kerning,
            gsub,
        })
    }

    #[inline]
    pub fn upem_f64(&self) -> f64 {
        self.units_per_em as f64
    }

    /// Returns the raw SFNT/TTC byte backing this parsed face.
    #[inline]
    pub fn raw_data(&self) -> &Arc<[u8]> {
        &self.data
    }

    /// Returns the zero-based face index inside a TrueType Collection (`0` for standalone files).
    #[inline]
    pub const fn face_index(&self) -> usize {
        self.face_index
    }

    /// Returns `true` when the face uses TrueType `loca`/`glyf` outlines (rather than CFF).
    #[inline]
    pub const fn is_truetype(&self) -> bool {
        matches!(self.outlines, OutlineBackend::TrueType { .. })
    }

    #[inline]
    pub fn map_char(&self, ch: char) -> u16 {
        let cp = ch as u32;
        if let Some(sub) = self.cmap_primary {
            let gid = lookup_cmap_subtable(&self.data, sub, cp);
            if gid != 0 {
                return gid;
            }
        }
        if let Some(sub) = self.cmap_bmp_fallback {
            let gid = lookup_cmap_subtable(&self.data, sub, cp);
            if gid != 0 {
                return gid;
            }
        }
        0
    }

    #[inline]
    pub fn h_metrics(&self, glyph_id: u16) -> (u16, i16) {
        let (off, len) = self.hmtx_range;
        let gid = glyph_id.min(self.num_glyphs.saturating_sub(1)) as usize;
        let nhm = self.num_h_metrics as usize;
        if gid < nhm {
            let pos = off + gid * 4;
            if pos + 4 <= off + len {
                let adv = rd_u16(&self.data, pos).unwrap_or(self.units_per_em / 2);
                let lsb = rd_i16(&self.data, pos + 2).unwrap_or(0);
                return (adv, lsb);
            }
        } else if nhm > 0 {
            let last_adv_pos = off + (nhm - 1) * 4;
            let adv = rd_u16(&self.data, last_adv_pos).unwrap_or(self.units_per_em / 2);
            let lsb_pos = off + nhm * 4 + (gid - nhm) * 2;
            let lsb = if lsb_pos + 2 <= off + len {
                rd_i16(&self.data, lsb_pos).unwrap_or(0)
            } else {
                0
            };
            return (adv, lsb);
        }
        (self.units_per_em / 2, 0)
    }

    #[inline]
    pub fn kern_advance(&self, left_gid: u16, right_gid: u16) -> i16 {
        self.kerning.query_pair_kern_funits(left_gid, right_gid)
    }

    #[inline]
    pub fn mark_to_base_offset(&self, base_gid: u16, mark_gid: u16) -> Option<(i16, i16)> {
        self.kerning
            .query_mark_to_base_offset_funits(base_gid, mark_gid)
    }

    #[inline]
    pub fn mark_to_mark_offset(&self, prev_mark_gid: u16, mark_gid: u16) -> Option<(i16, i16)> {
        self.kerning
            .query_mark_to_mark_offset_funits(prev_mark_gid, mark_gid)
    }

    fn glyph_byte_slice(
        &self,
        glyph_id: u16,
        loca_is_long: bool,
        loca_range: (usize, usize),
        glyf_range: (usize, usize),
    ) -> Option<&[u8]> {
        if glyph_id >= self.num_glyphs {
            return None;
        }
        let idx = glyph_id as usize;
        let (loca_off, loca_len) = loca_range;
        let (g0, g1) = if loca_is_long {
            let p = loca_off + idx * 4;
            if p + 8 > loca_off + loca_len {
                return None;
            }
            (
                rd_u32(&self.data, p)? as usize,
                rd_u32(&self.data, p + 4)? as usize,
            )
        } else {
            let p = loca_off + idx * 2;
            if p + 4 > loca_off + loca_len {
                return None;
            }
            (
                (rd_u16(&self.data, p)? as usize) * 2,
                (rd_u16(&self.data, p + 2)? as usize) * 2,
            )
        };
        if g1 <= g0 {
            return None;
        }
        let (glyf_off, glyf_len) = glyf_range;
        if g1 > glyf_len {
            return None;
        }
        self.data.get((glyf_off + g0)..(glyf_off + g1))
    }

    pub fn emit_glyph_normalized(&self, glyph_id: u16, arena: &mut PathArena) -> ArenaPathRef {
        let sub_start = arena.mark_shape_start();
        let inv_upem = 1.0 / (self.units_per_em as f64);
        let flags = SubpathFlags::fill_only(SubpathShade::Norm);
        let mut builder = arena.begin_subpath(flags);
        match &self.outlines {
            OutlineBackend::TrueType {
                loca_is_long,
                loca_range,
                glyf_range,
            } => {
                self.emit_truetype_recursive(
                    glyph_id,
                    *loca_is_long,
                    *loca_range,
                    *glyf_range,
                    &FontTransform2x3::IDENTITY,
                    inv_upem,
                    0,
                    &mut builder,
                );
            }
            OutlineBackend::Cff(cff_meta) => {
                cff_meta.emit_glyph(&self.data, glyph_id, inv_upem, &mut builder);
            }
        }
        builder.finish();
        arena.finish_shape(sub_start)
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_truetype_recursive(
        &self,
        glyph_id: u16,
        loca_is_long: bool,
        loca_range: (usize, usize),
        glyf_range: (usize, usize),
        xfrm: &FontTransform2x3,
        inv_upem: f64,
        depth: u8,
        builder: &mut SubpathBuilder<'_>,
    ) {
        if depth > 8 {
            return;
        }
        let slice = match self.glyph_byte_slice(glyph_id, loca_is_long, loca_range, glyf_range) {
            Some(s) if s.len() >= 10 => s,
            _ => return,
        };
        let num_contours = match rd_i16(slice, 0) {
            Some(n) => n,
            None => return,
        };
        if num_contours > 0 {
            emit_simple_glyph(slice, num_contours as usize, xfrm, inv_upem, builder);
        } else if num_contours < 0 {
            self.emit_compound_glyph(
                slice,
                loca_is_long,
                loca_range,
                glyf_range,
                xfrm,
                inv_upem,
                depth,
                builder,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_compound_glyph(
        &self,
        slice: &[u8],
        loca_is_long: bool,
        loca_range: (usize, usize),
        glyf_range: (usize, usize),
        parent_xfrm: &FontTransform2x3,
        inv_upem: f64,
        depth: u8,
        builder: &mut SubpathBuilder<'_>,
    ) {
        const ARG_1_AND_2_ARE_WORDS: u16 = 0x0001;
        const ARGS_ARE_XY_VALUES: u16 = 0x0002;
        const WE_HAVE_A_SCALE: u16 = 0x0008;
        const MORE_COMPONENTS: u16 = 0x0020;
        const WE_HAVE_AN_XY_SCALE: u16 = 0x0040;
        const WE_HAVE_A_TWO_BY_TWO: u16 = 0x0080;

        let mut pos = 10usize;
        loop {
            if pos + 4 > slice.len() {
                break;
            }
            let flags = match rd_u16(slice, pos) {
                Some(f) => f,
                None => break,
            };
            let comp_gid = match rd_u16(slice, pos + 2) {
                Some(g) => g,
                None => break,
            };
            pos += 4;

            let (dx, dy) = if (flags & ARG_1_AND_2_ARE_WORDS) != 0 {
                if pos + 4 > slice.len() {
                    break;
                }
                let a1 = rd_i16(slice, pos).unwrap_or(0);
                let a2 = rd_i16(slice, pos + 2).unwrap_or(0);
                pos += 4;
                if (flags & ARGS_ARE_XY_VALUES) != 0 {
                    (a1 as f64, a2 as f64)
                } else {
                    (0.0, 0.0)
                }
            } else {
                if pos + 2 > slice.len() {
                    break;
                }
                let a1 = slice[pos] as i8;
                let a2 = slice[pos + 1] as i8;
                pos += 2;
                if (flags & ARGS_ARE_XY_VALUES) != 0 {
                    (a1 as f64, a2 as f64)
                } else {
                    (0.0, 0.0)
                }
            };

            let mut local = FontTransform2x3 {
                a: 1.0,
                b: 0.0,
                c: 0.0,
                d: 1.0,
                dx,
                dy,
            };

            if (flags & WE_HAVE_A_SCALE) != 0 {
                if pos + 2 > slice.len() {
                    break;
                }
                let s = (rd_i16(slice, pos).unwrap_or(16384) as f64) / 16384.0;
                pos += 2;
                local.a = s;
                local.d = s;
            } else if (flags & WE_HAVE_AN_XY_SCALE) != 0 {
                if pos + 4 > slice.len() {
                    break;
                }
                local.a = (rd_i16(slice, pos).unwrap_or(16384) as f64) / 16384.0;
                local.d = (rd_i16(slice, pos + 2).unwrap_or(16384) as f64) / 16384.0;
                pos += 4;
            } else if (flags & WE_HAVE_A_TWO_BY_TWO) != 0 {
                if pos + 8 > slice.len() {
                    break;
                }
                local.a = (rd_i16(slice, pos).unwrap_or(16384) as f64) / 16384.0;
                local.b = (rd_i16(slice, pos + 2).unwrap_or(0) as f64) / 16384.0;
                local.c = (rd_i16(slice, pos + 4).unwrap_or(0) as f64) / 16384.0;
                local.d = (rd_i16(slice, pos + 6).unwrap_or(16384) as f64) / 16384.0;
                pos += 8;
            }

            let combined = parent_xfrm.compose(&local);
            self.emit_truetype_recursive(
                comp_gid,
                loca_is_long,
                loca_range,
                glyf_range,
                &combined,
                inv_upem,
                depth + 1,
                builder,
            );

            if (flags & MORE_COMPONENTS) == 0 {
                break;
            }
        }
    }
}

fn emit_simple_glyph(
    slice: &[u8],
    num_contours: usize,
    xfrm: &FontTransform2x3,
    inv_upem: f64,
    builder: &mut SubpathBuilder<'_>,
) {
    const ON_CURVE: u8 = 0x01;
    const X_SHORT: u8 = 0x02;
    const Y_SHORT: u8 = 0x04;
    const REPEAT: u8 = 0x08;
    const X_SAME_OR_POS: u8 = 0x10;
    const Y_SAME_OR_POS: u8 = 0x20;

    let ends_end = 10 + num_contours * 2;
    if ends_end + 2 > slice.len() {
        return;
    }
    let mut end_pts = Vec::with_capacity(num_contours);
    for i in 0..num_contours {
        let ep = match rd_u16(slice, 10 + i * 2) {
            Some(v) => v as usize,
            None => return,
        };
        end_pts.push(ep);
    }
    let last_pt = match end_pts.last() {
        Some(&v) => v,
        None => return,
    };
    let num_points = last_pt + 1;
    if num_points > 16_384 {
        return;
    }

    let insn_len = match rd_u16(slice, ends_end) {
        Some(v) => v as usize,
        None => return,
    };
    let mut pos = ends_end + 2 + insn_len;
    if pos > slice.len() {
        return;
    }

    let mut flags = Vec::with_capacity(num_points);
    while flags.len() < num_points {
        let f = match slice.get(pos) {
            Some(&b) => b,
            None => return,
        };
        pos += 1;
        flags.push(f);
        if (f & REPEAT) != 0 {
            let count = match slice.get(pos) {
                Some(&c) => c as usize,
                None => return,
            };
            pos += 1;
            let rem = num_points - flags.len();
            for _ in 0..count.min(rem) {
                flags.push(f);
            }
        }
    }

    let mut xs = Vec::with_capacity(num_points);
    let mut cur_x: i32 = 0;
    for &f in &flags {
        if (f & X_SHORT) != 0 {
            let dx = match slice.get(pos) {
                Some(&b) => b as i32,
                None => return,
            };
            pos += 1;
            if (f & X_SAME_OR_POS) != 0 {
                cur_x += dx;
            } else {
                cur_x -= dx;
            }
        } else if (f & X_SAME_OR_POS) == 0 {
            let dx = match rd_i16(slice, pos) {
                Some(v) => v as i32,
                None => return,
            };
            pos += 2;
            cur_x += dx;
        }
        xs.push(cur_x);
    }

    let mut ys = Vec::with_capacity(num_points);
    let mut cur_y: i32 = 0;
    for &f in &flags {
        if (f & Y_SHORT) != 0 {
            let dy = match slice.get(pos) {
                Some(&b) => b as i32,
                None => return,
            };
            pos += 1;
            if (f & Y_SAME_OR_POS) != 0 {
                cur_y += dy;
            } else {
                cur_y -= dy;
            }
        } else if (f & Y_SAME_OR_POS) == 0 {
            let dy = match rd_i16(slice, pos) {
                Some(v) => v as i32,
                None => return,
            };
            pos += 2;
            cur_y += dy;
        }
        ys.push(cur_y);
    }

    let map_pt = |idx: usize| -> (f64, f64, bool) {
        let (tx, ty) = xfrm.apply(xs[idx] as f64, ys[idx] as f64);
        (tx * inv_upem, -ty * inv_upem, (flags[idx] & ON_CURVE) != 0)
    };

    let mut start_idx = 0usize;
    for &end_idx in &end_pts {
        if end_idx >= num_points || end_idx < start_idx {
            break;
        }
        let count = end_idx - start_idx + 1;
        if count >= 2 {
            let p0 = map_pt(start_idx);
            let pn = map_pt(end_idx);

            let (first_pos, iter_start, iter_end) = if p0.2 {
                ((p0.0, p0.1), start_idx + 1, end_idx + 1)
            } else if pn.2 {
                ((pn.0, pn.1), start_idx, end_idx)
            } else {
                (
                    (0.5 * (pn.0 + p0.0), 0.5 * (pn.1 + p0.1)),
                    start_idx,
                    end_idx + 1,
                )
            };

            builder.move_to(first_pos.0, first_pos.1);
            let mut pending_ctrl: Option<(f64, f64)> = None;

            for idx in iter_start..iter_end {
                let (px, py, is_on) = map_pt(idx);
                if is_on {
                    if let Some((cx, cy)) = pending_ctrl.take() {
                        builder.quad_to(cx, cy, px, py);
                    } else {
                        builder.line_to(px, py);
                    }
                } else if let Some((cx, cy)) = pending_ctrl {
                    let mx = 0.5 * (cx + px);
                    let my = 0.5 * (cy + py);
                    builder.quad_to(cx, cy, mx, my);
                    pending_ctrl = Some((px, py));
                } else {
                    pending_ctrl = Some((px, py));
                }
            }

            if let Some((cx, cy)) = pending_ctrl {
                builder.quad_to(cx, cy, first_pos.0, first_pos.1);
            }
            builder.close();
        }
        start_idx = end_idx + 1;
    }
}

fn parse_cmap_directory(
    raw: &[u8],
    cmap_off: usize,
    cmap_len: usize,
) -> (Option<CmapSubtable>, Option<CmapSubtable>) {
    if cmap_len < 4 {
        return (None, None);
    }
    let num_sub = match rd_u16(raw, cmap_off + 2) {
        Some(n) => n as usize,
        None => return (None, None),
    };
    if 4 + num_sub * 8 > cmap_len {
        return (None, None);
    }

    let mut best_f12: Option<CmapSubtable> = None;
    let mut best_f4_uni: Option<CmapSubtable> = None;
    let mut best_f4_sym: Option<CmapSubtable> = None;

    for i in 0..num_sub {
        let rec = cmap_off + 4 + i * 8;
        let platform = rd_u16(raw, rec).unwrap_or(0);
        let encoding = rd_u16(raw, rec + 2).unwrap_or(0);
        let rel_off = rd_u32(raw, rec + 4).unwrap_or(0) as usize;
        if rel_off >= cmap_len {
            continue;
        }
        let sub_off = cmap_off + rel_off;
        let fmt = match rd_u16(raw, sub_off) {
            Some(f) => f,
            None => continue,
        };

        if fmt == 12 && (platform == 0 || (platform == 3 && encoding == 10)) {
            if let Some(n_groups) = rd_u32(raw, sub_off + 12) {
                let ng = n_groups as usize;
                if sub_off + 16 + ng * 12 <= raw.len() {
                    best_f12 = Some(CmapSubtable::Format12 {
                        offset: sub_off,
                        num_groups: ng,
                    });
                }
            }
        } else if fmt == 4 {
            if let Some(seg_x2) = rd_u16(raw, sub_off + 6) {
                let seg_count = (seg_x2 as usize) / 2;
                let min_hdr = 16 + seg_count * 8;
                if seg_count > 0 && sub_off + min_hdr <= raw.len() {
                    let is_sym = platform == 3 && encoding == 0;
                    let sub = CmapSubtable::Format4 {
                        offset: sub_off,
                        seg_count,
                        is_symbol: is_sym,
                    };
                    if is_sym {
                        best_f4_sym = Some(sub);
                    } else if platform == 0
                        || (platform == 3 && encoding == 1)
                        || best_f4_uni.is_none()
                    {
                        best_f4_uni = Some(sub);
                    }
                }
            }
        }
    }

    let primary = best_f12.or(best_f4_uni).or(best_f4_sym);
    let fallback = if best_f12.is_some() {
        best_f4_uni.or(best_f4_sym)
    } else {
        best_f4_sym
    };
    (primary, fallback)
}

fn lookup_cmap_subtable(raw: &[u8], sub: CmapSubtable, codepoint: u32) -> u16 {
    match sub {
        CmapSubtable::Format12 { offset, num_groups } => {
            let base = offset + 16;
            let mut lo = 0usize;
            let mut hi = num_groups;
            while lo < hi {
                let mid = lo + (hi - lo) / 2;
                let g_off = base + mid * 12;
                let start_c = rd_u32(raw, g_off).unwrap_or(u32::MAX);
                let end_c = rd_u32(raw, g_off + 4).unwrap_or(0);
                if codepoint < start_c {
                    hi = mid;
                } else if codepoint > end_c {
                    lo = mid + 1;
                } else {
                    let start_gid = rd_u32(raw, g_off + 8).unwrap_or(0);
                    return (start_gid.wrapping_add(codepoint - start_c) & 0xFFFF) as u16;
                }
            }
            0
        }
        CmapSubtable::Format4 {
            offset,
            seg_count,
            is_symbol,
        } => {
            let cp = if is_symbol && codepoint <= 0xFF {
                let pua = lookup_format4_bmp(raw, offset, seg_count, (0xF000 + codepoint) as u16);
                if pua != 0 {
                    return pua;
                }
                codepoint
            } else {
                codepoint
            };
            if cp > 0xFFFF {
                return 0;
            }
            lookup_format4_bmp(raw, offset, seg_count, cp as u16)
        }
    }
}

fn lookup_format4_bmp(raw: &[u8], offset: usize, seg_count: usize, cp: u16) -> u16 {
    let end_base = offset + 14;
    let start_base = end_base + seg_count * 2 + 2;
    let delta_base = start_base + seg_count * 2;
    let range_base = delta_base + seg_count * 2;

    let mut lo = 0usize;
    let mut hi = seg_count;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let end_c = rd_u16(raw, end_base + mid * 2).unwrap_or(0xFFFF);
        if cp > end_c {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    if lo >= seg_count {
        return 0;
    }
    let start_c = rd_u16(raw, start_base + lo * 2).unwrap_or(0xFFFF);
    if cp < start_c {
        return 0;
    }
    let id_delta = rd_i16(raw, delta_base + lo * 2).unwrap_or(0);
    let range_pos = range_base + lo * 2;
    let id_range_offset = rd_u16(raw, range_pos).unwrap_or(0) as usize;

    if id_range_offset == 0 {
        ((cp as i32 + id_delta as i32) & 0xFFFF) as u16
    } else {
        let glyph_idx_addr = range_pos + id_range_offset + ((cp - start_c) as usize) * 2;
        let gid = rd_u16(raw, glyph_idx_addr).unwrap_or(0);
        if gid == 0 {
            0
        } else {
            ((gid as i32 + id_delta as i32) & 0xFFFF) as u16
        }
    }
}
