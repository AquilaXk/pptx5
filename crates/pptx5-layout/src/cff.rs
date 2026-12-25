//! Pure-Rust OpenType Compact Font Format (`CFF ` v1.0) INDEX, Top DICT,
//! CID-keyed FDArray/FDSelect, Local/Global Subr, and Type 2 CharString
//! Cubic Bezier Outline Decoder.

use pptx5_geom::SubpathBuilder;

#[derive(Debug, Clone, Copy)]
struct CffIndex {
    count: usize,
    off_size: u8,
    offsets_pos: usize,
    data_base: usize,
    next_pos: usize,
}

impl CffIndex {
    fn parse(cff: &[u8], pos: usize) -> Option<Self> {
        let b = cff.get(pos..pos + 2)?;
        let count = u16::from_be_bytes([b[0], b[1]]) as usize;
        if count == 0 {
            return Some(Self {
                count: 0,
                off_size: 1,
                offsets_pos: pos + 2,
                data_base: pos + 2,
                next_pos: pos + 2,
            });
        }
        let off_size = *cff.get(pos + 2)?;
        if !(1..=4).contains(&off_size) {
            return None;
        }
        let offsets_pos = pos + 3;
        let offsets_bytes = (count + 1).checked_mul(off_size as usize)?;
        let data_base_1 = offsets_pos.checked_add(offsets_bytes)?;
        if data_base_1 > cff.len() {
            return None;
        }
        let last_off = read_off(cff, offsets_pos + count * (off_size as usize), off_size)?;
        if last_off < 1 {
            return None;
        }
        let next_pos = data_base_1.checked_add(last_off - 1)?;
        if next_pos > cff.len() {
            return None;
        }
        Some(Self {
            count,
            off_size,
            offsets_pos,
            data_base: data_base_1 - 1,
            next_pos,
        })
    }

    #[inline]
    fn get<'a>(&self, cff: &'a [u8], idx: usize) -> Option<&'a [u8]> {
        if idx >= self.count {
            return None;
        }
        let step = self.off_size as usize;
        let o0 = read_off(cff, self.offsets_pos + idx * step, self.off_size)?;
        let o1 = read_off(cff, self.offsets_pos + (idx + 1) * step, self.off_size)?;
        if o1 < o0 || o0 < 1 {
            return None;
        }
        cff.get((self.data_base + o0)..(self.data_base + o1))
    }
}

#[inline]
fn read_off(buf: &[u8], pos: usize, off_size: u8) -> Option<usize> {
    let s = buf.get(pos..pos + (off_size as usize))?;
    let mut v: usize = 0;
    for &byte in s {
        v = (v << 8) | (byte as usize);
    }
    Some(v)
}

#[inline]
fn subr_bias(count: usize) -> i32 {
    if count < 1240 {
        107
    } else if count < 33900 {
        1131
    } else {
        32768
    }
}

#[derive(Debug, Clone)]
pub struct CffTableMeta {
    cff_offset: usize,
    cff_len: usize,
    gsubrs: CffIndex,
    charstrings: CffIndex,
    fd_select_off: Option<usize>,
    fd_subrs: Vec<Option<CffIndex>>,
    top_local_subrs: Option<CffIndex>,
}

