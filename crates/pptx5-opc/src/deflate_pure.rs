//! Pure-Rust RFC 1951 DEFLATE (`inflate` + LZ77 Fixed-Huffman `deflate`),
//! RFC 1950 ZLIB wrapper, IEEE 802.3 CRC-32 LUT, and NMAX-chunked Adler-32
//! enabling dependency-free WebAssembly (`wasm32-unknown-unknown`) archive and PNG codecs.

use crate::OpcError;

const fn build_crc32_lut() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            if (c & 1) != 0 {
                c = 0xEDB8_8320 ^ (c >> 1);
            } else {
                c >>= 1;
            }
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
}

const CRC32_LUT: [u32; 256] = build_crc32_lut();

pub fn crc32_pure(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        let idx = ((crc ^ (b as u32)) & 0xFF) as usize;
        crc = (crc >> 8) ^ CRC32_LUT[idx];
    }
    !crc
}

pub fn adler32_pure(bytes: &[u8]) -> u32 {
    const MOD_ADLER: u32 = 65_521;
    const NMAX: usize = 5_552;
    let mut s1: u32 = 1;
    let mut s2: u32 = 0;
    for chunk in bytes.chunks(NMAX) {
        for &b in chunk {
            s1 += b as u32;
            s2 += s1;
        }
        s1 %= MOD_ADLER;
        s2 %= MOD_ADLER;
    }
    (s2 << 16) | s1
}

const LEN_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LEN_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
const CL_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

#[inline(always)]
const fn reverse_bits_u16(mut v: u16, len: u8) -> u16 {
    let mut out = 0u16;
    let mut i = 0u8;
    while i < len {
        out = (out << 1) | (v & 1);
        v >>= 1;
        i += 1;
    }
    out
}

struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    buf: u64,
    cnt: u32,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            buf: 0,
            cnt: 0,
        }
    }

    #[inline(always)]
    fn ensure(&mut self, n: u32) {
        while self.cnt < n && self.pos < self.data.len() {
            self.buf |= (self.data[self.pos] as u64) << self.cnt;
            self.pos += 1;
            self.cnt += 8;
        }
    }

    #[inline(always)]
    fn read_bits(&mut self, n: u32) -> Result<u32, OpcError> {
        if n == 0 {
            return Ok(0);
        }
        self.ensure(n);
        if self.cnt < n {
            return Err(OpcError::CodecFailure(
                "unexpected eof in deflate bitstream",
            ));
        }
        let val = (self.buf & ((1u64 << n) - 1)) as u32;
        self.buf >>= n;
        self.cnt -= n;
        Ok(val)
    }

    #[inline]
    fn align_to_byte(&mut self) {
        let drop_bits = self.cnt & 7;
        self.buf >>= drop_bits;
        self.cnt -= drop_bits;
    }

    fn read_aligned_bytes(&mut self, n: usize) -> Result<&'a [u8], OpcError> {
        self.align_to_byte();
        let buffered_bytes = (self.cnt / 8) as usize;
        if buffered_bytes > self.pos {
            return Err(OpcError::CodecFailure("invalid bit buffer rewind"));
        }
        self.pos -= buffered_bytes;
        self.buf = 0;
        self.cnt = 0;
        if self.pos + n > self.data.len() {
            return Err(OpcError::CodecFailure("truncated stored deflate block"));
        }
        let sl = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(sl)
    }

    fn consumed_bytes(&self) -> usize {
        self.pos.saturating_sub((self.cnt / 8) as usize)
    }
}

const FAST_BITS: u32 = 9;
const FAST_MASK: usize = (1 << FAST_BITS) - 1;

struct HuffTable {
    fast: [u16; 1 << FAST_BITS],
    counts: [u16; 16],
    first_code: [u32; 16],
    first_idx: [u16; 16],
    symbols: Vec<u16>,
    max_len: u8,
}

