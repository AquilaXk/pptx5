#![forbid(unsafe_code)]
//! Pure-Rust OpenType `GSUB` Table Parser (LookupType 1 Single Substitution Formats 1 & 2,
//! LookupType 4 Ligature Substitution Format 1, LookupType 7 Extension) for vertical writing
//! (`vert` / `vrt2`), standard ligatures (`liga` / `rlig`), and Arabic positional shaping
//! (`isol` / `init` / `medi` / `fina`), paired with Unicode Arabic contextual presentation-form
//! joining (`U+0621..=U+064A` -> `U+FE80..=U+FEFC`, including Lam-Alef ligatures) and CJK
//! vertical punctuation fallback.

use std::collections::HashMap;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArabicJoinForm {
    Isolated,
    Initial,
    Medial,
    Final,
}

#[derive(Debug, Clone, Default)]
pub struct GsubEngine {
    vert_single: HashMap<u16, u16>,
    isol_single: HashMap<u16, u16>,
    init_single: HashMap<u16, u16>,
    medi_single: HashMap<u16, u16>,
    fina_single: HashMap<u16, u16>,
    ligatures: HashMap<u16, Vec<(Vec<u16>, u16)>>,
}

impl GsubEngine {
    pub fn parse(raw: Arc<[u8]>, gsub_range: Option<(usize, usize)>) -> Self {
        let mut engine = Self::default();
        let (base, len) = match gsub_range {
            Some(r) if r.1 >= 10 && r.0.saturating_add(r.1) <= raw.len() => r,
            _ => return engine,
        };
        let end = base + len;
        let major = rd_u16(&raw, base).unwrap_or(0);
        if major != 1 {
            return engine;
        }
        let feat_off_rel = rd_u16(&raw, base + 6).unwrap_or(0) as usize;
        let lookup_off_rel = rd_u16(&raw, base + 8).unwrap_or(0) as usize;
        if feat_off_rel == 0 || lookup_off_rel == 0 {
            return engine;
        }
        let feat_list = base.saturating_add(feat_off_rel);
        let lookup_list = base.saturating_add(lookup_off_rel);
        if feat_list + 2 > end || lookup_list + 2 > end {
            return engine;
        }

        let feat_count = (rd_u16(&raw, feat_list).unwrap_or(0) as usize).min(2048);
        let lookup_count = (rd_u16(&raw, lookup_list).unwrap_or(0) as usize).min(4096);

        for fi in 0..feat_count {
            let rec = feat_list + 2 + fi * 6;
            if rec + 6 > end {
                break;
            }
            let tag = [raw[rec], raw[rec + 1], raw[rec + 2], raw[rec + 3]];
            let f_off = feat_list.saturating_add(rd_u16(&raw, rec + 4).unwrap_or(0) as usize);
            if f_off + 4 > end {
                continue;
            }
            let l_cnt = (rd_u16(&raw, f_off + 2).unwrap_or(0) as usize).min(256);
            for li in 0..l_cnt {
                let idx_pos = f_off + 4 + li * 2;
                if idx_pos + 2 > end {
                    break;
                }
                let l_idx = rd_u16(&raw, idx_pos).unwrap_or(u16::MAX) as usize;
                if l_idx >= lookup_count {
                    continue;
                }
                let l_off_pos = lookup_list + 2 + l_idx * 2;
                if l_off_pos + 2 > end {
                    continue;
                }
                let l_table =
                    lookup_list.saturating_add(rd_u16(&raw, l_off_pos).unwrap_or(0) as usize);
                engine.extract_lookup(&raw, l_table, end, &tag);
            }
        }

        engine
    }

