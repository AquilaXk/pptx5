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

#[inline]
fn count_value_record_u16s(value_format: u16) -> usize {
    (value_format & 0x00FF).count_ones() as usize
}

fn read_x_advance_from_value_record(buf: &[u8], off: usize, value_format: u16) -> i16 {
    if (value_format & 0x0004) == 0 {
        return 0;
    }
    let mut skip_words = 0usize;
    if (value_format & 0x0001) != 0 {
        skip_words += 1;
    }
    if (value_format & 0x0002) != 0 {
        skip_words += 1;
    }
    rd_i16(buf, off + skip_words * 2).unwrap_or(0)
}

fn lookup_opentype_coverage(buf: &[u8], cov_off: usize, glyph_id: u16) -> Option<usize> {
    let fmt = rd_u16(buf, cov_off)?;
    match fmt {
        1 => {
            let count = rd_u16(buf, cov_off + 2)? as usize;
            let arr_base = cov_off + 4;
            if arr_base.saturating_add(count * 2) > buf.len() {
                return None;
            }
            let mut lo = 0usize;
            let mut hi = count;
            while lo < hi {
                let mid = (lo + hi) / 2;
                let g = rd_u16(buf, arr_base + mid * 2)?;
                if g == glyph_id {
                    return Some(mid);
                } else if g < glyph_id {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            None
        }
        2 => {
            let range_count = rd_u16(buf, cov_off + 2)? as usize;
            let rec_base = cov_off + 4;
            if rec_base.saturating_add(range_count * 6) > buf.len() {
                return None;
            }
            let mut lo = 0usize;
            let mut hi = range_count;
            while lo < hi {
                let mid = (lo + hi) / 2;
                let p = rec_base + mid * 6;
                let start_g = rd_u16(buf, p)?;
                let end_g = rd_u16(buf, p + 2)?;
                if glyph_id < start_g {
                    hi = mid;
                } else if glyph_id > end_g {
                    lo = mid + 1;
                } else {
                    let start_cov_idx = rd_u16(buf, p + 4)? as usize;
                    return Some(start_cov_idx + ((glyph_id - start_g) as usize));
                }
            }
            None
        }
        _ => None,
    }
}

fn lookup_opentype_class_def(buf: &[u8], cls_off: usize, glyph_id: u16) -> u16 {
    let fmt = match rd_u16(buf, cls_off) {
        Some(v) => v,
        None => {
            return 0;
        }
    };
    match fmt {
        1 => {
            let start_g = match rd_u16(buf, cls_off + 2) {
                Some(v) => v,
                None => {
                    return 0;
                }
            };
            let count = match rd_u16(buf, cls_off + 4) {
                Some(v) => v,
                None => {
                    return 0;
                }
            };
            if glyph_id < start_g {
                return 0;
            }
            let idx = (glyph_id - start_g) as usize;
            if idx >= (count as usize) {
                return 0;
            }
            rd_u16(buf, cls_off + 6 + idx * 2).unwrap_or(0)
        }
        2 => {
            let range_count = match rd_u16(buf, cls_off + 2) {
                Some(v) => v,
                None => {
                    return 0;
                }
            };
            let rec_base = cls_off + 4;
            let n = range_count as usize;
            if rec_base.saturating_add(n * 6) > buf.len() {
                return 0;
            }
            let mut lo = 0usize;
            let mut hi = n;
            while lo < hi {
                let mid = (lo + hi) / 2;
                let p = rec_base + mid * 6;
                let start_g = match rd_u16(buf, p) {
                    Some(v) => v,
                    None => {
                        return 0;
                    }
                };
                let end_g = match rd_u16(buf, p + 2) {
                    Some(v) => v,
                    None => {
                        return 0;
                    }
                };
                if glyph_id < start_g {
                    hi = mid;
                } else if glyph_id > end_g {
                    lo = mid + 1;
                } else {
                    return rd_u16(buf, p + 4).unwrap_or(0);
                }
            }
            0
        }
        _ => 0,
    }
}

#[derive(Debug, Clone, Copy)]
enum GposPairSubtable {
    Format1 {
        sub_off: usize,
        cov_off: usize,
        vf1: u16,
        vf2: u16,
        pair_set_count: usize,
    },
    Format2 {
        sub_off: usize,
        cov_off: usize,
        vf1: u16,
        vf2: u16,
        class_def1_off: usize,
        class_def2_off: usize,
        class1_count: usize,
        class2_count: usize,
    },
}

#[derive(Debug, Clone, Copy)]
struct KernFormat2Table {
    sub_off: usize,
    row_width: usize,
    left_class_off: usize,
    right_class_off: usize,
    array_off: usize,
}

#[derive(Debug, Clone, Copy)]
struct GposMarkToBaseSubtable {
    sub_off: usize,
    mark_cov_off: usize,
    base_cov_off: usize,
    class_count: usize,
    mark_array_off: usize,
    base_array_off: usize,
}

#[derive(Debug, Clone, Default)]
pub struct KerningEngine {
    data: Option<Arc<[u8]>>,
    kern_format0_pairs: Vec<(u32, i16)>,
    kern_format2_tables: Vec<KernFormat2Table>,
    gpos_pair_subtables: Vec<GposPairSubtable>,
    gpos_mark_to_base: Vec<GposMarkToBaseSubtable>,
    gpos_mark_to_mark: Vec<GposMarkToBaseSubtable>,
}

impl KerningEngine {
    pub fn parse(
        data: Arc<[u8]>,
        kern_range: Option<(usize, usize)>,
        gpos_range: Option<(usize, usize)>,
    ) -> Self {
        let mut engine = Self {
            data: Some(Arc::clone(&data)),
            kern_format0_pairs: Vec::new(),
            kern_format2_tables: Vec::new(),
            gpos_pair_subtables: Vec::new(),
            gpos_mark_to_base: Vec::new(),
            gpos_mark_to_mark: Vec::new(),
        };
        if let Some((k_off, k_len)) = kern_range {
            engine.parse_kern_table(&data, k_off, k_len);
        }
        if let Some((g_off, g_len)) = gpos_range {
            engine.parse_gpos_table(&data, g_off, g_len);
        }
        engine
    }

    pub fn is_empty(&self) -> bool {
        self.kern_format0_pairs.is_empty()
            && self.kern_format2_tables.is_empty()
            && self.gpos_pair_subtables.is_empty()
            && self.gpos_mark_to_base.is_empty()
            && self.gpos_mark_to_mark.is_empty()
    }

    pub fn mark_subtable_count(&self) -> usize {
        self.gpos_mark_to_base.len() + self.gpos_mark_to_mark.len()
    }

    pub fn pair_subtable_count(&self) -> usize {
        self.gpos_pair_subtables.len()
            + self.kern_format2_tables.len()
            + usize::from(!self.kern_format0_pairs.is_empty())
    }

    fn parse_kern_table(&mut self, raw: &[u8], k_off: usize, k_len: usize) {
        if k_len < 4 {
            return;
        }
        let ver_u16 = rd_u16(raw, k_off).unwrap_or(u16::MAX);
        if ver_u16 == 0 {
            let n_tables = rd_u16(raw, k_off + 2).unwrap_or(0) as usize;
            let mut cur = k_off + 4;
            let end_all = k_off.saturating_add(k_len).min(raw.len());
            for _ in 0..n_tables {
                if cur + 6 > end_all {
                    break;
                }
                let sub_len = rd_u16(raw, cur + 2).unwrap_or(0) as usize;
                let coverage = rd_u16(raw, cur + 4).unwrap_or(0);
                let fmt = coverage >> 8;
                let is_horizontal = (coverage & 0x0001) != 0;
                let is_cross_stream = (coverage & 0x0004) != 0;
                if is_horizontal && !is_cross_stream {
                    if fmt == 0 && cur + 14 <= end_all {
                        let n_pairs = rd_u16(raw, cur + 6).unwrap_or(0) as usize;
                        let p_base = cur + 14;
                        for pi in 0..n_pairs {
                            let pp = p_base + pi * 6;
                            if pp + 6 > end_all {
                                break;
                            }
                            if let (Some(l), Some(r), Some(v)) =
                                (rd_u16(raw, pp), rd_u16(raw, pp + 2), rd_i16(raw, pp + 4))
                            {
                                if v != 0 {
                                    self.kern_format0_pairs
                                        .push((((l as u32) << 16) | (r as u32), v));
                                }
                            }
                        }
                    } else if fmt == 2 && cur + 14 <= end_all {
                        let row_width = rd_u16(raw, cur + 6).unwrap_or(0) as usize;
                        let l_off = rd_u16(raw, cur + 8).unwrap_or(0) as usize;
                        let r_off = rd_u16(raw, cur + 10).unwrap_or(0) as usize;
                        let a_off = rd_u16(raw, cur + 12).unwrap_or(0) as usize;
                        if row_width > 0
                            && cur + l_off + 4 <= end_all
                            && cur + r_off + 4 <= end_all
                            && cur + a_off + 2 <= end_all
                        {
                            self.kern_format2_tables.push(KernFormat2Table {
                                sub_off: cur,
                                row_width,
                                left_class_off: cur + l_off,
                                right_class_off: cur + r_off,
                                array_off: cur + a_off,
                            });
                        }
                    }
                }
                if sub_len < 6 {
                    break;
                }
                cur = cur.saturating_add(sub_len);
            }
        } else if ver_u16 == 1 && k_len >= 8 {
            let n_tables = rd_u32(raw, k_off + 4).unwrap_or(0) as usize;
            let mut cur = k_off + 8;
            let end_all = k_off.saturating_add(k_len).min(raw.len());
            for _ in 0..n_tables.min(32) {
                if cur + 8 > end_all {
                    break;
                }
                let sub_len = rd_u32(raw, cur).unwrap_or(0) as usize;
                let coverage = rd_u16(raw, cur + 4).unwrap_or(0);
                let is_vertical = (coverage & 0x8000) != 0;
                let is_cross = (coverage & 0x4000) != 0;
                let fmt = coverage & 0x00FF;
                if !is_vertical && !is_cross && fmt == 0 && cur + 16 <= end_all {
                    let n_pairs = rd_u16(raw, cur + 8).unwrap_or(0) as usize;
                    let p_base = cur + 16;
                    for pi in 0..n_pairs {
                        let pp = p_base + pi * 6;
                        if pp + 6 > end_all {
                            break;
                        }
                        if let (Some(l), Some(r), Some(v)) =
                            (rd_u16(raw, pp), rd_u16(raw, pp + 2), rd_i16(raw, pp + 4))
                        {
                            if v != 0 {
                                self.kern_format0_pairs
                                    .push((((l as u32) << 16) | (r as u32), v));
                            }
                        }
                    }
                }
                if sub_len < 8 {
                    break;
                }
                cur = cur.saturating_add(sub_len);
            }
        }
        self.kern_format0_pairs.sort_unstable_by_key(|p| p.0);
        self.kern_format0_pairs.dedup_by_key(|p| p.0);
    }

    fn parse_gpos_table(&mut self, raw: &[u8], g_off: usize, g_len: usize) {
        if g_len < 10 {
            return;
        }
        let end_all = g_off.saturating_add(g_len).min(raw.len());
        let major = match rd_u16(raw, g_off) {
            Some(v) => v,
            None => {
                return;
            }
        };
        if major != 1 {
            return;
        }
        let feat_rel = match rd_u16(raw, g_off + 6) {
            Some(v) => v,
            None => {
                return;
            }
        };
        let lkp_rel = match rd_u16(raw, g_off + 8) {
            Some(v) => v,
            None => {
                return;
            }
        };
        let feat_list_off = g_off + (feat_rel as usize);
        let lkp_list_off = g_off + (lkp_rel as usize);
        if feat_list_off + 2 > end_all || lkp_list_off + 2 > end_all {
            return;
        }

        let feat_count = rd_u16(raw, feat_list_off).unwrap_or(0) as usize;
        let lkp_count = rd_u16(raw, lkp_list_off).unwrap_or(0) as usize;
        if lkp_count == 0 {
            return;
        }

        let mut kern_lookup_indices: Vec<u16> = Vec::new();
        for fi in 0..feat_count.min(512) {
            let rec = feat_list_off + 2 + fi * 6;
            if rec + 6 > end_all {
                break;
            }
            let tag = &raw[rec..rec + 4];
            if matches!(
                tag,
                b"kern" | b"mark" | b"mkmk" | b"abvm" | b"blwm" | b"dist"
            ) {
                let f_off = feat_list_off + (rd_u16(raw, rec + 4).unwrap_or(0) as usize);
                if f_off + 4 <= end_all {
                    let n_lkp = rd_u16(raw, f_off + 2).unwrap_or(0) as usize;
                    for li in 0..n_lkp.min(128) {
                        if let Some(l_idx) = rd_u16(raw, f_off + 4 + li * 2) {
                            if !kern_lookup_indices.contains(&l_idx) {
                                kern_lookup_indices.push(l_idx);
                            }
                        }
                    }
                }
            }
        }

        for l_idx in kern_lookup_indices {
            if (l_idx as usize) >= lkp_count {
                continue;
            }
            let rel = match rd_u16(raw, lkp_list_off + 2 + (l_idx as usize) * 2) {
                Some(v) => v,
                None => {
                    continue;
                }
            };
            let l_off = lkp_list_off + (rel as usize);
            if l_off + 6 > end_all {
                continue;
            }
            let l_type = rd_u16(raw, l_off).unwrap_or(0);
            let sub_count = rd_u16(raw, l_off + 4).unwrap_or(0) as usize;
            for si in 0..sub_count.min(64) {
                let s_rel = match rd_u16(raw, l_off + 6 + si * 2) {
                    Some(v) => v,
                    None => {
                        continue;
                    }
                };
                let mut sub_off = l_off + (s_rel as usize);
                let mut eff_type = l_type;
                if eff_type == 9 && sub_off + 8 <= end_all {
                    let ext_fmt = rd_u16(raw, sub_off).unwrap_or(0);
                    if ext_fmt == 1 {
                        eff_type = rd_u16(raw, sub_off + 2).unwrap_or(0);
                        let ext_rel = rd_u32(raw, sub_off + 4).unwrap_or(0) as usize;
                        sub_off = sub_off.saturating_add(ext_rel);
                    }
                }
                if eff_type == 4 || eff_type == 6 {
                    if sub_off + 12 <= end_all && rd_u16(raw, sub_off) == Some(1) {
                        let mark_cov_rel = rd_u16(raw, sub_off + 2).unwrap_or(0) as usize;
                        let base_cov_rel = rd_u16(raw, sub_off + 4).unwrap_or(0) as usize;
                        let class_count = rd_u16(raw, sub_off + 6).unwrap_or(0) as usize;
                        let mark_arr_rel = rd_u16(raw, sub_off + 8).unwrap_or(0) as usize;
                        let base_arr_rel = rd_u16(raw, sub_off + 10).unwrap_or(0) as usize;
                        let mark_cov_off = sub_off + mark_cov_rel;
                        let base_cov_off = sub_off + base_cov_rel;
                        let mark_array_off = sub_off + mark_arr_rel;
                        let base_array_off = sub_off + base_arr_rel;
                        if class_count > 0
                            && mark_cov_off + 4 <= end_all
                            && base_cov_off + 4 <= end_all
                            && mark_array_off + 2 <= end_all
                            && base_array_off + 2 <= end_all
                        {
                            let rec = GposMarkToBaseSubtable {
                                sub_off,
                                mark_cov_off,
                                base_cov_off,
                                class_count,
                                mark_array_off,
                                base_array_off,
                            };
                            if eff_type == 4 {
                                self.gpos_mark_to_base.push(rec);
                            } else {
                                self.gpos_mark_to_mark.push(rec);
                            }
                        }
                    }
                    continue;
                }
                if eff_type != 2 || sub_off + 10 > end_all {
                    continue;
                }
                let pos_fmt = rd_u16(raw, sub_off).unwrap_or(0);
                let cov_rel = rd_u16(raw, sub_off + 2).unwrap_or(0) as usize;
                let vf1 = rd_u16(raw, sub_off + 4).unwrap_or(0);
                let vf2 = rd_u16(raw, sub_off + 6).unwrap_or(0);
                let cov_off = sub_off + cov_rel;
                if cov_off + 4 > end_all {
                    continue;
                }
                if pos_fmt == 1 {
                    let pair_set_count = rd_u16(raw, sub_off + 8).unwrap_or(0) as usize;
                    if sub_off + 10 + pair_set_count * 2 <= end_all {
                        self.gpos_pair_subtables.push(GposPairSubtable::Format1 {
                            sub_off,
                            cov_off,
                            vf1,
                            vf2,
                            pair_set_count,
                        });
                    }
                } else if pos_fmt == 2 && sub_off + 16 <= end_all {
                    let cd1_rel = rd_u16(raw, sub_off + 8).unwrap_or(0) as usize;
                    let cd2_rel = rd_u16(raw, sub_off + 10).unwrap_or(0) as usize;
                    let c1_cnt = rd_u16(raw, sub_off + 12).unwrap_or(0) as usize;
                    let c2_cnt = rd_u16(raw, sub_off + 14).unwrap_or(0) as usize;
                    let class_def1_off = sub_off + cd1_rel;
                    let class_def2_off = sub_off + cd2_rel;
                    if class_def1_off + 4 <= end_all
                        && class_def2_off + 4 <= end_all
                        && c1_cnt > 0
                        && c2_cnt > 0
                    {
                        self.gpos_pair_subtables.push(GposPairSubtable::Format2 {
                            sub_off,
                            cov_off,
                            vf1,
                            vf2,
                            class_def1_off,
                            class_def2_off,
                            class1_count: c1_cnt,
                            class2_count: c2_cnt,
                        });
                    }
                }
            }
        }
    }

    pub fn query_pair_kern_funits(&self, left_gid: u16, right_gid: u16) -> i16 {
        let raw = match self.data.as_ref() {
            Some(v) => v,
            None => {
                return 0;
            }
        };

        if !self.gpos_pair_subtables.is_empty() {
            let mut total_adj: i32 = 0;
            for &sub in &self.gpos_pair_subtables {
                if let Some(v) = eval_gpos_pair_subtable(raw, sub, left_gid, right_gid) {
                    total_adj += v as i32;
                }
            }
            if total_adj != 0 {
                return total_adj.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
            }
        }

        let key = ((left_gid as u32) << 16) | (right_gid as u32);
        if let Ok(idx) = self.kern_format0_pairs.binary_search_by_key(&key, |p| p.0) {
            return self.kern_format0_pairs[idx].1;
        }

        for kt in &self.kern_format2_tables {
            if let Some(v) = eval_kern_format2(raw, kt, left_gid, right_gid) {
                if v != 0 {
                    return v;
                }
            }
        }

        0
    }

    /// Queries GPOS LookupType 4 (Mark-to-Base) anchor attachment `(dx, dy)` in font design units
    /// placing `mark_gid` relative to `base_gid` (`base_anchor - mark_anchor`).
    pub fn query_mark_to_base_offset_funits(
        &self,
        base_gid: u16,
        mark_gid: u16,
    ) -> Option<(i16, i16)> {
        let raw = self.data.as_ref()?;
        for &sub in &self.gpos_mark_to_base {
            if let Some(delta) = eval_gpos_mark_attachment(raw, sub, base_gid, mark_gid) {
                return Some(delta);
            }
        }
        None
    }

    /// Queries GPOS LookupType 6 (Mark-to-Mark) anchor attachment `(dx, dy)` in font design units
    /// placing `mark_gid` relative to `prev_mark_gid`.
    pub fn query_mark_to_mark_offset_funits(
        &self,
        prev_mark_gid: u16,
        mark_gid: u16,
    ) -> Option<(i16, i16)> {
        let raw = self.data.as_ref()?;
        for &sub in &self.gpos_mark_to_mark {
            if let Some(delta) = eval_gpos_mark_attachment(raw, sub, prev_mark_gid, mark_gid) {
                return Some(delta);
            }
        }
        None
    }
}

fn read_gpos_anchor(raw: &[u8], anchor_off: usize) -> Option<(i16, i16)> {
    let fmt = rd_u16(raw, anchor_off)?;
    if !matches!(fmt, 1..=3) {
        return None;
    }
    let x = rd_i16(raw, anchor_off + 2)?;
    let y = rd_i16(raw, anchor_off + 4)?;
    Some((x, y))
}

fn eval_gpos_mark_attachment(
    raw: &[u8],
    sub: GposMarkToBaseSubtable,
    base_gid: u16,
    mark_gid: u16,
) -> Option<(i16, i16)> {
    let _ = sub.sub_off;
    let mark_idx = lookup_opentype_coverage(raw, sub.mark_cov_off, mark_gid)?;
    let base_idx = lookup_opentype_coverage(raw, sub.base_cov_off, base_gid)?;

    let mark_count = rd_u16(raw, sub.mark_array_off)? as usize;
    if mark_idx >= mark_count {
        return None;
    }
    let mark_rec = sub.mark_array_off + 2 + mark_idx * 4;
    let mark_class = rd_u16(raw, mark_rec)? as usize;
    let mark_anchor_rel = rd_u16(raw, mark_rec + 2)? as usize;
    if mark_class >= sub.class_count || mark_anchor_rel == 0 {
        return None;
    }
    let (mx, my) = read_gpos_anchor(raw, sub.mark_array_off + mark_anchor_rel)?;

    let base_count = rd_u16(raw, sub.base_array_off)? as usize;
    if base_idx >= base_count {
        return None;
    }
    let base_anchor_slot = sub.base_array_off + 2 + (base_idx * sub.class_count + mark_class) * 2;
    let base_anchor_rel = rd_u16(raw, base_anchor_slot)? as usize;
    if base_anchor_rel == 0 {
        return None;
    }
    let (bx, by) = read_gpos_anchor(raw, sub.base_array_off + base_anchor_rel)?;
    Some((bx.saturating_sub(mx), by.saturating_sub(my)))
}

/// Returns `true` if `ch` is a Unicode non-spacing combining diacritic / mark (Latin, Arabic,
/// Hebrew, Devanagari/Indic combining marks).
#[inline]
pub fn is_combining_mark(ch: char) -> bool {
    let cp = ch as u32;
    (0x0300..=0x036F).contains(&cp)
        || (0x0591..=0x05C7).contains(&cp)
        || (0x064B..=0x065F).contains(&cp)
        || cp == 0x0670
        || (0x06D6..=0x06ED).contains(&cp)
        || matches!(
            cp,
            0x0901..=0x0902 | 0x093C | 0x0941..=0x0948 | 0x094D | 0x0951..=0x0954
        )
}

fn eval_gpos_pair_subtable(
    raw: &[u8],
    sub: GposPairSubtable,
    left_gid: u16,
    right_gid: u16,
) -> Option<i16> {
    match sub {
        GposPairSubtable::Format1 {
            sub_off,
            cov_off,
            vf1,
            vf2,
            pair_set_count,
        } => {
            let cov_idx = lookup_opentype_coverage(raw, cov_off, left_gid)?;
            if cov_idx >= pair_set_count {
                return None;
            }
            let ps_rel = rd_u16(raw, sub_off + 10 + cov_idx * 2)? as usize;
            let ps_off = sub_off + ps_rel;
            let pv_count = rd_u16(raw, ps_off)? as usize;
            let vr1_bytes = count_value_record_u16s(vf1) * 2;
            let vr2_bytes = count_value_record_u16s(vf2) * 2;
            let stride = 2 + vr1_bytes + vr2_bytes;
            let arr_base = ps_off + 2;
            if arr_base.saturating_add(pv_count * stride) > raw.len() {
                return None;
            }
            let mut lo = 0usize;
            let mut hi = pv_count;
            while lo < hi {
                let mid = (lo + hi) / 2;
                let rec = arr_base + mid * stride;
                let second = rd_u16(raw, rec)?;
                if second == right_gid {
                    return Some(read_x_advance_from_value_record(raw, rec + 2, vf1));
                } else if second < right_gid {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            None
        }
        GposPairSubtable::Format2 {
            sub_off,
            cov_off,
            vf1,
            vf2,
            class_def1_off,
            class_def2_off,
            class1_count,
            class2_count,
        } => {
            let _ = lookup_opentype_coverage(raw, cov_off, left_gid)?;
            let c1 = lookup_opentype_class_def(raw, class_def1_off, left_gid) as usize;
            let c2 = lookup_opentype_class_def(raw, class_def2_off, right_gid) as usize;
            if c1 >= class1_count || c2 >= class2_count {
                return None;
            }
            let vr1_bytes = count_value_record_u16s(vf1) * 2;
            let vr2_bytes = count_value_record_u16s(vf2) * 2;
            let pair_bytes = vr1_bytes + vr2_bytes;
            let cell_off = sub_off + 16 + (c1 * class2_count + c2) * pair_bytes;
            if cell_off.saturating_add(vr1_bytes) > raw.len() {
                return None;
            }
            Some(read_x_advance_from_value_record(raw, cell_off, vf1))
        }
    }
}

fn eval_kern_format2(
    raw: &[u8],
    kt: &KernFormat2Table,
    left_gid: u16,
    right_gid: u16,
) -> Option<i16> {
    let l_first = rd_u16(raw, kt.left_class_off)?;
    let l_cnt = rd_u16(raw, kt.left_class_off + 2)? as usize;
    if left_gid < l_first || ((left_gid - l_first) as usize) >= l_cnt {
        return None;
    }
    let r_first = rd_u16(raw, kt.right_class_off)?;
    let r_cnt = rd_u16(raw, kt.right_class_off + 2)? as usize;
    if right_gid < r_first || ((right_gid - r_first) as usize) >= r_cnt {
        return None;
    }
    let row_byte_off = rd_u16(
        raw,
        kt.left_class_off + 4 + ((left_gid - l_first) as usize) * 2,
    )? as usize;
    let col_byte_off = rd_u16(
        raw,
        kt.right_class_off + 4 + ((right_gid - r_first) as usize) * 2,
    )? as usize;
    let _ = kt.row_width;
    let val_off = if kt.sub_off + row_byte_off >= kt.array_off {
        kt.sub_off + row_byte_off + col_byte_off
    } else {
        kt.array_off + row_byte_off + col_byte_off
    };
    rd_i16(raw, val_off)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_gpos_pairpos_format1_and_format2_resolve_x_advance() {
        let mut buf = vec![0u8; 160];
        buf[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
        buf[4..6].copy_from_slice(&10u16.to_be_bytes());
        buf[6..8].copy_from_slice(&14u16.to_be_bytes());
        buf[8..10].copy_from_slice(&30u16.to_be_bytes());
        buf[10..12].copy_from_slice(&0u16.to_be_bytes());

        buf[14..16].copy_from_slice(&1u16.to_be_bytes());
        buf[16..20].copy_from_slice(b"kern");
        buf[20..22].copy_from_slice(&8u16.to_be_bytes());
        buf[22..24].copy_from_slice(&0u16.to_be_bytes());
        buf[24..26].copy_from_slice(&1u16.to_be_bytes());
        buf[26..28].copy_from_slice(&0u16.to_be_bytes());

        buf[30..32].copy_from_slice(&1u16.to_be_bytes());
        buf[32..34].copy_from_slice(&4u16.to_be_bytes());
        buf[34..36].copy_from_slice(&2u16.to_be_bytes());
        buf[36..38].copy_from_slice(&0u16.to_be_bytes());
        buf[38..40].copy_from_slice(&1u16.to_be_bytes());
        buf[40..42].copy_from_slice(&8u16.to_be_bytes());

        let sub = 42usize;
        buf[sub..sub + 2].copy_from_slice(&1u16.to_be_bytes());
        buf[sub + 2..sub + 4].copy_from_slice(&12u16.to_be_bytes());
        buf[sub + 4..sub + 6].copy_from_slice(&0x0004u16.to_be_bytes());
        buf[sub + 6..sub + 8].copy_from_slice(&0u16.to_be_bytes());
        buf[sub + 8..sub + 10].copy_from_slice(&1u16.to_be_bytes());
        buf[sub + 10..sub + 12].copy_from_slice(&18u16.to_be_bytes());

        let cov = sub + 12;
        buf[cov..cov + 2].copy_from_slice(&1u16.to_be_bytes());
        buf[cov + 2..cov + 4].copy_from_slice(&1u16.to_be_bytes());
        buf[cov + 4..cov + 6].copy_from_slice(&36u16.to_be_bytes());

        let ps = sub + 18;
        buf[ps..ps + 2].copy_from_slice(&1u16.to_be_bytes());
        buf[ps + 2..ps + 4].copy_from_slice(&57u16.to_be_bytes());
        buf[ps + 4..ps + 6].copy_from_slice(&(-95i16).to_be_bytes());

        let eng = KerningEngine::parse(Arc::from(buf), None, Some((0, 120)));
        assert_eq!(eng.query_pair_kern_funits(36, 57), -95);
        assert_eq!(eng.query_pair_kern_funits(36, 58), 0);
    }
}