impl HuffTable {
    fn from_lengths(lengths: &[u8]) -> Result<Self, OpcError> {
        let mut counts = [0u16; 16];
        let mut max_len = 0u8;
        for &l in lengths {
            if l > 15 {
                return Err(OpcError::CodecFailure("huffman code length > 15"));
            }
            if l > 0 {
                counts[l as usize] += 1;
                if l > max_len {
                    max_len = l;
                }
            }
        }

        let mut first_code = [0u32; 16];
        let mut first_idx = [0u16; 16];
        let mut code = 0u32;
        let mut total_syms = 0u16;
        for bits in 1..=15 {
            code = (code + (counts[bits - 1] as u32)) << 1;
            if code + (counts[bits] as u32) > (1u32 << bits) {
                return Err(OpcError::CodecFailure("oversubscribed huffman tree"));
            }
            first_code[bits] = code;
            first_idx[bits] = total_syms;
            total_syms += counts[bits];
        }

        let mut next_slot = first_idx;
        let mut next_code = first_code;
        let mut symbols = vec![0u16; total_syms as usize];
        let mut fast = [0u16; 1 << FAST_BITS];

        for (sym, &len) in lengths.iter().enumerate() {
            if len == 0 {
                continue;
            }
            let lu = len as usize;
            let slot = next_slot[lu] as usize;
            next_slot[lu] += 1;
            symbols[slot] = sym as u16;

            let c = next_code[lu] as u16;
            next_code[lu] += 1;

            if (len as u32) <= FAST_BITS {
                let rev = reverse_bits_u16(c, len) as usize;
                let entry = ((len as u16) << 12) | (sym as u16);
                let step = 1usize << len;
                let mut idx = rev;
                while idx < (1 << FAST_BITS) {
                    fast[idx] = entry;
                    idx += step;
                }
            }
        }

        Ok(Self {
            fast,
            counts,
            first_code,
            first_idx,
            symbols,
            max_len,
        })
    }

    #[inline(always)]
    fn decode(&self, br: &mut BitReader<'_>) -> Result<u16, OpcError> {
        br.ensure(15);
        let peek = (br.buf as usize) & FAST_MASK;
        let fast_entry = self.fast[peek];
        if fast_entry != 0 {
            let len = (fast_entry >> 12) as u32;
            if br.cnt >= len {
                br.buf >>= len;
                br.cnt -= len;
                return Ok(fast_entry & 0x0FFF);
            }
        }

        let mut code = 0u32;
        for len in 1..=(self.max_len as u32) {
            if br.cnt == 0 {
                br.ensure(1);
                if br.cnt == 0 {
                    return Err(OpcError::CodecFailure(
                        "unexpected eof decoding huffman symbol",
                    ));
                }
            }
            code = (code << 1) | ((br.buf & 1) as u32);
            br.buf >>= 1;
            br.cnt -= 1;
            let lu = len as usize;
            let count = self.counts[lu] as u32;
            let fc = self.first_code[lu];
            if code >= fc && code < fc + count {
                let idx = (self.first_idx[lu] as u32 + (code - fc)) as usize;
                return Ok(self.symbols[idx]);
            }
        }
        Err(OpcError::CodecFailure("invalid huffman code"))
    }
}

fn build_fixed_tables() -> Result<(HuffTable, HuffTable), OpcError> {
    let mut lit = [0u8; 288];
    for l in &mut lit[0..=143] {
        *l = 8;
    }
    for l in &mut lit[144..=255] {
        *l = 9;
    }
    for l in &mut lit[256..=279] {
        *l = 7;
    }
    for l in &mut lit[280..=287] {
        *l = 8;
    }
    let dist = [5u8; 32];
    Ok((
        HuffTable::from_lengths(&lit)?,
        HuffTable::from_lengths(&dist)?,
    ))
}

fn build_dynamic_tables(br: &mut BitReader<'_>) -> Result<(HuffTable, HuffTable), OpcError> {
    let hlit = (br.read_bits(5)? as usize) + 257;
    let hdist = (br.read_bits(5)? as usize) + 1;
    let hclen = (br.read_bits(4)? as usize) + 4;
    if hlit > 286 || hdist > 30 {
        return Err(OpcError::CodecFailure(
            "invalid dynamic huffman header counts",
        ));
    }

    let mut cl_lens = [0u8; 19];
    for i in 0..hclen {
        cl_lens[CL_ORDER[i]] = br.read_bits(3)? as u8;
    }
    let cl_table = HuffTable::from_lengths(&cl_lens)?;

    let total = hlit + hdist;
    let mut combined = Vec::with_capacity(total);
    while combined.len() < total {
        let sym = cl_table.decode(br)?;
        match sym {
            0..=15 => combined.push(sym as u8),
            16 => {
                let prev = *combined.last().ok_or(OpcError::CodecFailure(
                    "repeat code 16 with no previous length",
                ))?;
                let rep = (br.read_bits(2)? as usize) + 3;
                if combined.len() + rep > total {
                    return Err(OpcError::CodecFailure("huffman length run overflow"));
                }
                for _ in 0..rep {
                    combined.push(prev);
                }
            }
            17 => {
                let rep = (br.read_bits(3)? as usize) + 3;
                if combined.len() + rep > total {
                    return Err(OpcError::CodecFailure("huffman zero run 17 overflow"));
                }
                combined.resize(combined.len() + rep, 0);
            }
            18 => {
                let rep = (br.read_bits(7)? as usize) + 11;
                if combined.len() + rep > total {
                    return Err(OpcError::CodecFailure("huffman zero run 18 overflow"));
                }
                combined.resize(combined.len() + rep, 0);
            }
            _ => return Err(OpcError::CodecFailure("invalid code-length huffman symbol")),
        }
    }

    let lit_table = HuffTable::from_lengths(&combined[..hlit])?;
    let dist_table = HuffTable::from_lengths(&combined[hlit..])?;
    Ok((lit_table, dist_table))
}

