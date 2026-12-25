//! Pure-Rust Embedded OpenType (EOT / `.fntdata` W3C MicroType Express LZCOMP+AHUFF+CTF)
//! and OOXML `.odttf` GUID XOR-32 font deobfuscator returning standard SFNT TrueType/OpenType bytes.

const PRELOAD_BYTES: usize = 2 * 32 * 96 + 4 * 256;
const TTEMBED_TTCOMPRESSED: u32 = 0x0000_0004;
const TTEMBED_XORENCRYPTDATA: u32 = 0x1000_0000;

pub fn decode_embedded_font_bytes(raw: &[u8], part_path_hint: &str) -> Option<Vec<u8>> {
    if is_sfnt_magic(raw) {
        return Some(raw.to_vec());
    }
    if raw.len() >= 36 && &raw[34..36] == b"LP" {
        if let Some(sfnt) = decode_eot_container(raw) {
            return Some(sfnt);
        }
    }
    if let Some(deob) = deobfuscate_odttf_bytes(raw, part_path_hint) {
        if is_sfnt_magic(&deob) {
            return Some(deob);
        }
        if deob.len() >= 36 && &deob[34..36] == b"LP" {
            if let Some(sfnt) = decode_eot_container(&deob) {
                return Some(sfnt);
            }
        }
    }
    None
}

pub fn deobfuscate_odttf_bytes(raw: &[u8], part_path_hint: &str) -> Option<Vec<u8>> {
    if raw.len() < 32 {
        return None;
    }
    let guid = extract_guid_16_from_path(part_path_hint)?;
    let mut out = raw.to_vec();
    for i in 0..32 {
        let key_byte = guid[15 - (i % 16)];
        out[i] ^= key_byte;
    }
    Some(out)
}

fn is_sfnt_magic(buf: &[u8]) -> bool {
    if buf.len() < 12 {
        return false;
    }
    let tag = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]);
    tag == 0x0001_0000 || tag == 0x7472_7565 || tag == 0x4F54_544F || tag == 0x7474_6366
}

fn extract_guid_16_from_path(path: &str) -> Option<[u8; 16]> {
    let raw_fname = path.rsplit('/').next().unwrap_or(path);
    let fname = raw_fname
        .rsplit_once('.')
        .map(|(stem, _)| stem)
        .unwrap_or(raw_fname);
    let mut hex_digits = Vec::with_capacity(32);
    for ch in fname.chars() {
        if ch.is_ascii_hexdigit() {
            hex_digits.push(ch as u8);
        }
    }
    if hex_digits.len() < 32 {
        return None;
    }
    let start = hex_digits.len() - 32;
    let slice = &hex_digits[start..start + 32];
    let mut guid = [0u8; 16];
    for i in 0..16 {
        let hi = hex_nibble(slice[2 * i])?;
        let lo = hex_nibble(slice[2 * i + 1])?;
        guid[i] = (hi << 4) | lo;
    }
    Some(guid)
}