impl CffTableMeta {
    pub fn parse(font_data: &[u8], cff_offset: usize, cff_len: usize) -> Option<Self> {
        let cff = font_data.get(cff_offset..cff_offset.checked_add(cff_len)?)?;
        if cff.len() < 8 || cff[0] != 1 {
            return None;
        }
        let hdr_size = cff[2] as usize;
        if hdr_size < 4 || hdr_size > cff.len() {
            return None;
        }
        let name_idx = CffIndex::parse(cff, hdr_size)?;
        let top_dict_idx = CffIndex::parse(cff, name_idx.next_pos)?;
        let str_idx = CffIndex::parse(cff, top_dict_idx.next_pos)?;
        let gsubrs = CffIndex::parse(cff, str_idx.next_pos)?;

        let top_dict = top_dict_idx.get(cff, 0)?;
        let top_info = parse_dict_offsets(top_dict);
        let cs_off = top_info.charstrings_off?;
        let charstrings = CffIndex::parse(cff, cs_off)?;

        let top_local_subrs = top_info
            .private_size_off
            .and_then(|(psz, poff)| parse_private_subrs(cff, poff, psz));

        let mut fd_subrs = Vec::new();
        if let Some(fda_off) = top_info.fd_array_off {
            if let Some(fda_idx) = CffIndex::parse(cff, fda_off) {
                fd_subrs.reserve(fda_idx.count);
                for i in 0..fda_idx.count {
                    let sub_opt = fda_idx.get(cff, i).and_then(|fd_bytes| {
                        let fd_info = parse_dict_offsets(fd_bytes);
                        fd_info
                            .private_size_off
                            .and_then(|(psz, poff)| parse_private_subrs(cff, poff, psz))
                    });
                    fd_subrs.push(sub_opt);
                }
            }
        }

        Some(Self {
            cff_offset,
            cff_len,
            gsubrs,
            charstrings,
            fd_select_off: top_info.fd_select_off,
            fd_subrs,
            top_local_subrs,
        })
    }

    fn local_subrs_for_glyph(&self, cff: &[u8], glyph_id: u16) -> Option<CffIndex> {
        if !self.fd_subrs.is_empty() {
            if let Some(fds_off) = self.fd_select_off {
                if let Some(fd_idx) = lookup_fd_select(cff, fds_off, glyph_id) {
                    if let Some(&sub) = self.fd_subrs.get(fd_idx) {
                        return sub;
                    }
                }
            }
        }
        self.top_local_subrs
    }

    pub fn emit_glyph(
        &self,
        font_data: &[u8],
        glyph_id: u16,
        inv_upem: f64,
        builder: &mut SubpathBuilder<'_>,
    ) {
        let cff = match font_data.get(self.cff_offset..(self.cff_offset + self.cff_len)) {
            Some(s) => s,
            None => return,
        };
        let cs = match self.charstrings.get(cff, glyph_id as usize) {
            Some(s) => s,
            None => return,
        };
        let local_subrs = self.local_subrs_for_glyph(cff, glyph_id);
        let mut vm = Type2Vm {
            cff,
            gsubrs: self.gsubrs,
            local_subrs,
            inv_upem,
            stack: Vec::with_capacity(48),
            num_stems: 0,
            cleared_width: false,
            open_contour: false,
            pen_x: 0.0,
            pen_y: 0.0,
            ops_budget: 8192,
        };
        vm.exec(cs, 0, builder);
        if vm.open_contour {
            builder.close();
        }
    }
}

#[derive(Default)]
struct DictOffsets {
    charstrings_off: Option<usize>,
    private_size_off: Option<(usize, usize)>,
    fd_array_off: Option<usize>,
    fd_select_off: Option<usize>,
    subrs_rel_off: Option<usize>,
}

fn parse_private_subrs(cff: &[u8], priv_off: usize, priv_size: usize) -> Option<CffIndex> {
    let priv_slice = cff.get(priv_off..priv_off.checked_add(priv_size)?)?;
    let info = parse_dict_offsets(priv_slice);
    let rel = info.subrs_rel_off?;
    CffIndex::parse(cff, priv_off.checked_add(rel)?)
}

