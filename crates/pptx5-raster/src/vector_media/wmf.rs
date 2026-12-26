use super::emf::*;
use super::*;

#[derive(Clone, Copy)]
pub(super) enum MetaGdiObj {
    Empty,
    Brush(Option<RgbColor>),
    Pen(Option<(RgbColor, f64)>),
    Font {
        height_log: f64,
        angle_deg: f64,
        bold: bool,
    },
    Other,
}

#[inline]
pub(super) fn rd_u16_le(buf: &[u8], off: usize) -> Option<u16> {
    let b = buf.get(off..off + 2)?;
    Some(u16::from_le_bytes([b[0], b[1]]))
}

#[inline]
pub(super) fn rd_i16_le(buf: &[u8], off: usize) -> Option<i16> {
    let b = buf.get(off..off + 2)?;
    Some(i16::from_le_bytes([b[0], b[1]]))
}

#[inline]
pub(super) fn rd_u32_le(buf: &[u8], off: usize) -> Option<u32> {
    let b = buf.get(off..off + 4)?;
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

#[inline]
pub(super) fn rd_i32_le(buf: &[u8], off: usize) -> Option<i32> {
    let b = buf.get(off..off + 4)?;
    Some(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

#[inline]
pub(super) fn rd_f32_le(buf: &[u8], off: usize) -> Option<f64> {
    let b = buf.get(off..off + 4)?;
    Some(f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64)
}

pub fn decode_wmf_rgba(data: &[u8]) -> Option<DecodedImage> {
    decode_wmf_rgba_sized(data, 256)
}

pub(crate) fn decode_wmf_rgba_sized(data: &[u8], target_max_px: u32) -> Option<DecodedImage> {
    if !is_wmf_magic(data) {
        return None;
    }
    let mut pos = 0usize;
    let mut win_x = 0.0f64;
    let mut win_y = 0.0f64;
    let mut win_w = 1000.0f64;
    let mut win_h = 1000.0f64;

    if data.len() >= 22 && data[0..4] == [0xD7, 0xCD, 0xC6, 0x9A] {
        let left = rd_i16_le(data, 6)? as f64;
        let top = rd_i16_le(data, 8)? as f64;
        let right = rd_i16_le(data, 10)? as f64;
        let bottom = rd_i16_le(data, 12)? as f64;
        if (right - left).abs() > 1.0 && (bottom - top).abs() > 1.0 {
            win_x = left;
            win_y = top;
            win_w = right - left;
            win_h = bottom - top;
        }
        pos = 22;
    }

    let hdr_words = rd_u16_le(data, pos + 2)? as usize;
    pos += hdr_words * 2;

    let scan_start = pos;
    let mut wmfc_chunks: Vec<(u32, Vec<u8>)> = Vec::new();
    let mut wmfc_expected_total = 0usize;
    let mut scan_p = scan_start;
    while scan_p + 6 <= data.len() {
        let words = rd_u32_le(data, scan_p)? as usize;
        let func = rd_u16_le(data, scan_p + 4)?;
        if words < 3 || scan_p + words * 2 > data.len() {
            break;
        }
        if func == 0x020B && words >= 5 {
            win_y = rd_i16_le(data, scan_p + 6)? as f64;
            win_x = rd_i16_le(data, scan_p + 8)? as f64;
        } else if func == 0x020C && words >= 5 {
            let ey = rd_i16_le(data, scan_p + 6)? as f64;
            let ex = rd_i16_le(data, scan_p + 8)? as f64;
            if ex.abs() > 1.0 && ey.abs() > 1.0 {
                win_w = ex;
                win_h = ey;
            }
        } else if func == 0x0626 && words >= 20 {
            let esc_rec = &data[scan_p + 6..scan_p + words * 2];
            if esc_rec.len() >= 38
                && rd_u16_le(esc_rec, 0) == Some(0x000F)
                && &esc_rec[4..8] == b"WMFC"
                && rd_u32_le(esc_rec, 8) == Some(1)
            {
                let total_emf_bytes = rd_u32_le(esc_rec, 22).unwrap_or(0) as usize;
                let chunk_bytes = rd_u32_le(esc_rec, 26).unwrap_or(0) as usize;
                let rem_bytes = rd_u32_le(esc_rec, 30).unwrap_or(0) as usize;
                if esc_rec.len() >= 38 + chunk_bytes && chunk_bytes > 0 {
                    wmfc_expected_total = wmfc_expected_total.max(total_emf_bytes);
                    let ord = total_emf_bytes
                        .saturating_sub(rem_bytes)
                        .saturating_sub(chunk_bytes) as u32;
                    wmfc_chunks.push((ord, esc_rec[38..38 + chunk_bytes].to_vec()));
                }
            }
        } else if func == 0x0000 {
            break;
        }
        scan_p += words * 2;
    }

    if !wmfc_chunks.is_empty() {
        wmfc_chunks.sort_by_key(|(ord, _)| *ord);
        let mut emf_stream = Vec::with_capacity(wmfc_expected_total.max(256));
        for (_, chunk) in wmfc_chunks {
            emf_stream.extend_from_slice(&chunk);
        }
        if let Some(decoded_emf) = decode_emf_rgba_sized(&emf_stream, target_max_px) {
            return Some(decoded_emf);
        }
    }

    let aspect = (win_w.abs() / win_h.abs().max(1.0)).clamp(0.1, 10.0);
    let (out_w, out_h) = compute_vector_target_dims(aspect, target_max_px);
    let mut surface = RasterSurface::new(out_w, out_h, PackedRgba::TRANSPARENT);

    let mut gdi_table: Vec<MetaGdiObj> = Vec::new();
    let alloc_gdi = |tbl: &mut Vec<MetaGdiObj>, obj: MetaGdiObj| {
        for slot in tbl.iter_mut() {
            if matches!(*slot, MetaGdiObj::Empty) {
                *slot = obj;
                return;
            }
        }
        tbl.push(obj);
    };

    let mut cur_brush: Option<RgbColor> = Some(RgbColor::WHITE);
    let mut cur_pen: Option<(RgbColor, f64)> = Some((RgbColor::BLACK, 1.0));
    let mut cur_pt = (0.0f64, 0.0f64);
    let mut even_odd = true;
    let mut wmf_text_color = RgbColor::BLACK;
    let mut wmf_font_h = 18.0f64;
    let mut wmf_font_ang = 0.0f64;
    let mut wmf_font_bold = false;

    let map_xy = |x: f64, y: f64, wx: f64, wy: f64, ww: f64, wh: f64| -> (f64, f64) {
        (
            ((x - wx) / ww) * (out_w as f64),
            ((y - wy) / wh) * (out_h as f64),
        )
    };

    while pos + 6 <= data.len() {
        let words = rd_u32_le(data, pos)? as usize;
        let func = rd_u16_le(data, pos + 4)?;
        if words < 3 || pos + words * 2 > data.len() || func == 0x0000 {
            break;
        }
        let rec = &data[pos + 6..pos + words * 2];
        match func {
            0x020B if rec.len() >= 4 => {
                win_y = rd_i16_le(rec, 0)? as f64;
                win_x = rd_i16_le(rec, 2)? as f64;
            }
            0x020C if rec.len() >= 4 => {
                let ey = rd_i16_le(rec, 0)? as f64;
                let ex = rd_i16_le(rec, 2)? as f64;
                if ex.abs() > 1.0 && ey.abs() > 1.0 {
                    win_w = ex;
                    win_h = ey;
                }
            }
            0x0106 if rec.len() >= 2 => {
                even_odd = rd_u16_le(rec, 0)? != 2;
            }
            0x02FC if rec.len() >= 6 => {
                let style = rd_u16_le(rec, 0)?;
                let c = RgbColor {
                    r: rec[2],
                    g: rec[3],
                    b: rec[4],
                };
                let br = if style == 1 { None } else { Some(c) };
                alloc_gdi(&mut gdi_table, MetaGdiObj::Brush(br));
            }
            0x02FA if rec.len() >= 10 => {
                let style = rd_u16_le(rec, 0)?;
                let w_log = (rd_i16_le(rec, 2)?.abs() as f64).max(1.0);
                let c = RgbColor {
                    r: rec[6],
                    g: rec[7],
                    b: rec[8],
                };
                let pen = if (style & 0x000F) == 5 {
                    None
                } else {
                    Some((c, w_log))
                };
                alloc_gdi(&mut gdi_table, MetaGdiObj::Pen(pen));
            }
            0x02FB if rec.len() >= 18 => {
                let fh = (rd_i16_le(rec, 0)?.abs() as f64).max(6.0);
                let esc = (rd_i16_le(rec, 4)? as f64) * 0.1;
                let wt = rd_i16_le(rec, 8)?;
                alloc_gdi(
                    &mut gdi_table,
                    MetaGdiObj::Font {
                        height_log: fh,
                        angle_deg: esc,
                        bold: wt >= 600,
                    },
                );
            }
            0x02FB | 0x00F7 | 0x0142 | 0x06FF => {
                alloc_gdi(&mut gdi_table, MetaGdiObj::Other);
            }
            0x012D if rec.len() >= 2 => {
                let idx = rd_u16_le(rec, 0)? as usize;
                if let Some(&obj) = gdi_table.get(idx) {
                    match obj {
                        MetaGdiObj::Brush(b) => cur_brush = b,
                        MetaGdiObj::Pen(p) => cur_pen = p,
                        MetaGdiObj::Font {
                            height_log,
                            angle_deg,
                            bold,
                        } => {
                            wmf_font_h = height_log;
                            wmf_font_ang = angle_deg;
                            wmf_font_bold = bold;
                        }
                        _ => {}
                    }
                }
            }
            0x01F0 if rec.len() >= 2 => {
                let idx = rd_u16_le(rec, 0)? as usize;
                if let Some(slot) = gdi_table.get_mut(idx) {
                    *slot = MetaGdiObj::Empty;
                }
            }
            0x0214 if rec.len() >= 4 => {
                let y = rd_i16_le(rec, 0)? as f64;
                let x = rd_i16_le(rec, 2)? as f64;
                cur_pt = map_xy(x, y, win_x, win_y, win_w, win_h);
            }
            0x0213 if rec.len() >= 4 => {
                let y = rd_i16_le(rec, 0)? as f64;
                let x = rd_i16_le(rec, 2)? as f64;
                let nxt = map_xy(x, y, win_x, win_y, win_w, win_h);
                draw_meta_contours(
                    &mut surface,
                    &[FlattenedContour {
                        points: vec![cur_pt, nxt],
                        closed: false,
                    }],
                    None,
                    cur_pen,
                    (out_w as f64) / win_w.abs().max(1.0),
                    false,
                );
                cur_pt = nxt;
            }
            0x041B if rec.len() >= 8 => {
                let b0 = rd_i16_le(rec, 0)? as f64;
                let r0 = rd_i16_le(rec, 2)? as f64;
                let t0 = rd_i16_le(rec, 4)? as f64;
                let l0 = rd_i16_le(rec, 6)? as f64;
                let (x0, y0) = map_xy(l0, t0, win_x, win_y, win_w, win_h);
                let (x1, y1) = map_xy(r0, b0, win_x, win_y, win_w, win_h);
                draw_meta_contours(
                    &mut surface,
                    &[FlattenedContour {
                        points: vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)],
                        closed: true,
                    }],
                    cur_brush,
                    cur_pen,
                    (out_w as f64) / win_w.abs().max(1.0),
                    even_odd,
                );
            }
            0x0418 if rec.len() >= 8 => {
                let b0 = rd_i16_le(rec, 0)? as f64;
                let r0 = rd_i16_le(rec, 2)? as f64;
                let t0 = rd_i16_le(rec, 4)? as f64;
                let l0 = rd_i16_le(rec, 6)? as f64;
                let (x0, y0) = map_xy(l0, t0, win_x, win_y, win_w, win_h);
                let (x1, y1) = map_xy(r0, b0, win_x, win_y, win_w, win_h);
                let pts = sample_ellipse_points(
                    (x0 + x1) * 0.5,
                    (y0 + y1) * 0.5,
                    (x1 - x0).abs() * 0.5,
                    (y1 - y0).abs() * 0.5,
                );
                draw_meta_contours(
                    &mut surface,
                    &[FlattenedContour {
                        points: pts,
                        closed: true,
                    }],
                    cur_brush,
                    cur_pen,
                    (out_w as f64) / win_w.abs().max(1.0),
                    even_odd,
                );
            }
            0x0324 | 0x0325 if rec.len() >= 6 => {
                let cnt = rd_u16_le(rec, 0)? as usize;
                if rec.len() >= 2 + cnt * 4 && cnt >= 2 {
                    let mut pts = Vec::with_capacity(cnt);
                    for i in 0..cnt {
                        let px = rd_i16_le(rec, 2 + i * 4)? as f64;
                        let py = rd_i16_le(rec, 4 + i * 4)? as f64;
                        pts.push(map_xy(px, py, win_x, win_y, win_w, win_h));
                    }
                    let closed = func == 0x0324;
                    draw_meta_contours(
                        &mut surface,
                        &[FlattenedContour {
                            points: pts,
                            closed,
                        }],
                        if closed { cur_brush } else { None },
                        cur_pen,
                        (out_w as f64) / win_w.abs().max(1.0),
                        even_odd,
                    );
                }
            }
            0x0209 if rec.len() >= 4 => {
                wmf_text_color = RgbColor {
                    r: rec[0],
                    g: rec[1],
                    b: rec[2],
                };
            }
            0x0521 if rec.len() >= 6 => {
                let slen = rd_u16_le(rec, 0)? as usize;
                let pad_len = (slen + 1) & !1;
                if rec.len() >= 2 + pad_len + 4 && slen > 0 {
                    let txt = String::from_utf8_lossy(&rec[2..2 + slen]).into_owned();
                    let ty = rd_i16_le(rec, 2 + pad_len)? as f64;
                    let tx = rd_i16_le(rec, 4 + pad_len)? as f64;
                    let (px, py) = map_xy(tx, ty, win_x, win_y, win_w, win_h);
                    let h_px =
                        (wmf_font_h * ((out_h as f64) / win_h.abs().max(1.0))).clamp(6.0, 96.0);
                    draw_meta_vector_text(
                        &mut surface,
                        &txt,
                        px,
                        py,
                        h_px,
                        wmf_font_ang,
                        wmf_font_bold,
                        wmf_text_color,
                    );
                }
            }
            0x0A32 if rec.len() >= 8 => {
                let ty = rd_i16_le(rec, 0)? as f64;
                let tx = rd_i16_le(rec, 2)? as f64;
                let slen = rd_u16_le(rec, 4)? as usize;
                let opts = rd_u16_le(rec, 6)?;
                let str_off = if (opts & 0x0006) != 0 {
                    16usize
                } else {
                    8usize
                };
                if rec.len() >= str_off + slen && slen > 0 {
                    let txt = String::from_utf8_lossy(&rec[str_off..str_off + slen]).into_owned();
                    let (px, py) = map_xy(tx, ty, win_x, win_y, win_w, win_h);
                    let h_px =
                        (wmf_font_h * ((out_h as f64) / win_h.abs().max(1.0))).clamp(6.0, 96.0);
                    draw_meta_vector_text(
                        &mut surface,
                        &txt,
                        px,
                        py,
                        h_px,
                        wmf_font_ang,
                        wmf_font_bold,
                        wmf_text_color,
                    );
                }
            }
            0x0F43 if rec.len() >= 22 => {
                let dy = rd_i16_le(rec, 18)? as f64;
                let dx = rd_i16_le(rec, 20)? as f64;
                let d_h = rd_i16_le(rec, 14)? as f64;
                let d_w = rd_i16_le(rec, 16)? as f64;
                let dib = &rec[22..];
                if dib.len() >= 44 {
                    let hdr_sz = rd_u32_le(dib, 0).unwrap_or(40) as usize;
                    let bpp = rd_u16_le(dib, 14).unwrap_or(24);
                    let pal_bytes = if bpp <= 8 { (1usize << bpp) * 4 } else { 0 };
                    let pix_off = (14 + hdr_sz + pal_bytes) as u32;
                    let total_sz = (14 + dib.len()) as u32;
                    let mut bmp = Vec::with_capacity(14 + dib.len());
                    bmp.extend_from_slice(b"BM");
                    bmp.extend_from_slice(&total_sz.to_le_bytes());
                    bmp.extend_from_slice(&0u32.to_le_bytes());
                    bmp.extend_from_slice(&pix_off.to_le_bytes());
                    bmp.extend_from_slice(dib);
                    if let Some(sub_img) = decode_image_rgba(&bmp) {
                        let (p0x, p0y) = map_xy(dx, dy, win_x, win_y, win_w, win_h);
                        let (p1x, p1y) = map_xy(dx + d_w, dy + d_h, win_x, win_y, win_w, win_h);
                        blit_decoded_rect(&mut surface, &sub_img, p0x, p0y, p1x, p1y);
                    }
                }
            }
            _ => {}
        }
        pos += words * 2;
    }

    Some(DecodedImage {
        width: out_w,
        height: out_h,
        pixels: surface.pixels,
    })
}
