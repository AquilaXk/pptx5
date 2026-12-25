//! Pure-Rust Multi-Format Raster Image Decoders (PNG, Baseline & Progressive JPEG,
//! GIF87a/89a LZW, Windows BMP, and Little/Big-Endian TIFF) with zero external crates
//! and 100% safe Rust for both native and `wasm32-unknown-unknown` targets.

use crate::png_codec::{decode_png_rgba, DecodedImage};
use pptx5_model::PackedRgba;
use pptx5_opc::zlib_decompress;
use std::f64::consts::PI;

pub fn decode_image_rgba(data: &[u8]) -> Option<DecodedImage> {
    decode_image_rgba_sized(data, 256)
}

/// Probes embedded horizontal physical resolution (DPI) from JPEG JFIF APP0, PNG `pHYs`,
/// or Windows BMP headers. Returns `None` when no valid resolution metadata is present.
pub fn probe_image_dpi(data: &[u8]) -> Option<u32> {
    if data.len() < 12 {
        return None;
    }
    // JPEG JFIF APP0 density (units: 1 = dots/inch, 2 = dots/cm)
    if data.starts_with(&[0xFF, 0xD8]) {
        let mut i = 2usize;
        while i + 4 <= data.len() && data[i] == 0xFF {
            let marker = data[i + 1];
            if marker == 0xDA || marker == 0xD9 {
                break;
            }
            let seg_len = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
            if seg_len < 2 || i + 2 + seg_len > data.len() {
                break;
            }
            if marker == 0xE0 && seg_len >= 16 && &data[i + 4..i + 9] == b"JFIF\0" {
                let units = data[i + 11];
                let x_den = u16::from_be_bytes([data[i + 12], data[i + 13]]) as f64;
                let dpi = match units {
                    1 => x_den,
                    2 => x_den * 2.54,
                    _ => 0.0,
                };
                if (16.0..=2400.0).contains(&dpi) {
                    return Some(dpi.round() as u32);
                }
            }
            i += 2 + seg_len;
        }
        return None;
    }
    // PNG pHYs chunk (unit == 1 => pixels per meter)
    if data.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]) {
        let mut pos = 8usize;
        while pos + 12 <= data.len() {
            let len = u32::from_be_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]])
                as usize;
            let ctype = &data[pos + 4..pos + 8];
            let start = pos + 8;
            let end = start.checked_add(len)?;
            if end + 4 > data.len() {
                break;
            }
            if ctype == b"pHYs" && len >= 9 {
                let px_per_m = u32::from_be_bytes([
                    data[start],
                    data[start + 1],
                    data[start + 2],
                    data[start + 3],
                ]) as f64;
                if data[start + 8] == 1 {
                    let dpi = px_per_m * 0.0254;
                    if (16.0..=2400.0).contains(&dpi) {
                        return Some(dpi.round() as u32);
                    }
                }
                return None;
            }
            if ctype == b"IDAT" || ctype == b"IEND" {
                break;
            }
            pos = end + 4;
        }
        return None;
    }
    // BMP DIB header biXPelsPerMeter at offset 38..42 (pixels per meter)
    if data.starts_with(b"BM") && data.len() >= 46 {
        let dib_sz = u32::from_le_bytes([data[14], data[15], data[16], data[17]]);
        if dib_sz >= 40 {
            let x_ppm = i32::from_le_bytes([data[38], data[39], data[40], data[41]]);
            if x_ppm > 0 {
                let dpi = (x_ppm as f64) * 0.0254;
                if (16.0..=2400.0).contains(&dpi) {
                    return Some(dpi.round() as u32);
                }
            }
        }
    }
    None
}

pub fn decode_image_rgba_sized(data: &[u8], target_max_px: u32) -> Option<DecodedImage> {
    if data.len() < 8 {
        return None;
    }
    if data.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]) {
        return decode_png_rgba(data).or_else(|| decode_png_extended(data));
    }
    if data.starts_with(&[0xFF, 0xD8]) {
        return decode_jpeg_rgba(data);
    }
    if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        return decode_gif_rgba(data);
    }
    if data.starts_with(b"BM") {
        return decode_bmp_rgba(data);
    }
    if data.starts_with(b"II*\0") || data.starts_with(b"MM\0*") {
        return decode_tiff_rgba(data);
    }
    if crate::vector_media::is_emf_magic(data) {
        return crate::vector_media::decode_emf_rgba_sized(data, target_max_px);
    }
    if crate::vector_media::is_wmf_magic(data) {
        return crate::vector_media::decode_wmf_rgba_sized(data, target_max_px);
    }
    if crate::vector_media::is_likely_svg(data) {
        return crate::vector_media::decode_svg_rgba_sized(data, target_max_px);
    }
    None
}