fn parse_dict_offsets(dict: &[u8]) -> DictOffsets {
    let mut out = DictOffsets::default();
    let mut args: Vec<i32> = Vec::with_capacity(16);
    let mut pos = 0usize;

    while pos < dict.len() {
        let b0 = dict[pos];
        if b0 <= 21 {
            let op = if b0 == 12 {
                pos += 1;
                if pos >= dict.len() {
                    break;
                }
                1200 + (dict[pos] as u16)
            } else {
                b0 as u16
            };
            pos += 1;

            match op {
                17 => {
                    if let Some(&v) = args.last() {
                        if v >= 0 {
                            out.charstrings_off = Some(v as usize);
                        }
                    }
                }
                18 => {
                    if args.len() >= 2 {
                        let sz = args[args.len() - 2];
                        let off = args[args.len() - 1];
                        if sz >= 0 && off >= 0 {
                            out.private_size_off = Some((sz as usize, off as usize));
                        }
                    }
                }
                19 => {
                    if let Some(&v) = args.last() {
                        if v >= 0 {
                            out.subrs_rel_off = Some(v as usize);
                        }
                    }
                }
                1236 => {
                    if let Some(&v) = args.last() {
                        if v >= 0 {
                            out.fd_array_off = Some(v as usize);
                        }
                    }
                }
                1237 => {
                    if let Some(&v) = args.last() {
                        if v >= 0 {
                            out.fd_select_off = Some(v as usize);
                        }
                    }
                }
                _ => {}
            }
            args.clear();
        } else if b0 == 28 {
            if pos + 3 > dict.len() {
                break;
            }
            let v = i16::from_be_bytes([dict[pos + 1], dict[pos + 2]]) as i32;
            args.push(v);
            pos += 3;
        } else if b0 == 29 {
            if pos + 5 > dict.len() {
                break;
            }
            let v =
                i32::from_be_bytes([dict[pos + 1], dict[pos + 2], dict[pos + 3], dict[pos + 4]]);
            args.push(v);
            pos += 5;
        } else if b0 == 30 {
            pos += 1;
            while pos < dict.len() {
                let nib = dict[pos];
                pos += 1;
                if (nib >> 4) == 0x0F || (nib & 0x0F) == 0x0F {
                    break;
                }
            }
            args.push(0);
        } else if (32..=246).contains(&b0) {
            args.push((b0 as i32) - 139);
            pos += 1;
        } else if (247..=250).contains(&b0) {
            if pos + 2 > dict.len() {
                break;
            }
            let v = ((b0 as i32) - 247) * 256 + (dict[pos + 1] as i32) + 108;
            args.push(v);
            pos += 2;
        } else if (251..=254).contains(&b0) {
            if pos + 2 > dict.len() {
                break;
            }
            let v = -((b0 as i32) - 251) * 256 - (dict[pos + 1] as i32) - 108;
            args.push(v);
            pos += 2;
        } else {
            pos += 1;
        }
    }
    out
}

fn lookup_fd_select(cff: &[u8], off: usize, gid: u16) -> Option<usize> {
    let fmt = *cff.get(off)?;
    if fmt == 0 {
        cff.get(off + 1 + (gid as usize)).map(|&b| b as usize)
    } else if fmt == 3 {
        let nr_b = cff.get(off + 1..off + 3)?;
        let n_ranges = u16::from_be_bytes([nr_b[0], nr_b[1]]) as usize;
        let base = off + 3;
        if base + n_ranges * 3 + 2 > cff.len() {
            return None;
        }
        let mut lo = 0usize;
        let mut hi = n_ranges;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let r_pos = base + mid * 3;
            let first = u16::from_be_bytes([cff[r_pos], cff[r_pos + 1]]);
            let next_pos = base + (mid + 1) * 3;
            let sentinel = u16::from_be_bytes([cff[next_pos], cff[next_pos + 1]]);
            if gid < first {
                hi = mid;
            } else if gid >= sentinel {
                lo = mid + 1;
            } else {
                return Some(cff[r_pos + 2] as usize);
            }
        }
        None
    } else {
        None
    }
}

struct Type2Vm<'a> {
    cff: &'a [u8],
    gsubrs: CffIndex,
    local_subrs: Option<CffIndex>,
    inv_upem: f64,
    stack: Vec<f64>,
    num_stems: usize,
    cleared_width: bool,
    open_contour: bool,
    pen_x: f64,
    pen_y: f64,
    ops_budget: usize,
}

impl<'a> Type2Vm<'a> {
    #[inline]
    fn move_rel(&mut self, dx: f64, dy: f64, b: &mut SubpathBuilder<'_>) {
        if self.open_contour {
            b.close();
        }
        self.pen_x += dx;
        self.pen_y += dy;
        b.move_to(self.pen_x * self.inv_upem, -self.pen_y * self.inv_upem);
        self.open_contour = true;
    }