    fn extract_lookup(&mut self, raw: &[u8], l_table: usize, end: usize, tag: &[u8; 4]) {
        if l_table + 6 > end {
            return;
        }
        let l_type = rd_u16(raw, l_table).unwrap_or(0);
        let sub_cnt = (rd_u16(raw, l_table + 4).unwrap_or(0) as usize).min(256);
        for si in 0..sub_cnt {
            let sub_pos = l_table + 6 + si * 2;
            if sub_pos + 2 > end {
                break;
            }
            let mut sub_off = l_table.saturating_add(rd_u16(raw, sub_pos).unwrap_or(0) as usize);
            let mut eff_type = l_type;
            if eff_type == 7 {
                if sub_off + 8 > end || rd_u16(raw, sub_off) != Some(1) {
                    continue;
                }
                eff_type = rd_u16(raw, sub_off + 2).unwrap_or(0);
                let ext_rel = rd_u32(raw, sub_off + 4).unwrap_or(0) as usize;
                sub_off = sub_off.saturating_add(ext_rel);
            }
            match eff_type {
                1 => {
                    let target = match tag {
                        b"vert" | b"vrt2" => Some(&mut self.vert_single),
                        b"isol" => Some(&mut self.isol_single),
                        b"init" => Some(&mut self.init_single),
                        b"medi" => Some(&mut self.medi_single),
                        b"fina" => Some(&mut self.fina_single),
                        _ => None,
                    };
                    if let Some(map) = target {
                        parse_single_subst(raw, sub_off, end, map);
                    }
                }
                4 if matches!(tag, b"liga" | b"rlig" | b"ccmp") => {
                    parse_ligature_subst(raw, sub_off, end, &mut self.ligatures);
                }
                _ => {}
            }
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.vert_single.is_empty()
            && self.isol_single.is_empty()
            && self.init_single.is_empty()
            && self.medi_single.is_empty()
            && self.fina_single.is_empty()
            && self.ligatures.is_empty()
    }

    #[inline]
    pub fn substitute_vertical(&self, gid: u16) -> Option<u16> {
        self.vert_single.get(&gid).copied()
    }

    #[inline]
    pub fn substitute_arabic(&self, gid: u16, form: ArabicJoinForm) -> Option<u16> {
        match form {
            ArabicJoinForm::Isolated => self.isol_single.get(&gid).copied(),
            ArabicJoinForm::Initial => self.init_single.get(&gid).copied(),
            ArabicJoinForm::Medial => self.medi_single.get(&gid).copied(),
            ArabicJoinForm::Final => self.fina_single.get(&gid).copied(),
        }
    }

    pub fn substitute_ligature(&self, gids: &[u16]) -> Option<(u16, usize)> {
        let first = *gids.first()?;
        let cands = self.ligatures.get(&first)?;
        for (rest, lig_gid) in cands {
            if gids.len() > rest.len() && &gids[1..1 + rest.len()] == rest.as_slice() {
                return Some((*lig_gid, 1 + rest.len()));
            }
        }
        None
    }
}

fn parse_coverage_glyphs(raw: &[u8], cov_off: usize, end: usize) -> Vec<u16> {
    let mut out = Vec::new();
    if cov_off + 4 > end {
        return out;
    }
    let fmt = rd_u16(raw, cov_off).unwrap_or(0);
    if fmt == 1 {
        let cnt = (rd_u16(raw, cov_off + 2).unwrap_or(0) as usize).min(16_384);
        for i in 0..cnt {
            let p = cov_off + 4 + i * 2;
            if p + 2 > end {
                break;
            }
            if let Some(g) = rd_u16(raw, p) {
                out.push(g);
            }
        }
    } else if fmt == 2 {
        let r_cnt = (rd_u16(raw, cov_off + 2).unwrap_or(0) as usize).min(4_096);
        for i in 0..r_cnt {
            let p = cov_off + 4 + i * 6;
            if p + 6 > end {
                break;
            }
            let start_g = rd_u16(raw, p).unwrap_or(0);
            let end_g = rd_u16(raw, p + 2).unwrap_or(0);
            if end_g >= start_g && (end_g - start_g) <= 8_192 {
                for g in start_g..=end_g {
                    out.push(g);
                    if out.len() >= 32_768 {
                        return out;
                    }
                }
            }
        }
    }
    out
}

fn parse_single_subst(raw: &[u8], sub_off: usize, end: usize, out: &mut HashMap<u16, u16>) {
    if sub_off + 6 > end {
        return;
    }
    let fmt = rd_u16(raw, sub_off).unwrap_or(0);
    let cov_rel = rd_u16(raw, sub_off + 2).unwrap_or(0) as usize;
    let cov = parse_coverage_glyphs(raw, sub_off.saturating_add(cov_rel), end);
    if fmt == 1 {
        let delta = rd_i16(raw, sub_off + 4).unwrap_or(0) as i32;
        for g in cov {
            let mapped = ((g as i32) + delta) & 0xFFFF;
            if mapped > 0 {
                out.entry(g).or_insert(mapped as u16);
            }
        }
    } else if fmt == 2 {
        let cnt = (rd_u16(raw, sub_off + 4).unwrap_or(0) as usize).min(cov.len());
        for (i, &g) in cov.iter().take(cnt).enumerate() {
            let p = sub_off + 6 + i * 2;
            if p + 2 > end {
                break;
            }
            if let Some(sub_g) = rd_u16(raw, p) {
                if sub_g > 0 {
                    out.entry(g).or_insert(sub_g);
                }
            }
        }
    }
}

fn parse_ligature_subst(
    raw: &[u8],
    sub_off: usize,
    end: usize,
    out: &mut HashMap<u16, Vec<(Vec<u16>, u16)>>,
) {
    if sub_off + 6 > end || rd_u16(raw, sub_off) != Some(1) {
        return;
    }
    let cov_rel = rd_u16(raw, sub_off + 2).unwrap_or(0) as usize;
    let cov = parse_coverage_glyphs(raw, sub_off.saturating_add(cov_rel), end);
    let set_cnt = (rd_u16(raw, sub_off + 4).unwrap_or(0) as usize).min(cov.len());
    for (i, &first_g) in cov.iter().take(set_cnt).enumerate() {
        let set_off_pos = sub_off + 6 + i * 2;
        if set_off_pos + 2 > end {
            break;
        }
        let set_off = sub_off.saturating_add(rd_u16(raw, set_off_pos).unwrap_or(0) as usize);
        if set_off + 2 > end {
            continue;
        }
        let lig_cnt = (rd_u16(raw, set_off).unwrap_or(0) as usize).min(64);
        let entry = out.entry(first_g).or_default();
        for li in 0..lig_cnt {
            let lig_pos = set_off + 2 + li * 2;
            if lig_pos + 2 > end {
                break;
            }
            let lig_off = set_off.saturating_add(rd_u16(raw, lig_pos).unwrap_or(0) as usize);
            if lig_off + 4 > end {
                continue;
            }
            let lig_gid = rd_u16(raw, lig_off).unwrap_or(0);
            let comp_cnt = (rd_u16(raw, lig_off + 2).unwrap_or(0) as usize).min(8);
            if lig_gid == 0 || comp_cnt < 2 {
                continue;
            }
            let mut rest = Vec::with_capacity(comp_cnt - 1);
            let mut ok = true;
            for ci in 0..(comp_cnt - 1) {
                let cp = lig_off + 4 + ci * 2;
                if let Some(cg) = rd_u16(raw, cp).filter(|_| cp + 2 <= end) {
                    rest.push(cg);
                } else {
                    ok = false;
                    break;
                }
            }
            if ok {
                entry.push((rest, lig_gid));
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum JoinType {
    NonJoining,
    RightJoining,
    DualJoining,
    Transparent,
}

fn arabic_join_type(ch: char) -> JoinType {
    let cp = ch as u32;
    if (0x064B..=0x065F).contains(&cp)
        || cp == 0x0670
        || (0x06D6..=0x06ED).contains(&cp)
        || cp == 0x200C
    {
        if cp == 0x200C {
            return JoinType::NonJoining;
        }
        return JoinType::Transparent;
    }
    if cp == 0x0640 || cp == 0x200D {
        return JoinType::DualJoining;
    }
    match ch {
        '\u{0622}' | '\u{0623}' | '\u{0624}' | '\u{0625}' | '\u{0627}' | '\u{0629}'
        | '\u{062F}' | '\u{0630}' | '\u{0631}' | '\u{0632}' | '\u{0648}' | '\u{0671}'
        | '\u{0698}' => JoinType::RightJoining,
        '\u{0626}' | '\u{0628}' | '\u{062A}' | '\u{062B}' | '\u{062C}' | '\u{062D}'
        | '\u{062E}' | '\u{0633}' | '\u{0634}' | '\u{0635}' | '\u{0636}' | '\u{0637}'
        | '\u{0638}' | '\u{0639}' | '\u{063A}' | '\u{0641}' | '\u{0642}' | '\u{0643}'
        | '\u{0644}' | '\u{0645}' | '\u{0646}' | '\u{0647}' | '\u{0649}' | '\u{064A}'
        | '\u{067E}' | '\u{0686}' | '\u{06A9}' | '\u{06AF}' | '\u{06CC}' => JoinType::DualJoining,
        _ => JoinType::NonJoining,
    }
}

fn arabic_presentation_char(ch: char, form: ArabicJoinForm) -> char {
    let row: Option<[char; 4]> = match ch {
        '\u{0621}' => Some(['\u{FE80}', '\u{FE80}', '\u{FE80}', '\u{FE80}']),
        '\u{0622}' => Some(['\u{FE81}', '\u{FE82}', '\u{FE81}', '\u{FE82}']),
        '\u{0623}' => Some(['\u{FE83}', '\u{FE84}', '\u{FE83}', '\u{FE84}']),
        '\u{0624}' => Some(['\u{FE85}', '\u{FE86}', '\u{FE85}', '\u{FE86}']),
        '\u{0625}' => Some(['\u{FE87}', '\u{FE88}', '\u{FE87}', '\u{FE88}']),
        '\u{0626}' => Some(['\u{FE89}', '\u{FE8A}', '\u{FE8B}', '\u{FE8C}']),
        '\u{0627}' => Some(['\u{FE8D}', '\u{FE8E}', '\u{FE8D}', '\u{FE8E}']),
        '\u{0628}' => Some(['\u{FE8F}', '\u{FE90}', '\u{FE91}', '\u{FE92}']),
        '\u{0629}' => Some(['\u{FE93}', '\u{FE94}', '\u{FE93}', '\u{FE94}']),
        '\u{062A}' => Some(['\u{FE95}', '\u{FE96}', '\u{FE97}', '\u{FE98}']),
        '\u{062B}' => Some(['\u{FE99}', '\u{FE9A}', '\u{FE9B}', '\u{FE9C}']),
        '\u{062C}' => Some(['\u{FE9D}', '\u{FE9E}', '\u{FE9F}', '\u{FEA0}']),
        '\u{062D}' => Some(['\u{FEA1}', '\u{FEA2}', '\u{FEA3}', '\u{FEA4}']),
        '\u{062E}' => Some(['\u{FEA5}', '\u{FEA6}', '\u{FEA7}', '\u{FEA8}']),
        '\u{062F}' => Some(['\u{FEA9}', '\u{FEAA}', '\u{FEA9}', '\u{FEAA}']),
        '\u{0630}' => Some(['\u{FEAB}', '\u{FEAC}', '\u{FEAB}', '\u{FEAC}']),
        '\u{0631}' => Some(['\u{FEAD}', '\u{FEAE}', '\u{FEAD}', '\u{FEAE}']),
        '\u{0632}' => Some(['\u{FEAF}', '\u{FEB0}', '\u{FEAF}', '\u{FEB0}']),
        '\u{0633}' => Some(['\u{FEB1}', '\u{FEB2}', '\u{FEB3}', '\u{FEB4}']),
        '\u{0634}' => Some(['\u{FEB5}', '\u{FEB6}', '\u{FEB7}', '\u{FEB8}']),
        '\u{0635}' => Some(['\u{FEB9}', '\u{FEBA}', '\u{FEBB}', '\u{FEBC}']),
        '\u{0636}' => Some(['\u{FEBD}', '\u{FEBE}', '\u{FEBF}', '\u{FEC0}']),
        '\u{0637}' => Some(['\u{FEC1}', '\u{FEC2}', '\u{FEC3}', '\u{FEC4}']),
        '\u{0638}' => Some(['\u{FEC5}', '\u{FEC6}', '\u{FEC7}', '\u{FEC8}']),
        '\u{0639}' => Some(['\u{FEC9}', '\u{FECA}', '\u{FECB}', '\u{FECC}']),
        '\u{063A}' => Some(['\u{FECD}', '\u{FECE}', '\u{FECF}', '\u{FED0}']),
        '\u{0641}' => Some(['\u{FED1}', '\u{FED2}', '\u{FED3}', '\u{FED4}']),
        '\u{0642}' => Some(['\u{FED5}', '\u{FED6}', '\u{FED7}', '\u{FED8}']),
        '\u{0643}' => Some(['\u{FED9}', '\u{FEDA}', '\u{FEDB}', '\u{FEDC}']),
        '\u{0644}' => Some(['\u{FEDD}', '\u{FEDE}', '\u{FEDF}', '\u{FEE0}']),
        '\u{0645}' => Some(['\u{FEE1}', '\u{FEE2}', '\u{FEE3}', '\u{FEE4}']),
        '\u{0646}' => Some(['\u{FEE5}', '\u{FEE6}', '\u{FEE7}', '\u{FEE8}']),
        '\u{0647}' => Some(['\u{FEE9}', '\u{FEEA}', '\u{FEEB}', '\u{FEEC}']),
        '\u{0648}' => Some(['\u{FEED}', '\u{FEEE}', '\u{FEED}', '\u{FEEE}']),
        '\u{0649}' => Some(['\u{FEEF}', '\u{FEF0}', '\u{FEEF}', '\u{FEF0}']),
        '\u{064A}' => Some(['\u{FEF1}', '\u{FEF2}', '\u{FEF3}', '\u{FEF4}']),
        '\u{067E}' => Some(['\u{FB56}', '\u{FB57}', '\u{FB58}', '\u{FB59}']),
        '\u{0686}' => Some(['\u{FB7A}', '\u{FB7B}', '\u{FB7C}', '\u{FB7D}']),
        '\u{0698}' => Some(['\u{FB8A}', '\u{FB8B}', '\u{FB8A}', '\u{FB8B}']),
        '\u{06A9}' => Some(['\u{FB8E}', '\u{FB8F}', '\u{FB90}', '\u{FB91}']),
        '\u{06AF}' => Some(['\u{FB92}', '\u{FB93}', '\u{FB94}', '\u{FB95}']),
        '\u{06CC}' => Some(['\u{FBFC}', '\u{FBFD}', '\u{FBFE}', '\u{FBFF}']),
        _ => None,
    };
    match row {
        Some([isol, fina, init, medi]) => match form {
            ArabicJoinForm::Isolated => isol,
            ArabicJoinForm::Final => fina,
            ArabicJoinForm::Initial => init,
            ArabicJoinForm::Medial => medi,
        },
        None => ch,
    }
}

#[inline]
pub fn has_arabic_joining_chars(s: &str) -> bool {
    s.chars().any(|c| {
        let cp = c as u32;
        (0x0621..=0x06CC).contains(&cp)
    })
}

/// Applies Unicode Arabic contextual joining (`isol`/`init`/`medi`/`fina`) and mandatory
/// Lam-Alef (`لا`, `لأ`, `لإ`, `لآ`) ligature substitution.
pub fn shape_arabic_contextual_chars(input: &str) -> Vec<(char, Option<ArabicJoinForm>)> {
    let chars: Vec<char> = input.chars().collect();
    if chars.is_empty() {
        return Vec::new();
    }
    let jtypes: Vec<JoinType> = chars.iter().copied().map(arabic_join_type).collect();
    let n = chars.len();
    let prev_joins_left = |idx: usize| -> bool {
        let mut k = idx;
        while k > 0 {
            k -= 1;
            match jtypes[k] {
                JoinType::Transparent => continue,
                JoinType::DualJoining => return true,
                JoinType::RightJoining | JoinType::NonJoining => return false,
            }
        }
        false
    };
    let next_joins_right = |idx: usize| -> bool {
        let mut k = idx + 1;
        while k < n {
            match jtypes[k] {
                JoinType::Transparent => {
                    k += 1;
                    continue;
                }
                JoinType::DualJoining | JoinType::RightJoining => return true,
                JoinType::NonJoining => return false,
            }
        }
        false
    };

    let mut out = Vec::with_capacity(n);
    let mut i = 0usize;
    while i < n {
        let ch = chars[i];
        // Mandatory Lam + Alef ligatures (ignoring transparent marks in lookahead only when adjacent)
        if ch == '\u{0644}' && i + 1 < n {
            let lam_alef = match chars[i + 1] {
                '\u{0622}' => Some(('\u{FEF5}', '\u{FEF6}')),
                '\u{0623}' => Some(('\u{FEF7}', '\u{FEF8}')),
                '\u{0625}' => Some(('\u{FEF9}', '\u{FEFA}')),
                '\u{0627}' => Some(('\u{FEFB}', '\u{FEFC}')),
                _ => None,
            };
            if let Some((isol_lig, fina_lig)) = lam_alef {
                let joins_prev = prev_joins_left(i);
                let form = if joins_prev {
                    ArabicJoinForm::Final
                } else {
                    ArabicJoinForm::Isolated
                };
                out.push((if joins_prev { fina_lig } else { isol_lig }, Some(form)));
                i += 2;
                continue;
            }
        }

        let jt = jtypes[i];
        if matches!(jt, JoinType::NonJoining | JoinType::Transparent) {
            out.push((ch, None));
            i += 1;
            continue;
        }
        let jp = prev_joins_left(i);
        let jn = jt == JoinType::DualJoining && next_joins_right(i);
        let form = match (jp, jn) {
            (false, false) => ArabicJoinForm::Isolated,
            (false, true) => ArabicJoinForm::Initial,
            (true, true) => ArabicJoinForm::Medial,
            (true, false) => ArabicJoinForm::Final,
        };
        out.push((arabic_presentation_char(ch, form), Some(form)));
        i += 1;
    }
    out
}

/// Maps horizontal CJK brackets/punctuation to Unicode vertical presentation forms (`U+FE10..=U+FE44`)
/// when `TextVerticalMode::EaVert` is active and the font lacks an explicit `GSUB` `vert`/`vrt2` table.
#[inline]
pub fn map_cjk_vertical_presentation_char(ch: char) -> Option<char> {
    match ch {
        '(' | '\u{FF08}' => Some('\u{FE35}'),
        ')' | '\u{FF09}' => Some('\u{FE36}'),
        '{' | '\u{FF5B}' => Some('\u{FE37}'),
        '}' | '\u{FF5D}' => Some('\u{FE38}'),
        '\u{3014}' => Some('\u{FE39}'),
        '\u{3015}' => Some('\u{FE3A}'),
        '\u{3010}' => Some('\u{FE3B}'),
        '\u{3011}' => Some('\u{FE3C}'),
        '\u{300A}' => Some('\u{FE3D}'),
        '\u{300B}' => Some('\u{FE3E}'),
        '\u{3008}' => Some('\u{FE3F}'),
        '\u{3009}' => Some('\u{FE40}'),
        '\u{300C}' => Some('\u{FE41}'),
        '\u{300D}' => Some('\u{FE42}'),
        '\u{300E}' => Some('\u{FE43}'),
        '\u{300F}' => Some('\u{FE44}'),
        '[' | '\u{FF3B}' => Some('\u{FE47}'),
        ']' | '\u{FF3D}' => Some('\u{FE48}'),
        '\u{2026}' => Some('\u{FE19}'),
        '\u{30FC}' | '\u{2014}' => Some('\u{FE31}'),
        _ => None,
    }
}