fn decode_png_extended(data: &[u8]) -> Option<DecodedImage> {
    let mut pos = 8usize;
    let mut width = 0u32;
    let mut height = 0u32;
    let mut bit_depth = 0u8;
    let mut color_type = 0u8;
    let mut interlace = 0u8;
    let mut plte: Vec<[u8; 3]> = Vec::new();
    let mut trns: Vec<u8> = Vec::new();
    let mut idat = Vec::new();

    while pos + 12 <= data.len() {
        let len =
            u32::from_be_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]) as usize;
        let ctype = &data[pos + 4..pos + 8];
        let start = pos + 8;
        let end = start.checked_add(len)?;
        if end + 4 > data.len() {
            return None;
        }
        let chunk = &data[start..end];
        match ctype {
            b"IHDR" if chunk.len() >= 13 => {
                width = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                height = u32::from_be_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
                bit_depth = chunk[8];
                color_type = chunk[9];
                interlace = chunk[12];
            }
            b"PLTE" => {
                for rgb in chunk.chunks_exact(3) {
                    plte.push([rgb[0], rgb[1], rgb[2]]);
                }
            }
            b"tRNS" => trns.extend_from_slice(chunk),
            b"IDAT" => idat.extend_from_slice(chunk),
            b"IEND" => break,
            _ => {}
        }
        pos = end + 4;
    }

    if width == 0
        || height == 0
        || interlace != 0
        || (width as usize)
            .checked_mul(height as usize)
            .map_or(true, |p| p > 50_000_000)
    {
        return None;
    }
    let channels: usize = match color_type {
        0 | 3 => 1,
        4 => 2,
        2 => 3,
        6 => 4,
        _ => return None,
    };
    let bits_per_pixel = (bit_depth as usize).checked_mul(channels)?;
    let stride = (width as usize).checked_mul(bits_per_pixel)?.div_ceil(8);
    let bpp = bits_per_pixel.div_ceil(8);
    let expected = (height as usize).checked_mul(stride + 1)?;
    let raw = zlib_decompress(&idat, expected + 4096).ok()?;
    if raw.len() < expected {
        return None;
    }

    let mut prev_row = vec![0u8; stride];
    let mut cur_row = vec![0u8; stride];
    let mut pixels = Vec::with_capacity((width as usize) * (height as usize));

    for y in 0..(height as usize) {
        let row_off = y * (stride + 1);
        let filter = raw[row_off];
        let src = &raw[row_off + 1..row_off + 1 + stride];
        for i in 0..stride {
            let a = if i >= bpp { cur_row[i - bpp] } else { 0 };
            let b = prev_row[i];
            let c = if i >= bpp { prev_row[i - bpp] } else { 0 };
            cur_row[i] = match filter {
                0 => src[i],
                1 => src[i].wrapping_add(a),
                2 => src[i].wrapping_add(b),
                3 => src[i].wrapping_add((((a as u16) + (b as u16)) >> 1) as u8),
                4 => {
                    let ai = a as i32;
                    let bi = b as i32;
                    let ci = c as i32;
                    let p = ai + bi - ci;
                    let pa = (p - ai).abs();
                    let pb = (p - bi).abs();
                    let pc = (p - ci).abs();
                    let pr = if pa <= pb && pa <= pc {
                        a
                    } else if pb <= pc {
                        b
                    } else {
                        c
                    };
                    src[i].wrapping_add(pr)
                }
                _ => return None,
            };
        }

        if bit_depth == 16 {
            match color_type {
                6 => {
                    for px in cur_row.chunks_exact(8) {
                        pixels.push(PackedRgba::new(px[0], px[2], px[4], px[6]));
                    }
                }
                2 => {
                    for px in cur_row.chunks_exact(6) {
                        pixels.push(PackedRgba::new(px[0], px[2], px[4], 255));
                    }
                }
                4 => {
                    for px in cur_row.chunks_exact(4) {
                        pixels.push(PackedRgba::new(px[0], px[0], px[0], px[2]));
                    }
                }
                0 => {
                    for px in cur_row.chunks_exact(2) {
                        pixels.push(PackedRgba::new(px[0], px[0], px[0], 255));
                    }
                }
                _ => return None,
            }
        } else if bit_depth == 1 || bit_depth == 2 || bit_depth == 4 {
            let mask = (1u8 << bit_depth) - 1;
            let max_val = mask as u32;
            for x in 0..(width as usize) {
                let bit_off = x * (bit_depth as usize);
                let byte = cur_row[bit_off / 8];
                let shift = 8 - (bit_depth as usize) - (bit_off % 8);
                let idx = ((byte >> shift) & mask) as usize;
                if color_type == 3 {
                    let rgb = plte.get(idx).copied().unwrap_or([0, 0, 0]);
                    let al = trns.get(idx).copied().unwrap_or(255);
                    pixels.push(PackedRgba::new(rgb[0], rgb[1], rgb[2], al));
                } else {
                    let g = (((idx as u32) * 255) / max_val.max(1)) as u8;
                    pixels.push(PackedRgba::new(g, g, g, 255));
                }
            }
        } else {
            return None;
        }
        std::mem::swap(&mut prev_row, &mut cur_row);
    }

    Some(DecodedImage {
        width,
        height,
        pixels,
    })
}

const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

#[derive(Clone, Default)]
struct JpegHuffTable {
    max_code: [i32; 17],
    val_offset: [i32; 17],
    values: Vec<u8>,
}

