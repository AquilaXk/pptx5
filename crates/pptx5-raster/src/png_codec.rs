use pptx5_model::PackedRgba;
use pptx5_opc::{crc32_checksum, zlib_compress, zlib_decompress, OpcError};

const PNG_SIG: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

const ADAM7_X0: [usize; 7] = [0, 4, 0, 2, 0, 1, 0];
const ADAM7_Y0: [usize; 7] = [0, 0, 4, 0, 2, 0, 1];
const ADAM7_DX: [usize; 7] = [8, 8, 4, 4, 2, 2, 1];
const ADAM7_DY: [usize; 7] = [8, 8, 8, 4, 4, 2, 2];

#[derive(Debug, Clone)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<PackedRgba>,
}

impl DecodedImage {
    #[inline]
    pub fn sample_bilinear(&self, u: f64, v: f64, alpha_scale: u8) -> PackedRgba {
        if self.width == 0 || self.height == 0 {
            return PackedRgba::TRANSPARENT;
        }
        let uc = u.clamp(0.0, 1.0);
        let vc = v.clamp(0.0, 1.0);
        let fx = uc * ((self.width - 1) as f64);
        let fy = vc * ((self.height - 1) as f64);
        let x0 = (fx.floor() as u32).min(self.width - 1);
        let y0 = (fy.floor() as u32).min(self.height - 1);
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let tx = ((fx - (x0 as f64)) * 256.0).round() as u32;
        let ty = ((fy - (y0 as f64)) * 256.0).round() as u32;

        let w = self.width as usize;
        let c00 = self.pixels[y0 as usize * w + x0 as usize];
        let c10 = self.pixels[y0 as usize * w + x1 as usize];
        let c01 = self.pixels[y1 as usize * w + x0 as usize];
        let c11 = self.pixels[y1 as usize * w + x1 as usize];

        let top = PackedRgba::lerp_q8(c00, c10, tx);
        let bot = PackedRgba::lerp_q8(c01, c11, tx);
        let out = PackedRgba::lerp_q8(top, bot, ty);
        if alpha_scale == 255 {
            out
        } else {
            out.with_scaled_alpha(alpha_scale as u32 + 1)
        }
    }
}