#[inline]
fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[inline]
fn rd_u32_le(buf: &[u8], off: usize) -> Option<u32> {
    let b = buf.get(off..off + 4)?;
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

#[inline]
fn rd_u16_be(buf: &[u8], off: usize) -> Option<u16> {
    let b = buf.get(off..off + 2)?;
    Some(u16::from_be_bytes([b[0], b[1]]))
}

#[inline]
fn rd_i16_be(buf: &[u8], off: usize) -> Option<i16> {
    let b = buf.get(off..off + 2)?;
    Some(i16::from_be_bytes([b[0], b[1]]))
}

#[inline]
fn rd_u32_be(buf: &[u8], off: usize) -> Option<u32> {
    let b = buf.get(off..off + 4)?;
    Some(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

#[inline]
fn rd_u24_be(buf: &[u8], off: usize) -> Option<usize> {
    let b = buf.get(off..off + 3)?;
    Some(((b[0] as usize) << 16) | ((b[1] as usize) << 8) | (b[2] as usize))
}

fn decode_eot_container(raw: &[u8]) -> Option<Vec<u8>> {
    if raw.len() < 36 || &raw[34..36] != b"LP" {
        return None;
    }
    let eot_size = rd_u32_le(raw, 0)? as usize;
    let font_size = rd_u32_le(raw, 4)? as usize;
    let flags = rd_u32_le(raw, 12)?;
    if font_size == 0 || font_size > eot_size || eot_size > raw.len() {
        return None;
    }
    let hdr_end = eot_size - font_size;
    let mut payload = raw[hdr_end..eot_size].to_vec();
    if (flags & TTEMBED_XORENCRYPTDATA) != 0 {
        for b in &mut payload {
            *b ^= 0x50;
        }
    }
    if (flags & TTEMBED_TTCOMPRESSED) == 0 {
        if is_sfnt_magic(&payload) {
            return Some(payload);
        }
        return None;
    }
    decode_mtx_payload(&payload)
}

pub const MAX_MTX_UNPACKED_BYTES: usize = 32 * 1024 * 1024;

struct BitReader<'a> {
    buf: &'a [u8],
    byte_idx: usize,
    bit_idx: u8,
    eof: bool,
}

impl<'a> BitReader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self {
            buf,
            byte_idx: 0,
            bit_idx: 0,
            eof: false,
        }
    }

    #[inline]
    fn read_bit(&mut self) -> Option<u32> {
        if self.eof || self.byte_idx >= self.buf.len() {
            self.eof = true;
            return None;
        }
        let bit = ((self.buf[self.byte_idx] >> (7 - self.bit_idx)) & 1) as u32;
        self.bit_idx += 1;
        if self.bit_idx == 8 {
            self.bit_idx = 0;
            self.byte_idx += 1;
        }
        Some(bit)
    }

    fn read_bits(&mut self, n: u8) -> Option<u32> {
        let mut val = 0u32;
        for _ in 0..n {
            val = (val << 1) | self.read_bit()?;
        }
        Some(val)
    }
}

struct AhuffTree {
    up: Vec<usize>,
    left: Vec<usize>,
    right: Vec<usize>,
    code: Vec<i32>,
    weight: Vec<u32>,
    sym_idx: Vec<usize>,
}

impl AhuffTree {
    fn new(range: usize) -> Self {
        let size = 2 * range;
        let mut up = vec![0usize; size];
        let mut left = vec![0usize; size];
        let mut right = vec![0usize; size];
        let mut code = vec![-1i32; size];
        let mut weight = vec![0u32; size];
        let mut sym_idx = vec![0usize; range];

        for i in 2..size {
            up[i] = i / 2;
            weight[i] = 1;
        }
        for i in 1..range {
            left[i] = 2 * i;
            right[i] = 2 * i + 1;
        }
        for i in 0..range {
            code[range + i] = i as i32;
            sym_idx[i] = range + i;
        }
        let mut idx = range;
        while idx > 1 {
            idx -= 1;
            weight[idx] = weight[left[idx]] + weight[right[idx]];
        }

        let mut tree = Self {
            up,
            left,
            right,
            code,
            weight,
            sym_idx,
        };

        if range > 256 && range < 512 {
            if range > 257 {
                tree.update_weight(tree.sym_idx[256]);
                tree.update_weight(tree.sym_idx[257]);
            }
            if range >= 3 {
                for _ in 0..12 {
                    let s = tree.sym_idx[range - 3];
                    tree.update_weight(s);
                }
            }
            if range >= 2 {
                for _ in 0..6 {
                    let s = tree.sym_idx[range - 2];
                    tree.update_weight(s);
                }
            }
        } else {
            for _ in 0..2 {
                for i in 0..range {
                    let s = tree.sym_idx[i];
                    tree.update_weight(s);
                }
            }
        }
        tree
    }

    fn swap_nodes(&mut self, a: usize, b: usize) {
        self.code.swap(a, b);
        self.left.swap(a, b);
        self.right.swap(a, b);
        if self.code[a] >= 0 {
            self.sym_idx[self.code[a] as usize] = a;
        } else {
            let la = self.left[a];
            let ra = self.right[a];
            self.up[la] = a;
            self.up[ra] = a;
        }
        if self.code[b] >= 0 {
            self.sym_idx[self.code[b] as usize] = b;
        } else {
            let lb = self.left[b];
            let rb = self.right[b];
            self.up[lb] = b;
            self.up[rb] = b;
        }
    }

    fn update_weight(&mut self, mut a: usize) {
        while a != 1 {
            let wa = self.weight[a];
            let mut b = a - 1;
            if self.weight[b] == wa {
                while b > 1 && self.weight[b - 1] == wa {
                    b -= 1;
                }
                if b > 1 && b != a {
                    self.swap_nodes(a, b);
                    a = b;
                }
            }
            self.weight[a] += 1;
            a = self.up[a];
        }
        self.weight[1] += 1;
    }