fn inflate_raw_with_consumed(
    compressed: &[u8],
    expected_limit: usize,
) -> Result<(Vec<u8>, usize), OpcError> {
    let mut br = BitReader::new(compressed);
    let mut out: Vec<u8> = Vec::new();
    let mut fixed_cache: Option<(HuffTable, HuffTable)> = None;

    loop {
        let bfinal = br.read_bits(1)?;
        let btype = br.read_bits(2)?;

        match btype {
            0 => {
                let hdr = br.read_aligned_bytes(4)?;
                let len = u16::from_le_bytes([hdr[0], hdr[1]]);
                let nlen = u16::from_le_bytes([hdr[2], hdr[3]]);
                if len ^ !nlen != 0 {
                    return Err(OpcError::CodecFailure("stored block LEN/NLEN mismatch"));
                }
                let lu = len as usize;
                if out.len() + lu > expected_limit {
                    return Err(OpcError::LimitExceeded(
                        "entry uncompressed size exceeds limit",
                    ));
                }
                let payload = br.read_aligned_bytes(lu)?;
                out.extend_from_slice(payload);
            }
            1 | 2 => {
                let dyn_pair;
                let (lit_tbl, dist_tbl) = if btype == 1 {
                    match fixed_cache {
                        Some(ref pair) => pair,
                        None => fixed_cache.insert(build_fixed_tables()?),
                    }
                } else {
                    dyn_pair = build_dynamic_tables(&mut br)?;
                    &dyn_pair
                };

                loop {
                    let sym = lit_tbl.decode(&mut br)?;
                    match sym.cmp(&256) {
                        std::cmp::Ordering::Less => {
                            if out.len() + 1 > expected_limit {
                                return Err(OpcError::LimitExceeded(
                                    "entry uncompressed size exceeds limit",
                                ));
                            }
                            out.push(sym as u8);
                        }
                        std::cmp::Ordering::Equal => break,
                        std::cmp::Ordering::Greater => {
                            let l_idx = (sym as usize) - 257;
                            if l_idx >= LEN_BASE.len() {
                                return Err(OpcError::CodecFailure("invalid length symbol"));
                            }
                            let copy_len = (LEN_BASE[l_idx] as usize)
                                + (br.read_bits(LEN_EXTRA[l_idx] as u32)? as usize);
                            let d_sym = dist_tbl.decode(&mut br)? as usize;
                            if d_sym >= DIST_BASE.len() {
                                return Err(OpcError::CodecFailure("invalid distance symbol"));
                            }
                            let dist = (DIST_BASE[d_sym] as usize)
                                + (br.read_bits(DIST_EXTRA[d_sym] as u32)? as usize);
                            if dist == 0 || dist > out.len() {
                                return Err(OpcError::CodecFailure(
                                    "backreference distance out of bounds",
                                ));
                            }
                            if out.len() + copy_len > expected_limit {
                                return Err(OpcError::LimitExceeded(
                                    "entry uncompressed size exceeds limit",
                                ));
                            }
                            if dist == 1 {
                                let rep_byte = out[out.len() - 1];
                                out.resize(out.len() + copy_len, rep_byte);
                            } else {
                                let start = out.len() - dist;
                                for i in 0..copy_len {
                                    let b = out[start + i];
                                    out.push(b);
                                }
                            }
                        }
                    }
                }
            }
            _ => return Err(OpcError::CodecFailure("reserved deflate block type 3")),
        }

        if bfinal == 1 {
            break;
        }
    }

    Ok((out, br.consumed_bytes()))
}