#[inline(always)]
fn paeth_predictor(a: u8, b: u8, c: u8) -> u8 {
    let ai = a as i32;
    let bi = b as i32;
    let ci = c as i32;
    let p = ai + bi - ci;
    let pa = (p - ai).abs();
    let pb = (p - bi).abs();
    let pc = (p - ci).abs();
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

#[inline]
fn channels_for_color_type(color_type: u8) -> Option<usize> {
    match color_type {
        0 => Some(1),
        2 => Some(3),
        3 => Some(1),
        4 => Some(2),
        6 => Some(4),
        _ => None,
    }
}

#[inline]
fn row_byte_stride(pixel_count: usize, bit_depth: u8, channels: usize) -> Option<usize> {
    let bits_per_pixel = (bit_depth as usize).checked_mul(channels)?;
    let total_bits = pixel_count.checked_mul(bits_per_pixel)?;
    Some((total_bits + 7) >> 3)
}

fn unfilter_subimage_rows(
    raw: &[u8],
    offset: &mut usize,
    sub_h: usize,
    stride: usize,
    filter_bpp: usize,
) -> Option<Vec<u8>> {
    let needed = sub_h.checked_mul(stride + 1)?;
    if *offset + needed > raw.len() {
        return None;
    }
    let mut out = vec![0u8; sub_h * stride];
    let mut prev_row = vec![0u8; stride];
    let mut cur_row = vec![0u8; stride];

    for y in 0..sub_h {
        let row_off = *offset + y * (stride + 1);
        let filter = raw[row_off];
        let src = &raw[row_off + 1..row_off + 1 + stride];
        for i in 0..stride {
            let a = if i >= filter_bpp {
                cur_row[i - filter_bpp]
            } else {
                0
            };
            let b = prev_row[i];
            let c = if i >= filter_bpp {
                prev_row[i - filter_bpp]
            } else {
                0
            };
            cur_row[i] = match filter {
                0 => src[i],
                1 => src[i].wrapping_add(a),
                2 => src[i].wrapping_add(b),
                3 => src[i].wrapping_add((((a as u16) + (b as u16)) >> 1) as u8),
                4 => src[i].wrapping_add(paeth_predictor(a, b, c)),
                _ => return None,
            };
        }
        out[y * stride..(y + 1) * stride].copy_from_slice(&cur_row);
        std::mem::swap(&mut prev_row, &mut cur_row);
    }
    *offset += needed;
    Some(out)
}

#[inline]
fn unpack_subbyte_sample(row: &[u8], x: usize, bit_depth: u8) -> u8 {
    match bit_depth {
        1 => (row[x >> 3] >> (7 - (x & 7))) & 0x01,
        2 => (row[x >> 2] >> (6 - ((x & 3) << 1))) & 0x03,
        4 => (row[x >> 1] >> (4 - ((x & 1) << 2))) & 0x0F,
        _ => row[x],
    }
}

#[inline]
fn scale_subbyte_gray(val: u8, bit_depth: u8) -> u8 {
    match bit_depth {
        1 => {
            if val != 0 {
                255
            } else {
                0
            }
        }
        2 => val * 85,
        4 => val * 17,
        _ => val,
    }
}

fn decode_row_pixels(
    row_bytes: &[u8],
    sub_w: usize,
    bit_depth: u8,
    color_type: u8,
    plte: &[[u8; 3]],
    trns: &[u8],
    out_row: &mut [PackedRgba],
) -> Option<()> {
    match (color_type, bit_depth) {
        (6, 8) => {
            for (x, px) in row_bytes.chunks_exact(4).take(sub_w).enumerate() {
                out_row[x] = PackedRgba::new(px[0], px[1], px[2], px[3]);
            }
        }
        (6, 16) => {
            for (x, px) in row_bytes.chunks_exact(8).take(sub_w).enumerate() {
                out_row[x] = PackedRgba::new(px[0], px[2], px[4], px[6]);
            }
        }
        (2, 8) => {
            let key_rgb = if trns.len() >= 6 {
                Some([trns[1], trns[3], trns[5]])
            } else {
                None
            };
            for (x, px) in row_bytes.chunks_exact(3).take(sub_w).enumerate() {
                let a = if Some([px[0], px[1], px[2]]) == key_rgb {
                    0
                } else {
                    255
                };
                out_row[x] = PackedRgba::new(px[0], px[1], px[2], a);
            }
        }
        (2, 16) => {
            for (x, px) in row_bytes.chunks_exact(6).take(sub_w).enumerate() {
                out_row[x] = PackedRgba::new(px[0], px[2], px[4], 255);
            }
        }
        (4, 8) => {
            for (x, px) in row_bytes.chunks_exact(2).take(sub_w).enumerate() {
                out_row[x] = PackedRgba::new(px[0], px[0], px[0], px[1]);
            }
        }
        (4, 16) => {
            for (x, px) in row_bytes.chunks_exact(4).take(sub_w).enumerate() {
                out_row[x] = PackedRgba::new(px[0], px[0], px[0], px[2]);
            }
        }
        (0, 1) | (0, 2) | (0, 4) | (0, 8) => {
            let key_g = if trns.len() >= 2 { Some(trns[1]) } else { None };
            for (x, dst) in out_row.iter_mut().enumerate().take(sub_w) {
                let raw_v = unpack_subbyte_sample(row_bytes, x, bit_depth);
                let g = scale_subbyte_gray(raw_v, bit_depth);
                let a = if Some(raw_v) == key_g { 0 } else { 255 };
                *dst = PackedRgba::new(g, g, g, a);
            }
        }
        (0, 16) => {
            for (x, px) in row_bytes.chunks_exact(2).take(sub_w).enumerate() {
                out_row[x] = PackedRgba::new(px[0], px[0], px[0], 255);
            }
        }
        (3, 1) | (3, 2) | (3, 4) | (3, 8) => {
            for (x, dst) in out_row.iter_mut().enumerate().take(sub_w) {
                let idx = unpack_subbyte_sample(row_bytes, x, bit_depth) as usize;
                let rgb = plte.get(idx).copied().unwrap_or([0, 0, 0]);
                let a = trns.get(idx).copied().unwrap_or(255);
                *dst = PackedRgba::new(rgb[0], rgb[1], rgb[2], a);
            }
        }
        _ => return None,
    }
    Some(())
}

pub fn decode_png_rgba(data: &[u8]) -> Option<DecodedImage> {
    if data.len() < 33 || data[..8] != PNG_SIG {
        return None;
    }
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
            b"tRNS" => {
                trns.extend_from_slice(chunk);
            }
            b"IDAT" => {
                idat.extend_from_slice(chunk);
            }
            b"IEND" => break,
            _ => {}
        }
        pos = end + 4;
    }

    const MAX_PNG_PIXELS: usize = 50_000_000;
    if width == 0 || height == 0 || (interlace != 0 && interlace != 1) {
        return None;
    }
    if (width as usize)
        .checked_mul(height as usize)
        .map_or(true, |px| px > MAX_PNG_PIXELS)
    {
        return None;
    }
    let channels = channels_for_color_type(color_type)?;
    let filter_bpp = ((bit_depth as usize * channels) + 7) >> 3;
    if filter_bpp == 0 {
        return None;
    }

    let w_usize = width as usize;
    let h_usize = height as usize;
    let max_expected = if interlace == 0 {
        let st = row_byte_stride(w_usize, bit_depth, channels)?;
        h_usize.checked_mul(st + 1)? + 1024
    } else {
        let mut total = 1024usize;
        for pass in 0..7 {
            if w_usize > ADAM7_X0[pass] && h_usize > ADAM7_Y0[pass] {
                let sw = (w_usize - ADAM7_X0[pass]).div_ceil(ADAM7_DX[pass]);
                let sh = (h_usize - ADAM7_Y0[pass]).div_ceil(ADAM7_DY[pass]);
                let st = row_byte_stride(sw, bit_depth, channels)?;
                total = total.checked_add(sh.checked_mul(st + 1)?)?;
            }
        }
        total
    };

    let raw = zlib_decompress(&idat, max_expected).ok()?;
    let mut pixels = vec![PackedRgba::TRANSPARENT; w_usize.checked_mul(h_usize)?];
    let mut raw_offset = 0usize;

    if interlace == 0 {
        let stride = row_byte_stride(w_usize, bit_depth, channels)?;
        let rows = unfilter_subimage_rows(&raw, &mut raw_offset, h_usize, stride, filter_bpp)?;
        for y in 0..h_usize {
            let r_slice = &rows[y * stride..(y + 1) * stride];
            decode_row_pixels(
                r_slice,
                w_usize,
                bit_depth,
                color_type,
                &plte,
                &trns,
                &mut pixels[y * w_usize..(y + 1) * w_usize],
            )?;
        }
    } else {
        let mut tmp_row = vec![PackedRgba::TRANSPARENT; w_usize];
        for pass in 0..7 {
            if w_usize <= ADAM7_X0[pass] || h_usize <= ADAM7_Y0[pass] {
                continue;
            }
            let sw = (w_usize - ADAM7_X0[pass]).div_ceil(ADAM7_DX[pass]);
            let sh = (h_usize - ADAM7_Y0[pass]).div_ceil(ADAM7_DY[pass]);
            if sw == 0 || sh == 0 {
                continue;
            }
            let stride = row_byte_stride(sw, bit_depth, channels)?;
            let rows = unfilter_subimage_rows(&raw, &mut raw_offset, sh, stride, filter_bpp)?;
            for sy in 0..sh {
                let r_slice = &rows[sy * stride..(sy + 1) * stride];
                decode_row_pixels(
                    r_slice,
                    sw,
                    bit_depth,
                    color_type,
                    &plte,
                    &trns,
                    &mut tmp_row[..sw],
                )?;
                let dst_y = ADAM7_Y0[pass] + sy * ADAM7_DY[pass];
                let row_base = dst_y * w_usize;
                for (sx, &px) in tmp_row.iter().enumerate().take(sw) {
                    let dst_x = ADAM7_X0[pass] + sx * ADAM7_DX[pass];
                    pixels[row_base + dst_x] = px;
                }
            }
        }
    }

    Some(DecodedImage {
        width,
        height,
        pixels,
    })
}