    fn read_symbol(&mut self, br: &mut BitReader<'_>) -> Option<usize> {
        let mut a = 1usize;
        let mut guard = 0usize;
        while self.code[a] < 0 {
            guard += 1;
            if guard > self.code.len() {
                return None;
            }
            a = if br.read_bit()? != 0 {
                self.right[a]
            } else {
                self.left[a]
            };
        }
        let sym = self.code[a] as usize;
        self.update_weight(a);
        Some(sym)
    }
}

fn lzcomp_unpack(block: &[u8], version: u8) -> Option<Vec<u8>> {
    let mut br = BitReader::new(block);
    let using_rle = if version != 1 {
        br.read_bit()? != 0
    } else {
        false
    };
    let mut dist_ec = AhuffTree::new(8);
    let mut len_ec = AhuffTree::new(8);
    let out_len = br.read_bits(24)? as usize;
    if out_len > MAX_MTX_UNPACKED_BYTES {
        return None;
    }

    let mut num_dist = 1usize;
    while (1usize << (3 * num_dist)) < out_len + PRELOAD_BYTES {
        num_dist += 1;
    }
    let dup2 = 256 + 8 * num_dist;
    let dup4 = dup2 + 1;
    let dup6 = dup4 + 1;
    let mut sym_ec = AhuffTree::new(dup6 + 1);

    let mut history = Vec::with_capacity(PRELOAD_BYTES + out_len + 16);
    for k in 0u8..32 {
        for j in 0u8..96 {
            history.push(k);
            history.push(j);
        }
    }
    for j in 0..=255u8 {
        history.extend_from_slice(&[j, j, j, j]);
    }
    let mut raw_out = Vec::with_capacity(out_len);
    let mut pos = 0usize;

    while pos < out_len {
        let sym = sym_ec.read_symbol(&mut br)?;
        if sym < 256 {
            let b = sym as u8;
            history.push(b);
            raw_out.push(b);
            pos += 1;
        } else if sym == dup2 {
            let src = PRELOAD_BYTES + pos - 2;
            let b = *history.get(src)?;
            history.push(b);
            raw_out.push(b);
            pos += 1;
        } else if sym == dup4 {
            let src = PRELOAD_BYTES + pos - 4;
            let b = *history.get(src)?;
            history.push(b);
            raw_out.push(b);
            pos += 1;
        } else if sym == dup6 {
            let src = PRELOAD_BYTES + pos - 6;
            let b = *history.get(src)?;
            history.push(b);
            raw_out.push(b);
            pos += 1;
        } else {
            let bits = sym - 256;
            let ndist = bits / 8 + 1;
            let mut val = bits % 8;
            let mut copy_len = 0usize;
            let mut len_steps = 0usize;
            loop {
                len_steps += 1;
                if len_steps > 16 {
                    return None;
                }
                copy_len = copy_len.checked_mul(4)?.checked_add(val & 3)?;
                if (val & 4) == 0 {
                    break;
                }
                val = len_ec.read_symbol(&mut br)?;
            }
            copy_len += 2;
            let mut dist = 0usize;
            for _ in 0..ndist {
                dist = dist
                    .checked_mul(8)?
                    .checked_add(dist_ec.read_symbol(&mut br)?)?;
            }
            dist += 1;
            if dist >= 512 {
                copy_len += 1;
            }
            let cur_total = PRELOAD_BYTES + pos;
            if dist + copy_len > cur_total + 1 {
                return None;
            }
            let src = cur_total + 1 - dist - copy_len;
            let capped_len = copy_len.min(out_len - pos);
            for k in 0..capped_len {
                let b = *history.get(src + k)?;
                history.push(b);
                raw_out.push(b);
            }
            pos += capped_len;
        }
    }

    if !using_rle {
        return Some(raw_out);
    }
    if raw_out.is_empty() {
        return Some(Vec::new());
    }
    let esc = raw_out[0];
    let mut out = Vec::with_capacity((raw_out.len().saturating_mul(2)).min(MAX_MTX_UNPACKED_BYTES));
    let mut i = 1usize;
    while i < raw_out.len() {
        let c = raw_out[i];
        i += 1;
        if c != esc {
            if out.len() >= MAX_MTX_UNPACKED_BYTES {
                return None;
            }
            out.push(c);
        } else {
            let cnt = *raw_out.get(i)? as usize;
            i += 1;
            if cnt == 0 {
                if out.len() >= MAX_MTX_UNPACKED_BYTES {
                    return None;
                }
                out.push(esc);
            } else {
                let val = *raw_out.get(i)?;
                i += 1;
                let next_len = out.len().checked_add(cnt)?;
                if next_len > MAX_MTX_UNPACKED_BYTES {
                    return None;
                }
                out.resize(next_len, val);
            }
        }
    }
    Some(out)
}