pub fn inflate_raw_pure(compressed: &[u8], expected_limit: usize) -> Result<Vec<u8>, OpcError> {
    Ok(inflate_raw_with_consumed(compressed, expected_limit)?.0)
}

pub fn inflate_zlib_pure(compressed: &[u8], expected_limit: usize) -> Result<Vec<u8>, OpcError> {
    if compressed.len() < 6 {
        return Err(OpcError::CodecFailure("zlib stream shorter than 6 bytes"));
    }
    let cmf = compressed[0];
    let flg = compressed[1];
    if (cmf & 0x0F) != 8 || (cmf >> 4) > 7 {
        return Err(OpcError::CodecFailure(
            "invalid zlib compression method/window",
        ));
    }
    if (((cmf as u16) << 8) | (flg as u16)) % 31 != 0 {
        return Err(OpcError::CodecFailure("zlib header fcheck failed"));
    }
    let mut off = 2usize;
    if (flg & 0x20) != 0 {
        if compressed.len() < 10 {
            return Err(OpcError::CodecFailure(
                "truncated preset dictionary zlib header",
            ));
        }
        off += 4;
    }
    let (out, used) = inflate_raw_with_consumed(&compressed[off..], expected_limit)?;
    let trailer_off = off + used;
    if trailer_off + 4 <= compressed.len() {
        let expected_adler = u32::from_be_bytes([
            compressed[trailer_off],
            compressed[trailer_off + 1],
            compressed[trailer_off + 2],
            compressed[trailer_off + 3],
        ]);
        if adler32_pure(&out) != expected_adler {
            return Err(OpcError::CodecFailure("zlib adler32 checksum mismatch"));
        }
    }
    Ok(out)
}

struct BitWriter {
    out: Vec<u8>,
    buf: u64,
    cnt: u32,
}

impl BitWriter {
    fn with_capacity(cap: usize) -> Self {
        Self {
            out: Vec::with_capacity(cap),
            buf: 0,
            cnt: 0,
        }
    }

    #[inline(always)]
    fn write_bits(&mut self, bits: u32, len: u8) {
        self.buf |= (bits as u64) << self.cnt;
        self.cnt += len as u32;
        while self.cnt >= 8 {
            self.out.push((self.buf & 0xFF) as u8);
            self.buf >>= 8;
            self.cnt -= 8;
        }
    }

    #[inline(always)]
    fn write_fixed_lit(&mut self, sym: u16) {
        let (code, len) = if sym <= 143 {
            (0x30 + sym, 8)
        } else if sym <= 255 {
            (0x190 + (sym - 144), 9)
        } else if sym <= 279 {
            (sym - 256, 7)
        } else {
            (0xC0 + (sym - 280), 8)
        };
        self.write_bits(reverse_bits_u16(code, len) as u32, len);
    }

    fn write_match(&mut self, mut len: usize, dist: usize) {
        len = len.clamp(3, 258);
        let mut l_code = 28usize;
        for i in 0..28 {
            if len < (LEN_BASE[i + 1] as usize) {
                l_code = i;
                break;
            }
        }
        self.write_fixed_lit((257 + l_code) as u16);
        let l_ex = LEN_EXTRA[l_code];
        if l_ex > 0 {
            self.write_bits((len - (LEN_BASE[l_code] as usize)) as u32, l_ex);
        }

        let mut d_code = 29usize;
        for i in 0..29 {
            if dist < (DIST_BASE[i + 1] as usize) {
                d_code = i;
                break;
            }
        }
        self.write_bits(reverse_bits_u16(d_code as u16, 5) as u32, 5);
        let d_ex = DIST_EXTRA[d_code];
        if d_ex > 0 {
            self.write_bits((dist - (DIST_BASE[d_code] as usize)) as u32, d_ex);
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.cnt > 0 {
            self.out.push((self.buf & 0xFF) as u8);
        }
        self.out
    }
}

#[inline(always)]
fn hash4(data: &[u8], i: usize) -> usize {
    let v = u32::from_le_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]);
    ((v.wrapping_mul(0x1E35_A7BD)) >> 20) as usize
}