    #[inline]
    fn line_rel(&mut self, dx: f64, dy: f64, b: &mut SubpathBuilder<'_>) {
        self.pen_x += dx;
        self.pen_y += dy;
        b.line_to(self.pen_x * self.inv_upem, -self.pen_y * self.inv_upem);
    }

    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn curve_rel(
        &mut self,
        dx1: f64,
        dy1: f64,
        dx2: f64,
        dy2: f64,
        dx3: f64,
        dy3: f64,
        b: &mut SubpathBuilder<'_>,
    ) {
        let x1 = self.pen_x + dx1;
        let y1 = self.pen_y + dy1;
        let x2 = x1 + dx2;
        let y2 = y1 + dy2;
        let x3 = x2 + dx3;
        let y3 = y2 + dy3;
        self.pen_x = x3;
        self.pen_y = y3;
        b.cubic_to(
            x1 * self.inv_upem,
            -y1 * self.inv_upem,
            x2 * self.inv_upem,
            -y2 * self.inv_upem,
            x3 * self.inv_upem,
            -y3 * self.inv_upem,
        );
    }

    fn clear_optional_width(&mut self, expected_even_mod: bool) {
        if !self.cleared_width {
            self.cleared_width = true;
            if expected_even_mod && (self.stack.len() & 1) == 1 {
                self.stack.remove(0);
            }
        }
    }