fn write_png_chunk(out: &mut Vec<u8>, tag: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    let crc_start = out.len();
    out.extend_from_slice(tag);
    out.extend_from_slice(payload);
    let crc = crc32_checksum(&out[crc_start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

pub fn encode_png_rgba(
    width: u32,
    height: u32,
    pixels: &[PackedRgba],
) -> Result<Vec<u8>, OpcError> {
    const MAX_PNG_PIXELS: usize = 50_000_000;
    let w = width as usize;
    let h = height as usize;
    let total = w
        .checked_mul(h)
        .ok_or(OpcError::LimitExceeded("png dimensions overflow"))?;
    if total > MAX_PNG_PIXELS {
        return Err(OpcError::LimitExceeded("png pixel count exceeds 50M cap"));
    }
    if pixels.len() != total {
        return Err(OpcError::MalformedZip("png pixel buffer length mismatch"));
    }

    let mut raw = Vec::with_capacity(h * (w * 4 + 1));
    for y in 0..h {
        raw.push(0u8);
        let row = &pixels[y * w..(y + 1) * w];
        for &p in row {
            raw.extend_from_slice(&[p.r(), p.g(), p.b(), p.a()]);
        }
    }
    let compressed = zlib_compress(&raw)?;

    let mut out = Vec::with_capacity(compressed.len() + 64);
    out.extend_from_slice(&PNG_SIG);

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8;
    ihdr[9] = 6;
    write_png_chunk(&mut out, b"IHDR", &ihdr);
    write_png_chunk(&mut out, b"IDAT", &compressed);
    write_png_chunk(&mut out, b"IEND", &[]);
    Ok(out)
}