fn decode_mtx_payload(payload: &[u8]) -> Option<Vec<u8>> {
    if payload.len() < 12 {
        return None;
    }
    let version = payload[0];
    if !(1..=3).contains(&version) {
        return None;
    }
    let off2 = rd_u24_be(payload, 4)?;
    let off3 = rd_u24_be(payload, 7)?;
    if off2 <= 10 || off2 > off3 || off3 > payload.len() {
        return None;
    }
    let ctf = lzcomp_unpack(&payload[10..off2], version)?;
    reconstruct_sfnt_from_ctf(&ctf)
}

#[derive(Clone, Copy)]
struct CtfTableEntry {
    tag: [u8; 4],
    offset: usize,
    length: usize,
}

fn reconstruct_sfnt_from_ctf(ctf: &[u8]) -> Option<Vec<u8>> {
    if ctf.len() < 12 {
        return None;
    }
    let sfnt_ver = rd_u32_be(ctf, 0)?;
    let num_tables = rd_u16_be(ctf, 4)? as usize;
    if ctf.len() < 12 + num_tables * 16 {
        return None;
    }

    let mut entries = Vec::with_capacity(num_tables);
    let mut maxp_entry = None;
    let mut head_entry = None;
    let mut glyf_entry = None;

    for i in 0..num_tables {
        let base = 12 + i * 16;
        let tag = [ctf[base], ctf[base + 1], ctf[base + 2], ctf[base + 3]];
        let offset = rd_u32_be(ctf, base + 8)? as usize;
        let length = rd_u32_be(ctf, base + 12)? as usize;
        let rec = CtfTableEntry {
            tag,
            offset,
            length,
        };
        if &tag == b"maxp" {
            maxp_entry = Some(rec);
        } else if &tag == b"head" {
            head_entry = Some(rec);
        } else if &tag == b"glyf" {
            glyf_entry = Some(rec);
        }
        entries.push(rec);
    }

    let maxp = maxp_entry?;
    let head = head_entry?;
    let glyf = glyf_entry?;
    if maxp.offset + 6 > ctf.len()
        || head.offset + head.length > ctf.len()
        || head.length < 54
        || glyf.offset + glyf.length > ctf.len()
    {
        return None;
    }
    let num_glyphs = rd_u16_be(ctf, maxp.offset + 4)? as usize;
    let (ttf_glyf, ttf_loca) =
        decode_ctf_glyf_stream(&ctf[glyf.offset..glyf.offset + glyf.length], num_glyphs)?;

    let mut out_tables: Vec<([u8; 4], Vec<u8>)> = Vec::with_capacity(entries.len() + 1);
    let mut saw_loca = false;
    for rec in &entries {
        if &rec.tag == b"cvt " || &rec.tag == b"hdmx" || &rec.tag == b"VDMX" {
            continue;
        }
        if &rec.tag == b"glyf" {
            out_tables.push((*b"glyf", ttf_glyf.clone()));
        } else if &rec.tag == b"loca" {
            out_tables.push((*b"loca", ttf_loca.clone()));
            saw_loca = true;
        } else if &rec.tag == b"head" {
            let mut h = ctf[rec.offset..rec.offset + rec.length].to_vec();
            h[8..12].copy_from_slice(&[0, 0, 0, 0]);
            h[50..52].copy_from_slice(&1u16.to_be_bytes());
            out_tables.push((*b"head", h));
        } else {
            if rec.offset + rec.length > ctf.len() {
                return None;
            }
            out_tables.push((rec.tag, ctf[rec.offset..rec.offset + rec.length].to_vec()));
        }
    }
    if !saw_loca {
        out_tables.push((*b"loca", ttf_loca));
    }
    out_tables.sort_by_key(|t| t.0);

    let out_count = out_tables.len();
    let mut max_pow2 = 1usize;
    let mut entry_sel = 0u16;
    while max_pow2 * 2 <= out_count {
        max_pow2 *= 2;
        entry_sel += 1;
    }
    let search_range = (max_pow2 * 16) as u16;
    let range_shift = ((out_count * 16) - (max_pow2 * 16)) as u16;

    let dir_bytes = 12 + out_count * 16;
    let mut sfnt = vec![0u8; dir_bytes];
    sfnt[0..4].copy_from_slice(&sfnt_ver.to_be_bytes());
    sfnt[4..6].copy_from_slice(&(out_count as u16).to_be_bytes());
    sfnt[6..8].copy_from_slice(&search_range.to_be_bytes());
    sfnt[8..10].copy_from_slice(&entry_sel.to_be_bytes());
    sfnt[10..12].copy_from_slice(&range_shift.to_be_bytes());

    for (idx, (tag, data)) in out_tables.iter().enumerate() {
        while (sfnt.len() & 3) != 0 {
            sfnt.push(0);
        }
        let tbl_off = sfnt.len() as u32;
        let tbl_len = data.len() as u32;
        let csum = compute_sfnt_checksum(data);
        sfnt.extend_from_slice(data);
        while (sfnt.len() & 3) != 0 {
            sfnt.push(0);
        }
        let rec_off = 12 + idx * 16;
        sfnt[rec_off..rec_off + 4].copy_from_slice(tag);
        sfnt[rec_off + 4..rec_off + 8].copy_from_slice(&csum.to_be_bytes());
        sfnt[rec_off + 8..rec_off + 12].copy_from_slice(&tbl_off.to_be_bytes());
        sfnt[rec_off + 12..rec_off + 16].copy_from_slice(&tbl_len.to_be_bytes());
    }
    Some(sfnt)
}