    fn exec(&mut self, code: &'a [u8], depth: u8, b: &mut SubpathBuilder<'_>) -> bool {
        if depth > 16 {
            return true;
        }
        let mut pos = 0usize;
        while pos < code.len() && self.ops_budget > 0 {
            self.ops_budget -= 1;
            let b0 = code[pos];
            pos += 1;

            if b0 == 28 {
                if pos + 2 > code.len() {
                    break;
                }
                let v = i16::from_be_bytes([code[pos], code[pos + 1]]) as f64;
                self.stack.push(v);
                pos += 2;
            } else if b0 == 255 {
                if pos + 4 > code.len() {
                    break;
                }
                let raw =
                    i32::from_be_bytes([code[pos], code[pos + 1], code[pos + 2], code[pos + 3]]);
                self.stack.push((raw as f64) / 65536.0);
                pos += 4;
            } else if (32..=246).contains(&b0) {
                self.stack.push(((b0 as i32) - 139) as f64);
            } else if (247..=250).contains(&b0) {
                if pos >= code.len() {
                    break;
                }
                let v = ((b0 as i32) - 247) * 256 + (code[pos] as i32) + 108;
                self.stack.push(v as f64);
                pos += 1;
            } else if (251..=254).contains(&b0) {
                if pos >= code.len() {
                    break;
                }
                let v = -((b0 as i32) - 251) * 256 - (code[pos] as i32) - 108;
                self.stack.push(v as f64);
                pos += 1;
            } else {
                match b0 {
                    1 | 3 | 18 | 23 => {
                        self.clear_optional_width(true);
                        self.num_stems += self.stack.len() / 2;
                        self.stack.clear();
                    }
                    19 | 20 => {
                        self.clear_optional_width(true);
                        self.num_stems += self.stack.len() / 2;
                        self.stack.clear();
                        let mask_bytes = self.num_stems.div_ceil(8);
                        if pos + mask_bytes > code.len() {
                            break;
                        }
                        pos += mask_bytes;
                    }
                    21 => {
                        if !self.cleared_width {
                            self.cleared_width = true;
                            if self.stack.len() > 2 {
                                self.stack.remove(0);
                            }
                        }
                        if self.stack.len() >= 2 {
                            let dx = self.stack[0];
                            let dy = self.stack[1];
                            self.move_rel(dx, dy, b);
                        }
                        self.stack.clear();
                    }
                    22 => {
                        if !self.cleared_width {
                            self.cleared_width = true;
                            if self.stack.len() > 1 {
                                self.stack.remove(0);
                            }
                        }
                        if let Some(&dx) = self.stack.first() {
                            self.move_rel(dx, 0.0, b);
                        }
                        self.stack.clear();
                    }
                    4 => {
                        if !self.cleared_width {
                            self.cleared_width = true;
                            if self.stack.len() > 1 {
                                self.stack.remove(0);
                            }
                        }
                        if let Some(&dy) = self.stack.first() {
                            self.move_rel(0.0, dy, b);
                        }
                        self.stack.clear();
                    }
                    5 => {
                        let mut i = 0;
                        while i + 1 < self.stack.len() {
                            let dx = self.stack[i];
                            let dy = self.stack[i + 1];
                            self.line_rel(dx, dy, b);
                            i += 2;
                        }
                        self.stack.clear();
                    }
                    6 | 7 => {
                        let mut horiz = b0 == 6;
                        for idx in 0..self.stack.len() {
                            let v = self.stack[idx];
                            if horiz {
                                self.line_rel(v, 0.0, b);
                            } else {
                                self.line_rel(0.0, v, b);
                            }
                            horiz = !horiz;
                        }
                        self.stack.clear();
                    }
                    8 => {
                        let mut i = 0;
                        while i + 5 < self.stack.len() {
                            let (a0, a1, a2, a3, a4, a5) = (
                                self.stack[i],
                                self.stack[i + 1],
                                self.stack[i + 2],
                                self.stack[i + 3],
                                self.stack[i + 4],
                                self.stack[i + 5],
                            );
                            self.curve_rel(a0, a1, a2, a3, a4, a5, b);
                            i += 6;
                        }
                        self.stack.clear();
                    }
                    24 => {
                        let n = self.stack.len();
                        let mut i = 0;
                        while i + 7 < n {
                            let (a0, a1, a2, a3, a4, a5) = (
                                self.stack[i],
                                self.stack[i + 1],
                                self.stack[i + 2],
                                self.stack[i + 3],
                                self.stack[i + 4],
                                self.stack[i + 5],
                            );
                            self.curve_rel(a0, a1, a2, a3, a4, a5, b);
                            i += 6;
                        }
                        if i + 1 < n {
                            let dx = self.stack[i];
                            let dy = self.stack[i + 1];
                            self.line_rel(dx, dy, b);
                        }
                        self.stack.clear();
                    }
                    25 => {
                        let n = self.stack.len();
                        let mut i = 0;
                        while i + 7 < n {
                            let dx = self.stack[i];
                            let dy = self.stack[i + 1];
                            self.line_rel(dx, dy, b);
                            i += 2;
                        }
                        if i + 5 < n {
                            let (a0, a1, a2, a3, a4, a5) = (
                                self.stack[i],
                                self.stack[i + 1],
                                self.stack[i + 2],
                                self.stack[i + 3],
                                self.stack[i + 4],
                                self.stack[i + 5],
                            );
                            self.curve_rel(a0, a1, a2, a3, a4, a5, b);
                        }
                        self.stack.clear();
                    }
                    26 => {
                        let mut i = 0;
                        let mut dx1_first = 0.0;
                        if (self.stack.len() & 1) == 1 {
                            dx1_first = self.stack[0];
                            i = 1;
                        }
                        let mut first = true;
                        while i + 3 < self.stack.len() {
                            let dx1 = if first { dx1_first } else { 0.0 };
                            first = false;
                            let (dy1, dx2, dy2, dy3) = (
                                self.stack[i],
                                self.stack[i + 1],
                                self.stack[i + 2],
                                self.stack[i + 3],
                            );
                            self.curve_rel(dx1, dy1, dx2, dy2, 0.0, dy3, b);
                            i += 4;
                        }
                        self.stack.clear();
                    }
                    27 => {
                        let mut i = 0;
                        let mut dy1_first = 0.0;
                        if (self.stack.len() & 1) == 1 {
                            dy1_first = self.stack[0];
                            i = 1;
                        }
                        let mut first = true;
                        while i + 3 < self.stack.len() {
                            let dy1 = if first { dy1_first } else { 0.0 };
                            first = false;
                            let (dx1, dx2, dy2, dx3) = (
                                self.stack[i],
                                self.stack[i + 1],
                                self.stack[i + 2],
                                self.stack[i + 3],
                            );
                            self.curve_rel(dx1, dy1, dx2, dy2, dx3, 0.0, b);
                            i += 4;
                        }
                        self.stack.clear();
                    }
                    30 | 31 => {
                        let mut start_vert = b0 == 30;
                        let mut i = 0;
                        while i + 3 < self.stack.len() {
                            let extra = if i + 5 == self.stack.len() {
                                self.stack[i + 4]
                            } else {
                                0.0
                            };
                            let (a, c, d, e) = (
                                self.stack[i],
                                self.stack[i + 1],
                                self.stack[i + 2],
                                self.stack[i + 3],
                            );
                            if start_vert {
                                self.curve_rel(0.0, a, c, d, e, extra, b);
                            } else {
                                self.curve_rel(a, 0.0, c, d, extra, e, b);
                            }
                            i += if i + 5 == self.stack.len() { 5 } else { 4 };
                            start_vert = !start_vert;
                        }
                        self.stack.clear();
                    }
                    10 => {
                        if let Some(sub_num) = self.stack.pop() {
                            if let Some(lsub) = self.local_subrs {
                                let idx = (sub_num.round() as i32) + subr_bias(lsub.count);
                                if idx >= 0 {
                                    if let Some(sub_code) = lsub.get(self.cff, idx as usize) {
                                        if self.exec(sub_code, depth + 1, b) {
                                            return true;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    29 => {
                        if let Some(sub_num) = self.stack.pop() {
                            let idx = (sub_num.round() as i32) + subr_bias(self.gsubrs.count);
                            if idx >= 0 {
                                if let Some(sub_code) = self.gsubrs.get(self.cff, idx as usize) {
                                    if self.exec(sub_code, depth + 1, b) {
                                        return true;
                                    }
                                }
                            }
                        }
                    }
                    11 => return false,
                    14 => {
                        self.cleared_width = true;
                        self.stack.clear();
                        return true;
                    }
                    12 => {
                        if pos >= code.len() {
                            break;
                        }
                        let op2 = code[pos];
                        pos += 1;
                        self.exec_escaped(op2, b);
                    }
                    _ => {
                        self.stack.clear();
                    }
                }
            }
        }
        false
    }

    fn exec_escaped(&mut self, op2: u8, b: &mut SubpathBuilder<'_>) {
        match op2 {
            34 => {
                if self.stack.len() >= 7 {
                    let (dx1, dx2, dy2, dx3, dx4, dx5, dx6) = (
                        self.stack[0],
                        self.stack[1],
                        self.stack[2],
                        self.stack[3],
                        self.stack[4],
                        self.stack[5],
                        self.stack[6],
                    );
                    self.curve_rel(dx1, 0.0, dx2, dy2, dx3, 0.0, b);
                    self.curve_rel(dx4, 0.0, dx5, -dy2, dx6, 0.0, b);
                }
                self.stack.clear();
            }
            35 => {
                if self.stack.len() >= 12 {
                    let s = self.stack.clone();
                    self.curve_rel(s[0], s[1], s[2], s[3], s[4], s[5], b);
                    self.curve_rel(s[6], s[7], s[8], s[9], s[10], s[11], b);
                }
                self.stack.clear();
            }
            36 => {
                if self.stack.len() >= 9 {
                    let s = self.stack.clone();
                    self.curve_rel(s[0], s[1], s[2], s[3], s[4], 0.0, b);
                    self.curve_rel(s[5], 0.0, s[6], s[7], s[8], -(s[1] + s[3] + s[7]), b);
                }
                self.stack.clear();
            }
            37 => {
                if self.stack.len() >= 11 {
                    let s = self.stack.clone();
                    let dx = s[0] + s[2] + s[4] + s[6] + s[8];
                    let dy = s[1] + s[3] + s[5] + s[7] + s[9];
                    self.curve_rel(s[0], s[1], s[2], s[3], s[4], s[5], b);
                    if dx.abs() > dy.abs() {
                        self.curve_rel(s[6], s[7], s[8], s[9], s[10], -dy, b);
                    } else {
                        self.curve_rel(s[6], s[7], s[8], s[9], -dx, s[10], b);
                    }
                }
                self.stack.clear();
            }
            _ => {
                self.stack.clear();
            }
        }
    }
}
