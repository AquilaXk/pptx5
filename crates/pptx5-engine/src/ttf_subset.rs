#![forbid(unsafe_code)]
//! Pure-Rust TrueType (`glyf`/`loca`) SFNT Font Subsetter for ISO 32000-1 PDF `/FontFile2`
//! embedding (`pptx5-engine`).
//!
//! Builds a deterministic, minimal TrueType subset containing only `.notdef` (GID 0) plus the
//! transitive closure of used glyphs (including composite `glyf` components), with updated
//! `head`, `hhea`, `maxp`, `hmtx`, `loca`, `glyf`, `post` (v3.0), optional `OS/2`/`name`,
//! OpenType table checksums, `head.checkSumAdjustment`, PDF `/W` advance widths, and a
//! `/ToUnicode` CMap mapping each subset GID to its exact UTF-16BE Unicode scalar sequence.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

const MAX_COMPOSITE_DEPTH: usize = 16;
const MAX_SUBSET_GLYPHS: usize = 65_530;

// Composite glyph component flags (OpenType `glyf` specification)
const ARG_1_AND_2_ARE_WORDS: u16 = 0x0001;
const WE_HAVE_A_SCALE: u16 = 0x0008;
const MORE_COMPONENTS: u16 = 0x0020;
const WE_HAVE_AN_X_AND_Y_SCALE: u16 = 0x0040;
const WE_HAVE_A_TWO_BY_TWO: u16 = 0x0080;

#[inline]
fn rd_u16_be(buf: &[u8], off: usize) -> Option<u16> {
    let s = buf.get(off..off.checked_add(2)?)?;
    Some(u16::from_be_bytes([s[0], s[1]]))
}

#[inline]
fn rd_i16_be(buf: &[u8], off: usize) -> Option<i16> {
    let s = buf.get(off..off.checked_add(2)?)?;
    Some(i16::from_be_bytes([s[0], s[1]]))
}