fn compute_sfnt_checksum(data: &[u8]) -> u32 {
    let mut sum = 0u32;
    let mut i = 0usize;
    while i < data.len() {
        let b0 = data[i];
        let b1 = *data.get(i + 1).unwrap_or(&0);
        let b2 = *data.get(i + 2).unwrap_or(&0);
        let b3 = *data.get(i + 3).unwrap_or(&0);
        sum = sum.wrapping_add(u32::from_be_bytes([b0, b1, b2, b3]));
        i += 4;
    }
    sum
}

#[inline]
fn read_255_ushort(buf: &[u8], pos: &mut usize) -> Option<u16> {
    let code = *buf.get(*pos)?;
    *pos += 1;
    match code {
        253 => {
            let hi = *buf.get(*pos)? as u16;
            let lo = *buf.get(*pos + 1)? as u16;
            *pos += 2;
            Some((hi << 8) | lo)
        }
        255 => {
            let v = *buf.get(*pos)? as u16;
            *pos += 1;
            Some(v + 253)
        }
        254 => {
            let v = *buf.get(*pos)? as u16;
            *pos += 1;
            Some(v + 506)
        }
        other => Some(other as u16),
    }
}

fn decode_triplet(idx: u8, buf: &[u8], pos: &mut usize) -> Option<(i32, i32)> {
    if idx < 10 {
        let b = *buf.get(*pos)? as i32;
        *pos += 1;
        let mag = (((idx as i32) >> 1) << 8) + b;
        let dy = if (idx & 1) != 0 { mag } else { -mag };
        Some((0, dy))
    } else if idx < 20 {
        let j = (idx - 10) as i32;
        let b = *buf.get(*pos)? as i32;
        *pos += 1;
        let mag = ((j >> 1) << 8) + b;
        let dx = if (j & 1) != 0 { mag } else { -mag };
        Some((dx, 0))
    } else if idx < 84 {
        let j = (idx - 20) as i32;
        let b = *buf.get(*pos)? as i32;
        *pos += 1;
        let dx_mag = 1 + ((j >> 4) << 4) + (b >> 4);
        let dy_mag = 1 + (((j >> 2) & 3) << 4) + (b & 0x0F);
        let dx = if (j & 1) != 0 { dx_mag } else { -dx_mag };
        let dy = if (j & 2) != 0 { dy_mag } else { -dy_mag };
        Some((dx, dy))
    } else if idx < 120 {
        let j = (idx - 84) as i32;
        let b0 = *buf.get(*pos)? as i32;
        let b1 = *buf.get(*pos + 1)? as i32;
        *pos += 2;
        let dx_mag = 1 + ((j / 12) << 8) + b0;
        let dy_mag = 1 + (((j % 12) >> 2) << 8) + b1;
        let dx = if (j & 1) != 0 { dx_mag } else { -dx_mag };
        let dy = if (j & 2) != 0 { dy_mag } else { -dy_mag };
        Some((dx, dy))
    } else if idx < 124 {
        let j = (idx - 120) as i32;
        let b0 = *buf.get(*pos)? as i32;
        let b1 = *buf.get(*pos + 1)? as i32;
        let b2 = *buf.get(*pos + 2)? as i32;
        *pos += 3;
        let dx_mag = (b0 << 4) | (b1 >> 4);
        let dy_mag = ((b1 & 0x0F) << 8) | b2;
        let dx = if (j & 1) != 0 { dx_mag } else { -dx_mag };
        let dy = if (j & 2) != 0 { dy_mag } else { -dy_mag };
        Some((dx, dy))
    } else {
        let j = (idx - 124) as i32;
        let b0 = *buf.get(*pos)? as i32;
        let b1 = *buf.get(*pos + 1)? as i32;
        let b2 = *buf.get(*pos + 2)? as i32;
        let b3 = *buf.get(*pos + 3)? as i32;
        *pos += 4;
        let dx_mag = (b0 << 8) | b1;
        let dy_mag = (b2 << 8) | b3;
        let dx = if (j & 1) != 0 { dx_mag } else { -dx_mag };
        let dy = if (j & 2) != 0 { dy_mag } else { -dy_mag };
        Some((dx, dy))
    }
}