pub fn deflate_raw_pure(uncompressed: &[u8]) -> Vec<u8> {
    let mut bw = BitWriter::with_capacity(uncompressed.len() / 2 + 16);
    bw.write_bits(1, 1);
    bw.write_bits(1, 2);

    let n = uncompressed.len();
    if n < 4 {
        for &b in uncompressed {
            bw.write_fixed_lit(b as u16);
        }
        bw.write_fixed_lit(256);
        return bw.finish();
    }

    let mut head = [-1i32; 4096];
    let mut prev = vec![-1i32; n];
    let mut pos = 0usize;

    while pos < n {
        if pos + 4 <= n {
            let h = hash4(uncompressed, pos);
            let mut cand = head[h];
            prev[pos] = cand;
            head[h] = pos as i32;

            let mut best_len = 3usize;
            let mut best_dist = 0usize;
            let min_pos = pos.saturating_sub(32_768);
            let max_len = (n - pos).min(258);
            let mut steps = 0usize;

            while cand >= (min_pos as i32) && steps < 24 {
                let cp = cand as usize;
                if uncompressed[cp + best_len.min(max_len - 1)]
                    == uncompressed[pos + best_len.min(max_len - 1)]
                    && uncompressed[cp] == uncompressed[pos]
                    && uncompressed[cp + 1] == uncompressed[pos + 1]
                    && uncompressed[cp + 2] == uncompressed[pos + 2]
                {
                    let mut mlen = 3usize;
                    while mlen < max_len && uncompressed[cp + mlen] == uncompressed[pos + mlen] {
                        mlen += 1;
                    }
                    if mlen > best_len {
                        best_len = mlen;
                        best_dist = pos - cp;
                        if best_len == 258 {
                            break;
                        }
                    }
                }
                cand = prev[cp];
                steps += 1;
            }

            if best_len >= 4 {
                bw.write_match(best_len, best_dist);
                let end = pos + best_len;
                pos += 1;
                while pos < end {
                    if pos + 4 <= n {
                        let hh = hash4(uncompressed, pos);
                        prev[pos] = head[hh];
                        head[hh] = pos as i32;
                    }
                    pos += 1;
                }
                continue;
            }
        }

        bw.write_fixed_lit(uncompressed[pos] as u16);
        pos += 1;
    }

    bw.write_fixed_lit(256);
    bw.finish()
}

pub fn deflate_zlib_pure(uncompressed: &[u8]) -> Vec<u8> {
    let raw = deflate_raw_pure(uncompressed);
    let mut out = Vec::with_capacity(raw.len() + 6);
    out.push(0x78);
    out.push(0x9C);
    out.extend_from_slice(&raw);
    out.extend_from_slice(&adler32_pure(uncompressed).to_be_bytes());
    out
}

#[inline(always)]
pub fn crc32_update(mut crc: u32, bytes: &[u8]) -> u32 {
    for &b in bytes {
        let idx = ((crc ^ (b as u32)) & 0xFF) as usize;
        crc = (crc >> 8) ^ CRC32_LUT[idx];
    }
    crc
}