#[inline]
fn rd_u32_be(buf: &[u8], off: usize) -> Option<u32> {
    let s = buf.get(off..off.checked_add(4)?)?;
    Some(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

/// Output of TrueType subsetting ready to embed as a PDF `/Type0` + `/CIDFontType2` + `/FontFile2`.
#[derive(Debug, Clone)]
pub(crate) struct SubsetTtfResult {
    pub ttf_bytes: Vec<u8>,
    pub orig_to_subset_gid: BTreeMap<u16, u16>,
    pub subset_widths_1000: Vec<u16>,
    pub bbox_1000: [i16; 4],
    pub ascent_1000: i16,
    pub descent_1000: i16,
    pub tounicode_cmap: Vec<u8>,
    pub subset_tag: String,
}

fn locate_sfnt_tables(raw: &[u8], face_index: usize) -> Option<BTreeMap<[u8; 4], (usize, usize)>> {
    if raw.len() < 12 {
        return None;
    }
    let dir_off = if &raw[0..4] == b"ttcf" {
        let num_fonts = rd_u32_be(raw, 8)? as usize;
        if face_index >= num_fonts {
            return None;
        }
        rd_u32_be(raw, 12 + face_index * 4)? as usize
    } else {
        if face_index != 0 {
            return None;
        }
        0
    };
    let sfnt_ver = rd_u32_be(raw, dir_off)?;
    if sfnt_ver != 0x0001_0000 && sfnt_ver != 0x7472_7565 {
        return None;
    }
    let num_tables = rd_u16_be(raw, dir_off + 4)? as usize;
    let base = dir_off.checked_add(12)?;
    if base.checked_add(num_tables.checked_mul(16)?)? > raw.len() {
        return None;
    }
    let mut map = BTreeMap::new();
    for i in 0..num_tables {
        let p = base + i * 16;
        let tag = [raw[p], raw[p + 1], raw[p + 2], raw[p + 3]];
        let off = rd_u32_be(raw, p + 8)? as usize;
        let len = rd_u32_be(raw, p + 12)? as usize;
        if off.checked_add(len)? <= raw.len() {
            map.insert(tag, (off, len));
        }
    }
    Some(map)
}

fn glyph_slice(
    raw: &[u8],
    loca: (usize, usize),
    glyf: (usize, usize),
    loca_long: bool,
    gid: u16,
    num_glyphs: u16,
) -> Option<&[u8]> {
    if gid >= num_glyphs {
        return None;
    }
    let idx = gid as usize;
    let (g0, g1) = if loca_long {
        let off = loca.0.checked_add(idx.checked_mul(4)?)?;
        if off.checked_add(8)? > loca.0 + loca.1 {
            return None;
        }
        (
            rd_u32_be(raw, off)? as usize,
            rd_u32_be(raw, off + 4)? as usize,
        )
    } else {
        let off = loca.0.checked_add(idx.checked_mul(2)?)?;
        if off.checked_add(4)? > loca.0 + loca.1 {
            return None;
        }
        (
            (rd_u16_be(raw, off)? as usize) * 2,
            (rd_u16_be(raw, off + 2)? as usize) * 2,
        )
    };
    if g1 < g0 || g1 > glyf.1 {
        return None;
    }
    raw.get(glyf.0 + g0..glyf.0 + g1)
}

#[allow(clippy::too_many_arguments)]
fn collect_composite_components(
    raw: &[u8],
    loca: (usize, usize),
    glyf: (usize, usize),
    loca_long: bool,
    num_glyphs: u16,
    gid: u16,
    used: &mut BTreeSet<u16>,
    depth: usize,
) {
    if depth > MAX_COMPOSITE_DEPTH || used.len() >= MAX_SUBSET_GLYPHS {
        return;
    }
    let Some(gdata) = glyph_slice(raw, loca, glyf, loca_long, gid, num_glyphs) else {
        return;
    };
    if gdata.len() < 10 {
        return;
    }
    let num_contours = rd_i16_be(gdata, 0).unwrap_or(0);
    if num_contours >= 0 {
        return;
    }
    let mut pos = 10usize;
    let mut guard = 0usize;
    while pos + 4 <= gdata.len() && guard < 256 {
        guard += 1;
        let flags = rd_u16_be(gdata, pos).unwrap_or(0);
        let comp_gid = rd_u16_be(gdata, pos + 2).unwrap_or(0);
        pos += 4;
        if comp_gid < num_glyphs && used.insert(comp_gid) {
            collect_composite_components(
                raw,
                loca,
                glyf,
                loca_long,
                num_glyphs,
                comp_gid,
                used,
                depth + 1,
            );
        }
        pos += if (flags & ARG_1_AND_2_ARE_WORDS) != 0 {
            4
        } else {
            2
        };
        if (flags & WE_HAVE_A_SCALE) != 0 {
            pos += 2;
        } else if (flags & WE_HAVE_AN_X_AND_Y_SCALE) != 0 {
            pos += 4;
        } else if (flags & WE_HAVE_A_TWO_BY_TWO) != 0 {
            pos += 8;
        }
        if (flags & MORE_COMPONENTS) == 0 {
            break;
        }
    }
}

fn rewrite_composite_gids(gdata: &mut [u8], mapping: &BTreeMap<u16, u16>) {
    if gdata.len() < 10 {
        return;
    }
    if rd_i16_be(gdata, 0).unwrap_or(0) >= 0 {
        return;
    }
    let mut pos = 10usize;
    let mut guard = 0usize;
    while pos + 4 <= gdata.len() && guard < 256 {
        guard += 1;
        let flags = rd_u16_be(gdata, pos).unwrap_or(0);
        let orig_gid = rd_u16_be(gdata, pos + 2).unwrap_or(0);
        let new_gid = mapping.get(&orig_gid).copied().unwrap_or(0);
        gdata[pos + 2..pos + 4].copy_from_slice(&new_gid.to_be_bytes());
        pos += 4;
        pos += if (flags & ARG_1_AND_2_ARE_WORDS) != 0 {
            4
        } else {
            2
        };
        if (flags & WE_HAVE_A_SCALE) != 0 {
            pos += 2;
        } else if (flags & WE_HAVE_AN_X_AND_Y_SCALE) != 0 {
            pos += 4;
        } else if (flags & WE_HAVE_A_TWO_BY_TWO) != 0 {
            pos += 8;
        }
        if (flags & MORE_COMPONENTS) == 0 {
            break;
        }
    }
}

fn sfnt_table_checksum(data: &[u8]) -> u32 {
    let mut sum = 0u32;
    let mut i = 0usize;
    while i < data.len() {
        let b0 = data[i];
        let b1 = data.get(i + 1).copied().unwrap_or(0);
        let b2 = data.get(i + 2).copied().unwrap_or(0);
        let b3 = data.get(i + 3).copied().unwrap_or(0);
        sum = sum.wrapping_add(u32::from_be_bytes([b0, b1, b2, b3]));
        i += 4;
    }
    sum
}

fn deterministic_subset_tag(used_gids: &BTreeSet<u16>, family_hint: &str) -> String {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for b in family_hint.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    for &g in used_gids {
        h ^= u64::from(g);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    let mut tag = String::with_capacity(6);
    for _ in 0..6 {
        let idx = (h % 26) as u8;
        tag.push((b'A' + idx) as char);
        h /= 26;
    }
    tag
}

fn build_subset_tounicode_cmap(subset_gid_to_char: &BTreeMap<u16, char>) -> Vec<u8> {
    let entries: Vec<(u16, char)> = subset_gid_to_char.iter().map(|(&g, &c)| (g, c)).collect();
    let mut s = String::with_capacity(512 + entries.len() * 24);
    s.push_str("/CIDInit /ProcSet findresource begin\n");
    s.push_str("12 dict begin\n");
    s.push_str("begincmap\n");
    s.push_str("/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n");
    s.push_str("/CMapName /Adobe-Identity-UCS def\n");
    s.push_str("/CMapType 2 def\n");
    s.push_str("1 begincodespacerange\n");
    s.push_str("<0000> <FFFF>\n");
    s.push_str("endcodespacerange\n");

    let mut offset = 0usize;
    while offset < entries.len() {
        let chunk_end = (offset + 100).min(entries.len());
        let _ = writeln!(s, "{} beginbfchar", chunk_end - offset);
        for &(gid, ch) in &entries[offset..chunk_end] {
            let mut u16_buf = [0u16; 2];
            let units = ch.encode_utf16(&mut u16_buf);
            let _ = write!(s, "<{:04X}> <", gid);
            for &u in units.iter() {
                let _ = write!(s, "{:04X}", u);
            }
            s.push_str(">\n");
        }
        s.push_str("endbfchar\n");
        offset = chunk_end;
    }
    s.push_str("endcmap\n");
    s.push_str("CMapName currentdict /CMap defineresource pop\n");
    s.push_str("end\n");
    s.push_str("end\n");
    s.into_bytes()
}

/// Builds a compact, standards-compliant TrueType subset from `raw` (`face_index`) containing
/// `.notdef` plus all glyphs in `used_orig_gids` (with `orig_gid_to_char` backing `/ToUnicode`).
pub(crate) fn build_truetype_subset(
    raw: &[u8],
    face_index: usize,
    family_hint: &str,
    orig_gid_to_char: &BTreeMap<u16, char>,
) -> Option<SubsetTtfResult> {
    let tables = locate_sfnt_tables(raw, face_index)?;
    let (head_off, head_len) = *tables.get(b"head")?;
    let (hhea_off, hhea_len) = *tables.get(b"hhea")?;
    let (maxp_off, maxp_len) = *tables.get(b"maxp")?;
    let (hmtx_off, hmtx_len) = *tables.get(b"hmtx")?;
    let loca = *tables.get(b"loca")?;
    let glyf = *tables.get(b"glyf")?;

    if head_len < 54 || hhea_len < 36 || maxp_len < 6 {
        return None;
    }

    let upem = rd_u16_be(raw, head_off + 18)?.max(64);
    let x_min = rd_i16_be(raw, head_off + 36)?;
    let y_min = rd_i16_be(raw, head_off + 38)?;
    let x_max = rd_i16_be(raw, head_off + 40)?;
    let y_max = rd_i16_be(raw, head_off + 42)?;
    let loca_long = rd_i16_be(raw, head_off + 50)? != 0;

    let ascender = rd_i16_be(raw, hhea_off + 4)?;
    let descender = rd_i16_be(raw, hhea_off + 6)?;
    let orig_num_h_metrics = rd_u16_be(raw, hhea_off + 34)?.max(1);
    let orig_num_glyphs = rd_u16_be(raw, maxp_off + 4)?;
    if orig_num_glyphs == 0 {
        return None;
    }

    // 1. Transitive closure of used GIDs (always include GID 0 = .notdef).
    let mut used = BTreeSet::new();
    used.insert(0u16);
    for &gid in orig_gid_to_char.keys() {
        if gid < orig_num_glyphs && used.len() < MAX_SUBSET_GLYPHS {
            used.insert(gid);
        }
    }
    let seeds: Vec<u16> = used.iter().copied().collect();
    for gid in seeds {
        collect_composite_components(
            raw,
            loca,
            glyf,
            loca_long,
            orig_num_glyphs,
            gid,
            &mut used,
            0,
        );
    }

    let subset_count = used.len();
    if subset_count == 0 || subset_count > MAX_SUBSET_GLYPHS {
        return None;
    }

    let mut orig_to_subset_gid = BTreeMap::new();
    let mut subset_to_orig: Vec<u16> = Vec::with_capacity(subset_count);
    for (new_idx, &orig_gid) in used.iter().enumerate() {
        orig_to_subset_gid.insert(orig_gid, new_idx as u16);
        subset_to_orig.push(orig_gid);
    }

    // 2. Build subset `glyf`, long `loca`, and `hmtx`.
    let mut new_glyf = Vec::new();
    let mut new_loca = Vec::with_capacity((subset_count + 1) * 4);
    let mut new_hmtx = Vec::with_capacity(subset_count * 4);
    let mut subset_widths_1000 = Vec::with_capacity(subset_count);

    let scale_1000 = |v: i32| -> i16 {
        (((v as i64) * 1000) / (upem as i64)).clamp(i16::MIN as i64, i16::MAX as i64) as i16
    };

    for &orig_gid in &subset_to_orig {
        let cur_off = new_glyf.len() as u32;
        new_loca.extend_from_slice(&cur_off.to_be_bytes());
        if let Some(gslice) = glyph_slice(raw, loca, glyf, loca_long, orig_gid, orig_num_glyphs) {
            if !gslice.is_empty() {
                let mut gcopy = gslice.to_vec();
                rewrite_composite_gids(&mut gcopy, &orig_to_subset_gid);
                new_glyf.extend_from_slice(&gcopy);
                while (new_glyf.len() & 3) != 0 {
                    new_glyf.push(0);
                }
            }
        }

        // Read horizontal metric from original `hmtx`.
        let (adv, lsb) = if orig_gid < orig_num_h_metrics {
            let p = hmtx_off + (orig_gid as usize) * 4;
            if p + 4 <= hmtx_off + hmtx_len {
                (
                    rd_u16_be(raw, p).unwrap_or(upem / 2),
                    rd_i16_be(raw, p + 2).unwrap_or(0),
                )
            } else {
                (upem / 2, 0)
            }
        } else {
            let last_p = hmtx_off + ((orig_num_h_metrics as usize) - 1) * 4;
            let adv = rd_u16_be(raw, last_p).unwrap_or(upem / 2);
            let lsb_p = hmtx_off
                + (orig_num_h_metrics as usize) * 4
                + ((orig_gid - orig_num_h_metrics) as usize) * 2;
            let lsb = if lsb_p + 2 <= hmtx_off + hmtx_len {
                rd_i16_be(raw, lsb_p).unwrap_or(0)
            } else {
                0
            };
            (adv, lsb)
        };
        new_hmtx.extend_from_slice(&adv.to_be_bytes());
        new_hmtx.extend_from_slice(&lsb.to_be_bytes());
        let w1000 =
            ((((adv as u64) * 1000) + (upem as u64) / 2) / (upem as u64)).min(65_535) as u16;
        subset_widths_1000.push(w1000);
    }
    // Ensure non-empty glyf (some PDF parsers dislike a zero-length glyf table).
    if new_glyf.is_empty() {
        new_glyf.extend_from_slice(&[0u8; 4]);
    }
    let final_off = new_glyf.len() as u32;
    new_loca.extend_from_slice(&final_off.to_be_bytes());

    // 3. Patch `head`, `hhea`, `maxp`, minimal `post` v3.0, and preserve optional hinting/OS2/name.
    let mut new_head = raw[head_off..head_off + head_len].to_vec();
    new_head[8..12].copy_from_slice(&0u32.to_be_bytes()); // checkSumAdjustment zeroed before hashing
    new_head[50..52].copy_from_slice(&1i16.to_be_bytes()); // indexToLocFormat = 1 (long offsets)

    let mut new_hhea = raw[hhea_off..hhea_off + hhea_len].to_vec();
    new_hhea[34..36].copy_from_slice(&(subset_count as u16).to_be_bytes());

    let mut new_maxp = raw[maxp_off..maxp_off + maxp_len].to_vec();
    new_maxp[4..6].copy_from_slice(&(subset_count as u16).to_be_bytes());

    // Minimal `post` table version 3.0 (32 bytes, zero glyph name payload).
    let mut new_post = vec![0u8; 32];
    new_post[0..4].copy_from_slice(&0x0003_0000u32.to_be_bytes());

    let mut out_tables: BTreeMap<[u8; 4], Vec<u8>> = BTreeMap::new();
    out_tables.insert(*b"glyf", new_glyf);
    out_tables.insert(*b"head", new_head);
    out_tables.insert(*b"hhea", new_hhea);
    out_tables.insert(*b"hmtx", new_hmtx);
    out_tables.insert(*b"loca", new_loca);
    out_tables.insert(*b"maxp", new_maxp);
    out_tables.insert(*b"post", new_post);
    for tag in [b"OS/2", b"cvt ", b"fpgm", b"name", b"prep"] {
        if let Some(&(off, len)) = tables.get(tag) {
            if len > 0 && off + len <= raw.len() {
                out_tables.insert(*tag, raw[off..off + len].to_vec());
            }
        }
    }

    // 4. Serialize SFNT offset table + directory + 4-byte aligned table payloads.
    let num_t = out_tables.len() as u16;
    let mut entry_sel = 0u16;
    let mut max_pow2 = 1u16;
    while (max_pow2 << 1) <= num_t {
        max_pow2 <<= 1;
        entry_sel += 1;
    }
    let search_range = max_pow2 * 16;
    let range_shift = num_t * 16 - search_range;

    let mut sfnt = Vec::new();
    sfnt.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    sfnt.extend_from_slice(&num_t.to_be_bytes());
    sfnt.extend_from_slice(&search_range.to_be_bytes());
    sfnt.extend_from_slice(&entry_sel.to_be_bytes());
    sfnt.extend_from_slice(&range_shift.to_be_bytes());

    let dir_len = 12 + (num_t as usize) * 16;
    let mut cur_offset = dir_len;
    let mut head_file_offset = 0usize;

    for (&tag, data) in &out_tables {
        let csum = sfnt_table_checksum(data);
        if &tag == b"head" {
            head_file_offset = cur_offset;
        }
        sfnt.extend_from_slice(&tag);
        sfnt.extend_from_slice(&csum.to_be_bytes());
        sfnt.extend_from_slice(&(cur_offset as u32).to_be_bytes());
        sfnt.extend_from_slice(&(data.len() as u32).to_be_bytes());
        cur_offset += (data.len() + 3) & !3;
    }

    for data in out_tables.values() {
        sfnt.extend_from_slice(data);
        while (sfnt.len() & 3) != 0 {
            sfnt.push(0);
        }
    }

    // Finalize head.checkSumAdjustment = 0xB1B0AFBA - whole-font checksum.
    let whole_sum = sfnt_table_checksum(&sfnt);
    let adj = 0xB1B0_AFBAu32.wrapping_sub(whole_sum);
    if head_file_offset + 12 <= sfnt.len() {
        sfnt[head_file_offset + 8..head_file_offset + 12].copy_from_slice(&adj.to_be_bytes());
    }

    let mut subset_gid_to_char = BTreeMap::new();
    for (&orig_gid, &ch) in orig_gid_to_char {
        if let Some(&sub_gid) = orig_to_subset_gid.get(&orig_gid) {
            subset_gid_to_char.insert(sub_gid, ch);
        }
    }
    let tounicode_cmap = build_subset_tounicode_cmap(&subset_gid_to_char);
    let subset_tag = deterministic_subset_tag(&used, family_hint);

    Some(SubsetTtfResult {
        ttf_bytes: sfnt,
        orig_to_subset_gid,
        subset_widths_1000,
        bbox_1000: [
            scale_1000(i32::from(x_min)),
            scale_1000(i32::from(y_min)),
            scale_1000(i32::from(x_max)),
            scale_1000(i32::from(y_max)),
        ],
        ascent_1000: scale_1000(i32::from(ascender)),
        descent_1000: scale_1000(i32::from(descender)),
        tounicode_cmap,
        subset_tag,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pptx5_layout::SfntFont;
    use std::path::PathBuf;
    use std::sync::Arc;

    #[test]
    fn subset_bundled_carlito_reparses_cleanly_and_shrinks_dramatically() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/fonts/Carlito-Regular.ttf");
        let raw = std::fs::read(&path).expect("Carlito-Regular.ttf");
        let arc: Arc<[u8]> = Arc::from(raw.clone().into_boxed_slice());
        let font = SfntFont::parse(arc, 0).expect("parse sfnt");
        let mut map = BTreeMap::new();
        for ch in "Hello PDF 123".chars() {
            let gid = font.map_char(ch);
            assert_ne!(gid, 0);
            map.insert(gid, ch);
        }
        let sub = build_truetype_subset(&raw, 0, "Carlito", &map).expect("subset");
        assert!(
            sub.ttf_bytes.len() < raw.len() / 5,
            "subset ({}) should be much smaller than full font ({})",
            sub.ttf_bytes.len(),
            raw.len()
        );
        assert_eq!(sub.subset_tag.len(), 6);
        let cmap_str = String::from_utf8(sub.tounicode_cmap).expect("utf8 cmap");
        assert!(cmap_str.contains("beginbfchar"));
        assert!(cmap_str.contains("<0048>")); // 'H'
    }
}