impl JpegHuffTable {
    fn build(counts: &[u8; 16], values: Vec<u8>) -> Self {
        let mut max_code = [-1i32; 17];
        let mut val_offset = [0i32; 17];
        let mut code = 0i32;
        let mut k = 0i32;
        for bits in 1..=16 {
            let cnt = counts[bits - 1] as i32;
            if cnt > 0 {
                val_offset[bits] = k - code;
                code += cnt;
                max_code[bits] = code - 1;
                k += cnt;
            } else {
                max_code[bits] = -1;
            }
            code <<= 1;
        }
        Self {
            max_code,
            val_offset,
            values,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct JpegCompInfo {
    id: u8,
    h_samp: usize,
    v_samp: usize,
    quant_idx: usize,
    blocks_w: usize,
    blocks_h: usize,
}

struct JpegBitReader<'a> {
    data: &'a [u8],
    pos: usize,
    bit_buf: u32,
    bit_cnt: u8,
    marker_hit: Option<u8>,
}

impl<'a> JpegBitReader<'a> {
    fn new(data: &'a [u8], start: usize) -> Self {
        Self {
            data,
            pos: start,
            bit_buf: 0,
            bit_cnt: 0,
            marker_hit: None,
        }
    }

    fn reset_on_restart(&mut self) {
        self.bit_buf = 0;
        self.bit_cnt = 0;
        if let Some(m) = self.marker_hit {
            if (0xD0..=0xD7).contains(&m) {
                self.marker_hit = None;
            }
        } else {
            while self.pos + 1 < self.data.len() {
                if self.data[self.pos] == 0xFF {
                    let next = self.data[self.pos + 1];
                    if next == 0xFF {
                        self.pos += 1;
                        continue;
                    }
                    self.pos += 2;
                    if (0xD0..=0xD7).contains(&next) {
                        break;
                    }
                } else {
                    self.pos += 1;
                }
            }
        }
    }

    fn next_bit(&mut self) -> Option<u32> {
        if self.bit_cnt == 0 {
            if self.marker_hit.is_some() {
                return Some(0);
            }
            if self.pos >= self.data.len() {
                return None;
            }
            let b = self.data[self.pos];
            self.pos += 1;
            if b == 0xFF {
                while self.pos < self.data.len() && self.data[self.pos] == 0xFF {
                    self.pos += 1;
                }
                if self.pos >= self.data.len() {
                    return None;
                }
                let m = self.data[self.pos];
                self.pos += 1;
                if m != 0x00 {
                    self.marker_hit = Some(m);
                    return Some(0);
                }
            }
            self.bit_buf = b as u32;
            self.bit_cnt = 8;
        }
        self.bit_cnt -= 1;
        Some((self.bit_buf >> self.bit_cnt) & 1)
    }

    fn read_bits(&mut self, count: u8) -> Option<u32> {
        let mut v = 0u32;
        for _ in 0..count {
            v = (v << 1) | self.next_bit()?;
        }
        Some(v)
    }

    fn decode_huff(&mut self, tbl: &JpegHuffTable) -> Option<u8> {
        let mut code = 0i32;
        for bits in 1..=16 {
            code = (code << 1) | (self.next_bit()? as i32);
            if code <= tbl.max_code[bits] {
                let idx = (code + tbl.val_offset[bits]) as usize;
                return tbl.values.get(idx).copied();
            }
        }
        None
    }
}

#[inline]
fn jpeg_extend(v: u32, bits: u8) -> i32 {
    if bits == 0 {
        return 0;
    }
    let vt = 1u32 << (bits - 1);
    if v < vt {
        (v as i32) - ((1i32 << bits) - 1)
    } else {
        v as i32
    }
}

fn idct_8x8(coeffs: &[i32; 64], quant: &[u16; 64], out: &mut [u8; 64]) {
    let mut cos_lut = [[0.0f64; 8]; 8];
    for (u, lut_row) in cos_lut.iter_mut().enumerate() {
        let cu = if u == 0 {
            1.0 / std::f64::consts::SQRT_2
        } else {
            1.0
        };
        for (x, cell) in lut_row.iter_mut().enumerate() {
            *cell = cu * (((2 * x + 1) * u) as f64 * PI / 16.0).cos();
        }
    }

    let mut dequant = [0.0f64; 64];
    let mut has_ac = false;
    for i in 0..64 {
        let v = (coeffs[i] as f64) * (quant[i] as f64);
        dequant[i] = v;
        if i > 0 && coeffs[i] != 0 {
            has_ac = true;
        }
    }
    if !has_ac {
        let dc_val = ((dequant[0] * 0.125 + 128.0).round() as i32).clamp(0, 255) as u8;
        out.fill(dc_val);
        return;
    }

    let mut tmp = [0.0f64; 64];
    for y in 0..8 {
        for x in 0..8 {
            let mut sum = 0.0;
            for u in 0..8 {
                sum += dequant[y * 8 + u] * cos_lut[u][x];
            }
            tmp[y * 8 + x] = sum * 0.5;
        }
    }
    for y in 0..8 {
        for x in 0..8 {
            let mut sum = 0.0;
            for v in 0..8 {
                sum += tmp[v * 8 + x] * cos_lut[v][y];
            }
            let sample = ((sum * 0.5 + 128.0).round() as i32).clamp(0, 255) as u8;
            out[y * 8 + x] = sample;
        }
    }
}

fn refine_ac_coeff(reader: &mut JpegBitReader<'_>, coeff: &mut i32, bit: i32) -> Option<()> {
    if *coeff != 0 {
        let b = reader.next_bit()?;
        if b != 0 {
            if *coeff > 0 {
                *coeff += bit;
            } else {
                *coeff -= bit;
            }
        }
    }
    Some(())
}

pub fn decode_jpeg_rgba(data: &[u8]) -> Option<DecodedImage> {
    if data.len() < 4 || data[0] != 0xFF || data[1] != 0xD8 {
        return None;
    }
    let mut pos = 2usize;
    let mut width = 0usize;
    let mut height = 0usize;
    let mut progressive = false;
    let mut comps: Vec<JpegCompInfo> = Vec::new();
    let mut quants = [[1u16; 64]; 4];
    let mut dc_huff: [Option<JpegHuffTable>; 4] = [None, None, None, None];
    let mut ac_huff: [Option<JpegHuffTable>; 4] = [None, None, None, None];
    let mut restart_interval = 0usize;
    let mut adobe_transform: Option<u8> = None;
    let mut coeff_planes: Vec<Vec<[i32; 64]>> = Vec::new();
    let mut max_h = 1usize;
    let mut max_v = 1usize;
    let mut mcu_cols = 0usize;
    let mut mcu_rows = 0usize;

    while pos + 1 < data.len() {
        while pos < data.len() && data[pos] != 0xFF {
            pos += 1;
        }
        while pos < data.len() && data[pos] == 0xFF {
            pos += 1;
        }
        if pos >= data.len() {
            break;
        }
        let marker = data[pos];
        pos += 1;
        if marker == 0xD9 {
            break;
        }
        if marker == 0xD8 || (0xD0..=0xD7).contains(&marker) || marker == 0x01 {
            continue;
        }
        if pos + 2 > data.len() {
            break;
        }
        let seg_len = u16::from_be_bytes([data[pos], data[pos + 1]]) as usize;
        if seg_len < 2 || pos + seg_len > data.len() {
            break;
        }
        let seg = &data[pos + 2..pos + seg_len];
        pos += seg_len;

        match marker {
            0xDB => {
                let mut sp = 0usize;
                while sp < seg.len() {
                    let pq = seg[sp] >> 4;
                    let tq = (seg[sp] & 0x0F) as usize;
                    sp += 1;
                    if tq >= 4 {
                        return None;
                    }
                    if pq == 0 {
                        if sp + 64 > seg.len() {
                            return None;
                        }
                        for i in 0..64 {
                            quants[tq][ZIGZAG[i]] = seg[sp + i] as u16;
                        }
                        sp += 64;
                    } else {
                        if sp + 128 > seg.len() {
                            return None;
                        }
                        for i in 0..64 {
                            quants[tq][ZIGZAG[i]] =
                                u16::from_be_bytes([seg[sp + i * 2], seg[sp + i * 2 + 1]]);
                        }
                        sp += 128;
                    }
                }
            }
            0xC4 => {
                let mut sp = 0usize;
                while sp + 17 <= seg.len() {
                    let tc = seg[sp] >> 4;
                    let th = (seg[sp] & 0x0F) as usize;
                    sp += 1;
                    if th >= 4 {
                        return None;
                    }
                    let mut counts = [0u8; 16];
                    counts.copy_from_slice(&seg[sp..sp + 16]);
                    sp += 16;
                    let total: usize = counts.iter().map(|&c| c as usize).sum();
                    if sp + total > seg.len() {
                        return None;
                    }
                    let vals = seg[sp..sp + total].to_vec();
                    sp += total;
                    let tbl = JpegHuffTable::build(&counts, vals);
                    if tc == 0 {
                        dc_huff[th] = Some(tbl);
                    } else {
                        ac_huff[th] = Some(tbl);
                    }
                }
            }
            0xDD if seg.len() >= 2 => {
                restart_interval = u16::from_be_bytes([seg[0], seg[1]]) as usize;
            }
            0xEE if seg.len() >= 12 && &seg[..5] == b"Adobe" => {
                adobe_transform = Some(seg[11]);
            }
            0xC0..=0xC2 => {
                if seg.len() < 6 {
                    return None;
                }
                progressive = marker == 0xC2;
                let precision = seg[0];
                if precision != 8 {
                    return None;
                }
                height = u16::from_be_bytes([seg[1], seg[2]]) as usize;
                width = u16::from_be_bytes([seg[3], seg[4]]) as usize;
                let ncomp = seg[5] as usize;
                if width == 0
                    || height == 0
                    || width.checked_mul(height).map_or(true, |p| p > 50_000_000)
                    || !(1..=4).contains(&ncomp)
                    || seg.len() < 6 + ncomp * 3
                {
                    return None;
                }
                comps.clear();
                max_h = 1;
                max_v = 1;
                for i in 0..ncomp {
                    let cid = seg[6 + i * 3];
                    let hv = seg[6 + i * 3 + 1];
                    let h = ((hv >> 4) & 0x0F) as usize;
                    let v = (hv & 0x0F) as usize;
                    let q = (seg[6 + i * 3 + 2] & 0x0F) as usize;
                    if h == 0 || v == 0 || q >= 4 {
                        return None;
                    }
                    max_h = max_h.max(h);
                    max_v = max_v.max(v);
                    comps.push(JpegCompInfo {
                        id: cid,
                        h_samp: h,
                        v_samp: v,
                        quant_idx: q,
                        blocks_w: 0,
                        blocks_h: 0,
                    });
                }
                let mcu_px_w = max_h * 8;
                let mcu_px_h = max_v * 8;
                mcu_cols = width.div_ceil(mcu_px_w);
                mcu_rows = height.div_ceil(mcu_px_h);
                coeff_planes.clear();
                for c in &mut comps {
                    c.blocks_w = mcu_cols * c.h_samp;
                    c.blocks_h = mcu_rows * c.v_samp;
                    coeff_planes.push(vec![[0i32; 64]; c.blocks_w * c.blocks_h]);
                }
            }
            0xDA => {
                if comps.is_empty() || seg.is_empty() {
                    return None;
                }
                let ns = seg[0] as usize;
                if ns == 0 || ns > comps.len() || seg.len() < 1 + ns * 2 + 3 {
                    return None;
                }
                let mut scan_comps: Vec<(usize, usize, usize)> = Vec::with_capacity(ns);
                for i in 0..ns {
                    let cid = seg[1 + i * 2];
                    let td_ta = seg[1 + i * 2 + 1];
                    let td = ((td_ta >> 4) & 0x0F) as usize;
                    let ta = (td_ta & 0x0F) as usize;
                    let c_idx = comps.iter().position(|c| c.id == cid)?;
                    scan_comps.push((c_idx, td.min(3), ta.min(3)));
                }
                let ss = seg[1 + ns * 2] as usize;
                let se = seg[1 + ns * 2 + 1] as usize;
                let ah_al = seg[1 + ns * 2 + 2];
                let ah = (ah_al >> 4) & 0x0F;
                let al = ah_al & 0x0F;

                let mut reader = JpegBitReader::new(data, pos);
                let mut dc_preds = [0i32; 4];
                let mut mcu_counter = 0usize;
                let mut eob_run = 0usize;

                if !progressive {
                    if ns == 1 {
                        let (c_idx, td, ta) = scan_comps[0];
                        let dc_t = dc_huff[td].as_ref()?;
                        let ac_t = ac_huff[ta].as_ref()?;
                        let bw = comps[c_idx].blocks_w;
                        let used_bw = (width * comps[c_idx].h_samp).div_ceil(max_h).div_ceil(8);
                        let used_bh = (height * comps[c_idx].v_samp).div_ceil(max_v).div_ceil(8);
                        for by in 0..used_bh {
                            for bx in 0..used_bw {
                                if restart_interval > 0
                                    && mcu_counter > 0
                                    && mcu_counter % restart_interval == 0
                                {
                                    reader.reset_on_restart();
                                    dc_preds = [0; 4];
                                }
                                decode_baseline_block(
                                    &mut reader,
                                    dc_t,
                                    ac_t,
                                    &mut dc_preds[c_idx],
                                    &mut coeff_planes[c_idx][by * bw + bx],
                                )?;
                                mcu_counter += 1;
                            }
                        }
                    } else {
                        for my in 0..mcu_rows {
                            for mx in 0..mcu_cols {
                                if restart_interval > 0
                                    && mcu_counter > 0
                                    && mcu_counter % restart_interval == 0
                                {
                                    reader.reset_on_restart();
                                    dc_preds = [0; 4];
                                }
                                for &(c_idx, td, ta) in &scan_comps {
                                    let dc_t = dc_huff[td].as_ref()?;
                                    let ac_t = ac_huff[ta].as_ref()?;
                                    let hs = comps[c_idx].h_samp;
                                    let vs = comps[c_idx].v_samp;
                                    let bw = comps[c_idx].blocks_w;
                                    for vy in 0..vs {
                                        for hx in 0..hs {
                                            let bx = mx * hs + hx;
                                            let by = my * vs + vy;
                                            decode_baseline_block(
                                                &mut reader,
                                                dc_t,
                                                ac_t,
                                                &mut dc_preds[c_idx],
                                                &mut coeff_planes[c_idx][by * bw + bx],
                                            )?;
                                        }
                                    }
                                }
                                mcu_counter += 1;
                            }
                        }
                    }
                } else if ss == 0 && se == 0 {
                    if ns == 1 {
                        let (c_idx, td, _) = scan_comps[0];
                        let bw = comps[c_idx].blocks_w;
                        let used_bw = (width * comps[c_idx].h_samp).div_ceil(max_h).div_ceil(8);
                        let used_bh = (height * comps[c_idx].v_samp).div_ceil(max_v).div_ceil(8);
                        for by in 0..used_bh {
                            for bx in 0..used_bw {
                                if restart_interval > 0
                                    && mcu_counter > 0
                                    && mcu_counter % restart_interval == 0
                                {
                                    reader.reset_on_restart();
                                    dc_preds = [0; 4];
                                }
                                let blk = &mut coeff_planes[c_idx][by * bw + bx];
                                if ah == 0 {
                                    let dc_t = dc_huff[td].as_ref()?;
                                    let s = reader.decode_huff(dc_t)?;
                                    let diff = if s > 0 {
                                        jpeg_extend(reader.read_bits(s)?, s)
                                    } else {
                                        0
                                    };
                                    dc_preds[c_idx] += diff;
                                    blk[0] = dc_preds[c_idx] << al;
                                } else if reader.next_bit()? != 0 {
                                    blk[0] |= 1i32 << al;
                                }
                                mcu_counter += 1;
                            }
                        }
                    } else {
                        for my in 0..mcu_rows {
                            for mx in 0..mcu_cols {
                                if restart_interval > 0
                                    && mcu_counter > 0
                                    && mcu_counter % restart_interval == 0
                                {
                                    reader.reset_on_restart();
                                    dc_preds = [0; 4];
                                }
                                for &(c_idx, td, _) in &scan_comps {
                                    let hs = comps[c_idx].h_samp;
                                    let vs = comps[c_idx].v_samp;
                                    let bw = comps[c_idx].blocks_w;
                                    for vy in 0..vs {
                                        for hx in 0..hs {
                                            let blk = &mut coeff_planes[c_idx]
                                                [(my * vs + vy) * bw + (mx * hs + hx)];
                                            if ah == 0 {
                                                let dc_t = dc_huff[td].as_ref()?;
                                                let s = reader.decode_huff(dc_t)?;
                                                let diff = if s > 0 {
                                                    jpeg_extend(reader.read_bits(s)?, s)
                                                } else {
                                                    0
                                                };
                                                dc_preds[c_idx] += diff;
                                                blk[0] = dc_preds[c_idx] << al;
                                            } else if reader.next_bit()? != 0 {
                                                blk[0] |= 1i32 << al;
                                            }
                                        }
                                    }
                                }
                                mcu_counter += 1;
                            }
                        }
                    }
                } else if ns == 1 {
                    let (c_idx, _, ta) = scan_comps[0];
                    let ac_t = ac_huff[ta].as_ref()?;
                    let bw = comps[c_idx].blocks_w;
                    let used_bw = (width * comps[c_idx].h_samp).div_ceil(max_h).div_ceil(8);
                    let used_bh = (height * comps[c_idx].v_samp).div_ceil(max_v).div_ceil(8);
                    let bit = 1i32 << al;
                    for by in 0..used_bh {
                        for bx in 0..used_bw {
                            if restart_interval > 0
                                && mcu_counter > 0
                                && mcu_counter % restart_interval == 0
                            {
                                reader.reset_on_restart();
                                eob_run = 0;
                            }
                            let blk = &mut coeff_planes[c_idx][by * bw + bx];
                            if ah == 0 {
                                if eob_run > 0 {
                                    eob_run -= 1;
                                } else {
                                    let mut k = ss;
                                    while k <= se.min(63) {
                                        let rs = reader.decode_huff(ac_t)?;
                                        let r = (rs >> 4) as usize;
                                        let s = rs & 0x0F;
                                        if s == 0 {
                                            if r == 15 {
                                                k += 16;
                                                continue;
                                            }
                                            eob_run = 1usize << r;
                                            if r > 0 {
                                                eob_run += reader.read_bits(r as u8)? as usize;
                                            }
                                            eob_run -= 1;
                                            break;
                                        }
                                        k += r;
                                        if k <= se.min(63) {
                                            blk[ZIGZAG[k]] =
                                                jpeg_extend(reader.read_bits(s)?, s) << al;
                                        }
                                        k += 1;
                                    }
                                }
                            } else if eob_run > 0 {
                                for k in ss..=se.min(63) {
                                    refine_ac_coeff(&mut reader, &mut blk[ZIGZAG[k]], bit)?;
                                }
                                eob_run -= 1;
                            } else {
                                let mut k = ss;
                                while k <= se.min(63) {
                                    let rs = reader.decode_huff(ac_t)?;
                                    let mut r = (rs >> 4) as usize;
                                    let s = rs & 0x0F;
                                    let mut new_val = 0i32;
                                    if s == 1 {
                                        new_val = if reader.next_bit()? != 0 { bit } else { -bit };
                                    } else if s == 0 && r < 15 {
                                        eob_run = 1usize << r;
                                        if r > 0 {
                                            eob_run += reader.read_bits(r as u8)? as usize;
                                        }
                                        while k <= se.min(63) {
                                            refine_ac_coeff(&mut reader, &mut blk[ZIGZAG[k]], bit)?;
                                            k += 1;
                                        }
                                        eob_run -= 1;
                                        break;
                                    }
                                    while k <= se.min(63) {
                                        let c_ref = &mut blk[ZIGZAG[k]];
                                        if *c_ref != 0 {
                                            refine_ac_coeff(&mut reader, c_ref, bit)?;
                                        } else if r > 0 {
                                            r -= 1;
                                        } else {
                                            *c_ref = new_val;
                                            k += 1;
                                            break;
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            mcu_counter += 1;
                        }
                    }
                }

                pos = reader.pos;
                if let Some(m) = reader.marker_hit {
                    if m == 0xD9 {
                        break;
                    }
                    pos = pos.saturating_sub(2);
                }
            }
            _ => {}
        }
    }

    if width == 0 || height == 0 || comps.is_empty() {
        return None;
    }

    let mut sample_planes: Vec<Vec<u8>> = Vec::with_capacity(comps.len());
    for (ci, c) in comps.iter().enumerate() {
        let pw = c.blocks_w * 8;
        let ph = c.blocks_h * 8;
        let mut plane = vec![0u8; pw * ph];
        let mut blk_px = [0u8; 64];
        let q = &quants[c.quant_idx];
        for by in 0..c.blocks_h {
            for bx in 0..c.blocks_w {
                idct_8x8(&coeff_planes[ci][by * c.blocks_w + bx], q, &mut blk_px);
                for yy in 0..8 {
                    let dst_off = (by * 8 + yy) * pw + bx * 8;
                    plane[dst_off..dst_off + 8].copy_from_slice(&blk_px[yy * 8..yy * 8 + 8]);
                }
            }
        }
        sample_planes.push(plane);
    }

    let is_rgb = comps.len() == 3
        && (adobe_transform == Some(0)
            || (comps[0].id == b'R' && comps[1].id == b'G' && comps[2].id == b'B'));
    let mut pixels = Vec::with_capacity(width * height);

    for y in 0..height {
        for x in 0..width {
            let mut ch = [0u8; 4];
            for (ci, c) in comps.iter().enumerate() {
                let cx = (x * c.h_samp) / max_h;
                let cy = (y * c.v_samp) / max_v;
                let pw = c.blocks_w * 8;
                ch[ci] = sample_planes[ci][cy * pw + cx];
            }
            let (r, g, b) = if comps.len() == 1 {
                (ch[0], ch[0], ch[0])
            } else if comps.len() == 3 && is_rgb {
                (ch[0], ch[1], ch[2])
            } else if comps.len() == 3 {
                let yv = ch[0] as f64;
                let cb = (ch[1] as f64) - 128.0;
                let cr = (ch[2] as f64) - 128.0;
                let rf = (yv + 1.402 * cr).round().clamp(0.0, 255.0) as u8;
                let gf = (yv - 0.344136 * cb - 0.714136 * cr)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                let bf = (yv + 1.772 * cb).round().clamp(0.0, 255.0) as u8;
                (rf, gf, bf)
            } else {
                let (c_val, m_val, y_val, k_val) = if adobe_transform == Some(2) {
                    let yv = ch[0] as f64;
                    let cb = (ch[1] as f64) - 128.0;
                    let cr = (ch[2] as f64) - 128.0;
                    let rf = (yv + 1.402 * cr).clamp(0.0, 255.0);
                    let gf = (yv - 0.344136 * cb - 0.714136 * cr).clamp(0.0, 255.0);
                    let bf = (yv + 1.772 * cb).clamp(0.0, 255.0);
                    (255.0 - rf, 255.0 - gf, 255.0 - bf, 255.0 - (ch[3] as f64))
                } else {
                    (
                        255.0 - ch[0] as f64,
                        255.0 - ch[1] as f64,
                        255.0 - ch[2] as f64,
                        255.0 - ch[3] as f64,
                    )
                };
                let kf = 1.0 - (k_val / 255.0);
                let rf = ((255.0 - c_val) * kf).round().clamp(0.0, 255.0) as u8;
                let gf = ((255.0 - m_val) * kf).round().clamp(0.0, 255.0) as u8;
                let bf = ((255.0 - y_val) * kf).round().clamp(0.0, 255.0) as u8;
                (rf, gf, bf)
            };
            pixels.push(PackedRgba::new(r, g, b, 255));
        }
    }

    Some(DecodedImage {
        width: width as u32,
        height: height as u32,
        pixels,
    })
}

fn decode_baseline_block(
    reader: &mut JpegBitReader<'_>,
    dc_t: &JpegHuffTable,
    ac_t: &JpegHuffTable,
    dc_pred: &mut i32,
    block: &mut [i32; 64],
) -> Option<()> {
    let s = reader.decode_huff(dc_t)?;
    let diff = if s > 0 {
        jpeg_extend(reader.read_bits(s)?, s)
    } else {
        0
    };
    *dc_pred += diff;
    block[0] = *dc_pred;

    let mut k = 1usize;
    while k < 64 {
        let rs = reader.decode_huff(ac_t)?;
        let r = (rs >> 4) as usize;
        let s = rs & 0x0F;
        if s == 0 {
            if r == 15 {
                k += 16;
                continue;
            }
            break;
        }
        k += r;
        if k < 64 {
            block[ZIGZAG[k]] = jpeg_extend(reader.read_bits(s)?, s);
        }
        k += 1;
    }
    Some(())
}

pub fn decode_bmp_rgba(data: &[u8]) -> Option<DecodedImage> {
    if data.len() < 26 || &data[0..2] != b"BM" {
        return None;
    }
    let pixel_offset = u32::from_le_bytes([data[10], data[11], data[12], data[13]]) as usize;
    let dib_size = u32::from_le_bytes([data[14], data[15], data[16], data[17]]) as usize;
    if dib_size < 12 || 14 + dib_size > data.len() {
        return None;
    }

    let (width, height_signed, bpp, compression, clr_used) = if dib_size == 12 {
        let w = u16::from_le_bytes([data[18], data[19]]) as i32;
        let h = u16::from_le_bytes([data[20], data[21]]) as i32;
        let b = u16::from_le_bytes([data[24], data[25]]);
        (w, h, b, 0u32, 0usize)
    } else {
        if data.len() < 54 {
            return None;
        }
        let w = i32::from_le_bytes([data[18], data[19], data[20], data[21]]);
        let h = i32::from_le_bytes([data[22], data[23], data[24], data[25]]);
        let b = u16::from_le_bytes([data[28], data[29]]);
        let comp = u32::from_le_bytes([data[30], data[31], data[32], data[33]]);
        let cu = u32::from_le_bytes([data[46], data[47], data[48], data[49]]) as usize;
        (w, h, b, comp, cu)
    };

    if width <= 0 || height_signed == 0 || (compression != 0 && compression != 3) {
        return None;
    }
    let top_down = height_signed < 0;
    let w = width as usize;
    let h = height_signed.unsigned_abs() as usize;
    if w.checked_mul(h).map_or(true, |p| p > 50_000_000) {
        return None;
    }

    let mut palette: Vec<[u8; 3]> = Vec::new();
    if bpp <= 8 {
        if clr_used > 256 {
            return None;
        }
        let pal_start = 14 + dib_size;
        let entry_sz = if dib_size == 12 { 3 } else { 4 };
        let max_pal = 1usize << bpp;
        let count = if clr_used > 0 {
            clr_used.min(max_pal)
        } else {
            max_pal
        };
        for i in 0..count {
            let off = pal_start + i * entry_sz;
            if off + entry_sz <= data.len() {
                palette.push([data[off + 2], data[off + 1], data[off]]);
            }
        }
    }

    let row_stride = (w * (bpp as usize)).div_ceil(32) * 4;
    if pixel_offset.checked_add(row_stride.checked_mul(h)?)? > data.len() {
        return None;
    }

    let mut pixels = vec![PackedRgba::TRANSPARENT; w * h];
    for row in 0..h {
        let dst_y = if top_down { row } else { h - 1 - row };
        let src = &data[pixel_offset + row * row_stride..pixel_offset + (row + 1) * row_stride];
        for x in 0..w {
            let px = match bpp {
                32 => {
                    let b = src[x * 4];
                    let g = src[x * 4 + 1];
                    let r = src[x * 4 + 2];
                    let a = src[x * 4 + 3];
                    PackedRgba::new(r, g, b, if a == 0 && compression == 0 { 255 } else { a })
                }
                24 => PackedRgba::new(src[x * 3 + 2], src[x * 3 + 1], src[x * 3], 255),
                16 => {
                    let v = u16::from_le_bytes([src[x * 2], src[x * 2 + 1]]);
                    let r = (((v >> 10) & 0x1F) as u32 * 255 / 31) as u8;
                    let g = (((v >> 5) & 0x1F) as u32 * 255 / 31) as u8;
                    let b = ((v & 0x1F) as u32 * 255 / 31) as u8;
                    PackedRgba::new(r, g, b, 255)
                }
                8 => {
                    let rgb = palette.get(src[x] as usize).copied().unwrap_or([0, 0, 0]);
                    PackedRgba::new(rgb[0], rgb[1], rgb[2], 255)
                }
                4 => {
                    let idx = if x & 1 == 0 {
                        src[x / 2] >> 4
                    } else {
                        src[x / 2] & 0x0F
                    };
                    let rgb = palette.get(idx as usize).copied().unwrap_or([0, 0, 0]);
                    PackedRgba::new(rgb[0], rgb[1], rgb[2], 255)
                }
                1 => {
                    let idx = (src[x / 8] >> (7 - (x & 7))) & 1;
                    let rgb = palette.get(idx as usize).copied().unwrap_or([0, 0, 0]);
                    PackedRgba::new(rgb[0], rgb[1], rgb[2], 255)
                }
                _ => return None,
            };
            pixels[dst_y * w + x] = px;
        }
    }

    Some(DecodedImage {
        width: w as u32,
        height: h as u32,
        pixels,
    })
}

pub fn decode_gif_rgba(data: &[u8]) -> Option<DecodedImage> {
    if data.len() < 13 || (!data.starts_with(b"GIF87a") && !data.starts_with(b"GIF89a")) {
        return None;
    }
    let screen_w = u16::from_le_bytes([data[6], data[7]]) as usize;
    let screen_h = u16::from_le_bytes([data[8], data[9]]) as usize;
    if screen_w == 0
        || screen_h == 0
        || screen_w
            .checked_mul(screen_h)
            .map_or(true, |p| p > 50_000_000)
    {
        return None;
    }
    let packed = data[10];
    let mut pos = 13usize;
    let mut global_ct: Vec<[u8; 3]> = Vec::new();
    if (packed & 0x80) != 0 {
        let gct_len = 1usize << ((packed & 0x07) + 1);
        if pos + gct_len * 3 > data.len() {
            return None;
        }
        for i in 0..gct_len {
            global_ct.push([
                data[pos + i * 3],
                data[pos + i * 3 + 1],
                data[pos + i * 3 + 2],
            ]);
        }
        pos += gct_len * 3;
    }

    let mut transparent_idx: Option<u8> = None;
    let mut canvas = vec![PackedRgba::TRANSPARENT; screen_w * screen_h];

    while pos < data.len() {
        let introducer = data[pos];
        pos += 1;
        match introducer {
            0x3B => break,
            0x21 => {
                if pos >= data.len() {
                    break;
                }
                let ext_label = data[pos];
                pos += 1;
                if ext_label == 0xF9 && pos + 5 <= data.len() && data[pos] == 4 {
                    let gce_packed = data[pos + 1];
                    let tidx = data[pos + 4];
                    transparent_idx = if (gce_packed & 0x01) != 0 {
                        Some(tidx)
                    } else {
                        None
                    };
                }
                while pos < data.len() {
                    let sub_len = data[pos] as usize;
                    pos += 1;
                    if sub_len == 0 {
                        break;
                    }
                    pos = pos.saturating_add(sub_len);
                }
            }
            0x2C => {
                if pos + 9 > data.len() {
                    return None;
                }
                let left = u16::from_le_bytes([data[pos], data[pos + 1]]) as usize;
                let top = u16::from_le_bytes([data[pos + 2], data[pos + 3]]) as usize;
                let iw = u16::from_le_bytes([data[pos + 4], data[pos + 5]]) as usize;
                let ih = u16::from_le_bytes([data[pos + 6], data[pos + 7]]) as usize;
                let ipacked = data[pos + 8];
                pos += 9;

                let mut local_ct: Vec<[u8; 3]> = Vec::new();
                if (ipacked & 0x80) != 0 {
                    let lct_len = 1usize << ((ipacked & 0x07) + 1);
                    if pos + lct_len * 3 > data.len() {
                        return None;
                    }
                    for i in 0..lct_len {
                        local_ct.push([
                            data[pos + i * 3],
                            data[pos + i * 3 + 1],
                            data[pos + i * 3 + 2],
                        ]);
                    }
                    pos += lct_len * 3;
                }
                let active_ct = if !local_ct.is_empty() {
                    &local_ct
                } else {
                    &global_ct
                };
                if pos >= data.len() {
                    return None;
                }
                let min_code_size = data[pos] as usize;
                pos += 1;
                let mut lzw_stream = Vec::new();
                while pos < data.len() {
                    let sub_len = data[pos] as usize;
                    pos += 1;
                    if sub_len == 0 {
                        break;
                    }
                    if pos + sub_len > data.len() {
                        return None;
                    }
                    lzw_stream.extend_from_slice(&data[pos..pos + sub_len]);
                    pos += sub_len;
                }
                let indices = gif_lzw_decode(&lzw_stream, min_code_size, iw * ih)?;
                let interlaced = (ipacked & 0x40) != 0;
                let mut src_row_idx = 0usize;
                let passes: &[(usize, usize)] = if interlaced {
                    &[(0, 8), (4, 8), (2, 4), (1, 2)]
                } else {
                    &[(0, 1)]
                };
                for &(start_y, step_y) in passes {
                    let mut y = start_y;
                    while y < ih && src_row_idx < ih {
                        let dst_y = top + y;
                        if dst_y < screen_h {
                            for x in 0..iw {
                                let dst_x = left + x;
                                let idx = indices.get(src_row_idx * iw + x).copied().unwrap_or(0);
                                if dst_x < screen_w && Some(idx) != transparent_idx {
                                    let rgb =
                                        active_ct.get(idx as usize).copied().unwrap_or([0, 0, 0]);
                                    canvas[dst_y * screen_w + dst_x] =
                                        PackedRgba::new(rgb[0], rgb[1], rgb[2], 255);
                                }
                            }
                        }
                        src_row_idx += 1;
                        y += step_y;
                    }
                }
                break;
            }
            _ => break,
        }
    }

    Some(DecodedImage {
        width: screen_w as u32,
        height: screen_h as u32,
        pixels: canvas,
    })
}

fn gif_lzw_decode(stream: &[u8], min_code_size: usize, expected_len: usize) -> Option<Vec<u8>> {
    if !(2..=11).contains(&min_code_size) {
        return None;
    }
    let clear_code = 1usize << min_code_size;
    let end_code = clear_code + 1;
    let mut code_size = min_code_size + 1;
    let mut next_code = end_code + 1;
    let mut prefix = vec![0u16; 4096];
    let mut suffix = vec![0u8; 4096];
    for (i, slot) in suffix.iter_mut().enumerate().take(clear_code) {
        *slot = i as u8;
    }

    let mut out = Vec::with_capacity(expected_len);
    let mut bit_pos = 0usize;
    let total_bits = stream.len() * 8;
    let mut prev_code: Option<usize> = None;
    let mut stack = Vec::with_capacity(4096);

    while bit_pos + code_size <= total_bits && out.len() < expected_len {
        let mut code = 0usize;
        for b in 0..code_size {
            let bp = bit_pos + b;
            let bit = ((stream[bp >> 3] >> (bp & 7)) & 1) as usize;
            code |= bit << b;
        }
        bit_pos += code_size;

        if code == clear_code {
            code_size = min_code_size + 1;
            next_code = end_code + 1;
            prev_code = None;
            continue;
        }
        if code == end_code {
            break;
        }

        stack.clear();
        let first_byte: u8;
        if code < next_code {
            let mut cur = code;
            while cur > end_code {
                stack.push(suffix[cur]);
                cur = prefix[cur] as usize;
            }
            if cur >= clear_code {
                break;
            }
            first_byte = suffix[cur];
            stack.push(first_byte);
        } else if code == next_code {
            let p = prev_code?;
            let mut cur = p;
            while cur > end_code {
                stack.push(suffix[cur]);
                cur = prefix[cur] as usize;
            }
            first_byte = suffix[cur];
            stack.insert(0, first_byte);
            stack.push(first_byte);
        } else {
            break;
        }

        for &b in stack.iter().rev() {
            if out.len() < expected_len {
                out.push(b);
            }
        }

        if let Some(p) = prev_code {
            if next_code < 4096 {
                prefix[next_code] = p as u16;
                suffix[next_code] = first_byte;
                next_code += 1;
                if next_code == (1usize << code_size) && code_size < 12 {
                    code_size += 1;
                }
            }
        }
        prev_code = Some(code);
    }

    Some(out)
}

pub fn decode_tiff_rgba(data: &[u8]) -> Option<DecodedImage> {
    if data.len() < 8 {
        return None;
    }
    let le = if data.starts_with(b"II*\0") {
        true
    } else if data.starts_with(b"MM\0*") {
        false
    } else {
        return None;
    };
    let r16 = |off: usize| -> Option<u16> {
        let s = data.get(off..off + 2)?;
        Some(if le {
            u16::from_le_bytes([s[0], s[1]])
        } else {
            u16::from_be_bytes([s[0], s[1]])
        })
    };
    let r32 = |off: usize| -> Option<u32> {
        let s = data.get(off..off + 4)?;
        Some(if le {
            u32::from_le_bytes([s[0], s[1], s[2], s[3]])
        } else {
            u32::from_be_bytes([s[0], s[1], s[2], s[3]])
        })
    };

    let ifd_off = r32(4)? as usize;
    let entry_cnt = r16(ifd_off)? as usize;
    if entry_cnt > 4_096 {
        return None;
    }
    let mut width = 0usize;
    let mut height = 0usize;
    let mut compression = 1u32;
    let mut photometric = 2u32;
    let mut samples_per_pixel = 1usize;
    let mut rows_per_strip = usize::MAX;
    let mut strip_offsets: Vec<usize> = Vec::new();
    let mut strip_bytes: Vec<usize> = Vec::new();

    let read_int_list = |typ: u16, cnt: usize, val_off: usize| -> Option<Vec<usize>> {
        if cnt > 65_536 {
            return None;
        }
        let mut out = Vec::with_capacity(cnt);
        let elem_sz = match typ {
            1 => 1,
            3 => 2,
            4 => 4,
            _ => return None,
        };
        let base = if cnt * elem_sz <= 4 {
            val_off
        } else {
            r32(val_off)? as usize
        };
        for i in 0..cnt {
            let p = base + i * elem_sz;
            let v = match typ {
                1 => *data.get(p)? as usize,
                3 => r16(p)? as usize,
                4 => r32(p)? as usize,
                _ => return None,
            };
            out.push(v);
        }
        Some(out)
    };

    for i in 0..entry_cnt {
        let e = ifd_off + 2 + i * 12;
        let tag = r16(e)?;
        let typ = r16(e + 2)?;
        let cnt = r32(e + 4)? as usize;
        let vals = read_int_list(typ, cnt, e + 8);
        match tag {
            256 => width = vals?.first().copied()?,
            257 => height = vals?.first().copied()?,
            259 => compression = vals?.first().copied()? as u32,
            262 => photometric = vals?.first().copied()? as u32,
            273 => strip_offsets = vals?,
            277 => samples_per_pixel = vals?.first().copied()?,
            278 => rows_per_strip = vals?.first().copied()?,
            279 => strip_bytes = vals?,
            _ => {}
        }
    }

    if width == 0
        || height == 0
        || strip_offsets.is_empty()
        || !(1..=8).contains(&samples_per_pixel)
        || width.checked_mul(height).map_or(true, |p| p > 50_000_000)
    {
        return None;
    }
    if rows_per_strip == 0 || rows_per_strip > height {
        rows_per_strip = height;
    }

    let mut raw_bytes = Vec::with_capacity(width * height * samples_per_pixel);
    for (si, &off) in strip_offsets.iter().enumerate() {
        let rows_in = height
            .saturating_sub(si * rows_per_strip)
            .min(rows_per_strip);
        let expected_strip = rows_in * width * samples_per_pixel;
        let len = strip_bytes.get(si).copied().unwrap_or(expected_strip);
        let slice = data.get(off..off.checked_add(len)?)?;
        match compression {
            1 => raw_bytes.extend_from_slice(slice),
            8 | 32946 => {
                let dec = zlib_decompress(slice, expected_strip + 4096).ok()?;
                raw_bytes.extend_from_slice(&dec);
            }
            32773 => {
                let mut sp = 0usize;
                let mut out_s = Vec::with_capacity(expected_strip);
                while sp < slice.len() && out_s.len() < expected_strip {
                    let n = slice[sp] as i8;
                    sp += 1;
                    if n >= 0 {
                        let c = (n as usize) + 1;
                        let end = (sp + c).min(slice.len());
                        out_s.extend_from_slice(&slice[sp..end]);
                        sp = end;
                    } else if n != -128 && sp < slice.len() {
                        let rep = (1i32 - (n as i32)) as usize;
                        let val = slice[sp];
                        sp += 1;
                        for _ in 0..rep {
                            out_s.push(val);
                        }
                    }
                }
                raw_bytes.extend_from_slice(&out_s);
            }
            _ => return None,
        }
    }

    if raw_bytes.len() < width * height * samples_per_pixel {
        return None;
    }
    let mut pixels = Vec::with_capacity(width * height);
    for i in 0..(width * height) {
        let base = i * samples_per_pixel;
        let px = match samples_per_pixel {
            1 => {
                let mut g = raw_bytes[base];
                if photometric == 0 {
                    g = 255 - g;
                }
                PackedRgba::new(g, g, g, 255)
            }
            3 => PackedRgba::new(
                raw_bytes[base],
                raw_bytes[base + 1],
                raw_bytes[base + 2],
                255,
            ),
            4 => PackedRgba::new(
                raw_bytes[base],
                raw_bytes[base + 1],
                raw_bytes[base + 2],
                raw_bytes[base + 3],
            ),
            _ => return None,
        };
        pixels.push(px);
    }

    Some(DecodedImage {
        width: width as u32,
        height: height as u32,
        pixels,
    })
}