/// Verifies a raw DEFLATE stream in 32 KiB constant memory (zero full-output allocation),
/// enforcing `max_limit` and `max_ratio` mid-stream to defeat forged `uncomp_size = 0` ZIP bombs
/// while validating exact output byte length and IEEE 802.3 CRC-32.
pub fn inflate_raw_verify_pure(
    compressed: &[u8],
    max_limit: usize,
    max_ratio: usize,
) -> Result<(usize, u32), OpcError> {
    const WIN_SIZE: usize = 32_768;
    const WIN_MASK: usize = WIN_SIZE - 1;
    let mut br = BitReader::new(compressed);
    let mut ring = [0u8; WIN_SIZE];
    let mut win_pos: usize = 0;
    let mut total_out: usize = 0;
    let mut crc_state: u32 = 0xFFFF_FFFF;
    let mut fixed_cache: Option<(HuffTable, HuffTable)> = None;
    let ratio_cap = if max_ratio > 0 {
        compressed
            .len()
            .max(1)
            .saturating_mul(max_ratio)
            .max(65_536)
    } else {
        usize::MAX
    };

    loop {
        let bfinal = br.read_bits(1)?;
        let btype = br.read_bits(2)?;

        match btype {
            0 => {
                let hdr = br.read_aligned_bytes(4)?;
                let len = u16::from_le_bytes([hdr[0], hdr[1]]);
                let nlen = u16::from_le_bytes([hdr[2], hdr[3]]);
                if len ^ !nlen != 0 {
                    return Err(OpcError::CodecFailure("stored block LEN/NLEN mismatch"));
                }
                let lu = len as usize;
                let next_total = total_out
                    .checked_add(lu)
                    .ok_or(OpcError::LimitExceeded("entry uncompressed size overflow"))?;
                if next_total > max_limit {
                    return Err(OpcError::LimitExceeded(
                        "entry uncompressed size exceeds limit",
                    ));
                }
                if next_total > ratio_cap {
                    return Err(OpcError::LimitExceeded(
                        "entry compression ratio exceeds limit",
                    ));
                }
                let payload = br.read_aligned_bytes(lu)?;
                crc_state = crc32_update(crc_state, payload);
                for &b in payload {
                    ring[win_pos] = b;
                    win_pos = (win_pos + 1) & WIN_MASK;
                }
                total_out = next_total;
            }
            1 | 2 => {
                let dyn_pair;
                let (lit_tbl, dist_tbl) = if btype == 1 {
                    match fixed_cache {
                        Some(ref pair) => pair,
                        None => fixed_cache.insert(build_fixed_tables()?),
                    }
                } else {
                    dyn_pair = build_dynamic_tables(&mut br)?;
                    &dyn_pair
                };

                loop {
                    let sym = lit_tbl.decode(&mut br)?;
                    match sym.cmp(&256) {
                        std::cmp::Ordering::Less => {
                            let next_total = total_out.checked_add(1).ok_or(
                                OpcError::LimitExceeded("entry uncompressed size overflow"),
                            )?;
                            if next_total > max_limit {
                                return Err(OpcError::LimitExceeded(
                                    "entry uncompressed size exceeds limit",
                                ));
                            }
                            if next_total > ratio_cap {
                                return Err(OpcError::LimitExceeded(
                                    "entry compression ratio exceeds limit",
                                ));
                            }
                            let b = sym as u8;
                            let idx = ((crc_state ^ (b as u32)) & 0xFF) as usize;
                            crc_state = (crc_state >> 8) ^ CRC32_LUT[idx];
                            ring[win_pos] = b;
                            win_pos = (win_pos + 1) & WIN_MASK;
                            total_out = next_total;
                        }
                        std::cmp::Ordering::Equal => break,
                        std::cmp::Ordering::Greater => {
                            let l_idx = (sym as usize) - 257;
                            if l_idx >= LEN_BASE.len() {
                                return Err(OpcError::CodecFailure("invalid length symbol"));
                            }
                            let copy_len = (LEN_BASE[l_idx] as usize)
                                + (br.read_bits(LEN_EXTRA[l_idx] as u32)? as usize);
                            let d_sym = dist_tbl.decode(&mut br)? as usize;
                            if d_sym >= DIST_BASE.len() {
                                return Err(OpcError::CodecFailure("invalid distance symbol"));
                            }
                            let dist = (DIST_BASE[d_sym] as usize)
                                + (br.read_bits(DIST_EXTRA[d_sym] as u32)? as usize);
                            if dist == 0 || dist > total_out || dist > WIN_SIZE {
                                return Err(OpcError::CodecFailure(
                                    "backreference distance out of bounds",
                                ));
                            }
                            let next_total =
                                total_out
                                    .checked_add(copy_len)
                                    .ok_or(OpcError::LimitExceeded(
                                        "entry uncompressed size overflow",
                                    ))?;
                            if next_total > max_limit {
                                return Err(OpcError::LimitExceeded(
                                    "entry uncompressed size exceeds limit",
                                ));
                            }
                            if next_total > ratio_cap {
                                return Err(OpcError::LimitExceeded(
                                    "entry compression ratio exceeds limit",
                                ));
                            }
                            for _ in 0..copy_len {
                                let src_idx = (win_pos + WIN_SIZE - dist) & WIN_MASK;
                                let b = ring[src_idx];
                                let idx = ((crc_state ^ (b as u32)) & 0xFF) as usize;
                                crc_state = (crc_state >> 8) ^ CRC32_LUT[idx];
                                ring[win_pos] = b;
                                win_pos = (win_pos + 1) & WIN_MASK;
                            }
                            total_out = next_total;
                        }
                    }
                }
            }
            _ => return Err(OpcError::CodecFailure("reserved deflate block type 3")),
        }

        if bfinal == 1 {
            break;
        }
    }

    Ok((total_out, !crc_state))
}