fn decode_ctf_glyf_stream(stream: &[u8], num_glyphs: usize) -> Option<(Vec<u8>, Vec<u8>)> {
    let mut glyf_out = Vec::with_capacity(stream.len() * 2);
    let mut loca_out = Vec::with_capacity((num_glyphs + 1) * 4);
    let mut pos = 0usize;

    for _gid in 0..num_glyphs {
        loca_out.extend_from_slice(&(glyf_out.len() as u32).to_be_bytes());
        let mut nc = rd_i16_be(stream, pos)?;
        pos += 2;
        if nc == 0 {
            continue;
        }
        if nc > 0 {
            let mut explicit_bbox = None;
            if nc == 0x7FFF {
                nc = rd_i16_be(stream, pos)?;
                pos += 2;
                if nc <= 0 {
                    return None;
                }
                let x_min = rd_i16_be(stream, pos)?;
                let y_min = rd_i16_be(stream, pos + 2)?;
                let x_max = rd_i16_be(stream, pos + 4)?;
                let y_max = rd_i16_be(stream, pos + 6)?;
                pos += 8;
                explicit_bbox = Some((x_min, y_min, x_max, y_max));
            }
            let nc_usize = nc as usize;
            let mut end_pts = Vec::with_capacity(nc_usize);
            let mut total_pts = 0usize;
            for c in 0..nc_usize {
                let v = read_255_ushort(stream, &mut pos)? as usize;
                if c == 0 {
                    total_pts = v + 1;
                } else {
                    total_pts += v;
                }
                if total_pts == 0 || total_pts > 65535 {
                    return None;
                }
                end_pts.push((total_pts - 1) as u16);
            }
            let ctf_flags = stream.get(pos..pos + total_pts)?;
            pos += total_pts;

            let mut dx_vec = Vec::with_capacity(total_pts);
            let mut dy_vec = Vec::with_capacity(total_pts);
            let mut ttf_flags = Vec::with_capacity(total_pts);
            let mut cur_x = 0i32;
            let mut cur_y = 0i32;
            let mut min_x = i32::MAX;
            let mut min_y = i32::MAX;
            let mut max_x = i32::MIN;
            let mut max_y = i32::MIN;

            for &fl in ctf_flags {
                let on_curve = (fl & 0x80) == 0;
                let (dx, dy) = decode_triplet(fl & 0x7F, stream, &mut pos)?;
                cur_x += dx;
                cur_y += dy;
                min_x = min_x.min(cur_x);
                min_y = min_y.min(cur_y);
                max_x = max_x.max(cur_x);
                max_y = max_y.max(cur_y);

                let mut tf = if on_curve { 0x01u8 } else { 0x00u8 };
                if dx == 0 {
                    tf |= 0x10;
                }
                if dy == 0 {
                    tf |= 0x20;
                }
                ttf_flags.push(tf);
                dx_vec.push(dx.clamp(-32768, 32767) as i16);
                dy_vec.push(dy.clamp(-32768, 32767) as i16);
            }

            let _push_cnt = read_255_ushort(stream, &mut pos)?;
            let _code_sz = read_255_ushort(stream, &mut pos)?;

            let (bx0, by0, bx1, by1) = match explicit_bbox {
                Some(b) => b,
                None => {
                    if total_pts == 0 {
                        (0, 0, 0, 0)
                    } else {
                        (
                            min_x.clamp(-32768, 32767) as i16,
                            min_y.clamp(-32768, 32767) as i16,
                            max_x.clamp(-32768, 32767) as i16,
                            max_y.clamp(-32768, 32767) as i16,
                        )
                    }
                }
            };

            glyf_out.extend_from_slice(&nc.to_be_bytes());
            glyf_out.extend_from_slice(&bx0.to_be_bytes());
            glyf_out.extend_from_slice(&by0.to_be_bytes());
            glyf_out.extend_from_slice(&bx1.to_be_bytes());
            glyf_out.extend_from_slice(&by1.to_be_bytes());
            for ep in end_pts {
                glyf_out.extend_from_slice(&ep.to_be_bytes());
            }
            glyf_out.extend_from_slice(&0u16.to_be_bytes());
            glyf_out.extend_from_slice(&ttf_flags);
            for dx in dx_vec {
                if dx != 0 {
                    glyf_out.extend_from_slice(&dx.to_be_bytes());
                }
            }
            for dy in dy_vec {
                if dy != 0 {
                    glyf_out.extend_from_slice(&dy.to_be_bytes());
                }
            }
            while (glyf_out.len() & 3) != 0 {
                glyf_out.push(0);
            }
        } else {
            let hdr_bytes = stream.get(pos..pos + 8)?;
            pos += 8;
            glyf_out.extend_from_slice(&(-1i16).to_be_bytes());
            glyf_out.extend_from_slice(hdr_bytes);
            loop {
                let comp_flags_pos = glyf_out.len();
                let fl = rd_u16_be(stream, pos)?;
                let sub_gid = rd_u16_be(stream, pos + 2)?;
                pos += 4;
                let cleaned_fl = fl & !0x0100;
                glyf_out.extend_from_slice(&cleaned_fl.to_be_bytes());
                glyf_out.extend_from_slice(&sub_gid.to_be_bytes());
                let arg_len = if (fl & 0x0001) != 0 { 4 } else { 2 };
                let xfrm_len = if (fl & 0x0008) != 0 {
                    2
                } else if (fl & 0x0040) != 0 {
                    4
                } else if (fl & 0x0080) != 0 {
                    8
                } else {
                    0
                };
                let extra = stream.get(pos..pos + arg_len + xfrm_len)?;
                pos += arg_len + xfrm_len;
                glyf_out.extend_from_slice(extra);
                let _ = comp_flags_pos;
                if (fl & 0x0020) == 0 {
                    if (fl & 0x0100) != 0 {
                        let _ = read_255_ushort(stream, &mut pos)?;
                        let _ = read_255_ushort(stream, &mut pos)?;
                    }
                    break;
                }
            }
            while (glyf_out.len() & 3) != 0 {
                glyf_out.push(0);
            }
        }
    }
    loca_out.extend_from_slice(&(glyf_out.len() as u32).to_be_bytes());
    Some((glyf_out, loca_out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odttf_guid_xor32_roundtrips_sfnt_header() {
        let mut fake_sfnt = vec![0u8; 64];
        fake_sfnt[0..4].copy_from_slice(&0x0001_0000u32.to_be_bytes());
        fake_sfnt[4..6].copy_from_slice(&9u16.to_be_bytes());
        for (i, byte) in fake_sfnt.iter_mut().enumerate().skip(12) {
            *byte = (i as u8).wrapping_mul(7);
        }
        let path = "ppt/fonts/{01234567-89AB-CDEF-FEDC-BA9876543210}.odttf";
        let guid = extract_guid_16_from_path(path).unwrap();
        let mut obfuscated = fake_sfnt.clone();
        for i in 0..32 {
            obfuscated[i] ^= guid[15 - (i % 16)];
        }
        assert!(!is_sfnt_magic(&obfuscated));
        let restored = decode_embedded_font_bytes(&obfuscated, path).unwrap();
        assert_eq!(restored, fake_sfnt);
    }
}
