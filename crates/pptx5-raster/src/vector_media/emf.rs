use super::wmf::*;
use super::*;
use crate::image_codecs::decode_image_rgba;
use crate::png_codec::DecodedImage;
use crate::{
    build_directed_edges, extrude_stroke_edges, FlattenedContour, PaintShader, RasterSurface,
};
use pptx5_model::{Affine2D, ArrowEndKind, DashPreset, Emu, PackedRgba, RgbColor, StrokeStyle};
use std::f64::consts::PI;

pub fn decode_emf_rgba(data: &[u8]) -> Option<DecodedImage> {
    decode_emf_rgba_sized(data, 256)
}

pub(crate) fn decode_emf_rgba_sized(data: &[u8], target_max_px: u32) -> Option<DecodedImage> {
    if !is_emf_magic(data) {
        return None;
    }
    let b_left = rd_i32_le(data, 8)? as f64;
    let b_top = rd_i32_le(data, 12)? as f64;
    let b_right = rd_i32_le(data, 16)? as f64;
    let b_bottom = rd_i32_le(data, 20)? as f64;

    let (mut ref_x, mut ref_y, mut ref_w, mut ref_h) =
        if (b_right - b_left) > 1.0 && (b_bottom - b_top) > 1.0 {
            (b_left, b_top, b_right - b_left, b_bottom - b_top)
        } else {
            let fl = rd_i32_le(data, 24)? as f64;
            let ft = rd_i32_le(data, 28)? as f64;
            let fr = rd_i32_le(data, 32)? as f64;
            let fb = rd_i32_le(data, 36)? as f64;
            (
                fl,
                ft,
                (fr - fl).abs().max(100.0),
                (fb - ft).abs().max(100.0),
            )
        };

    let aspect = (ref_w / ref_h.max(1.0)).clamp(0.1, 10.0);
    let (out_w, out_h) = compute_vector_target_dims(aspect, target_max_px);
    let mut surface = RasterSurface::new(out_w, out_h, PackedRgba::TRANSPARENT);

    let mut handles: Vec<MetaGdiObj> = vec![MetaGdiObj::Empty; 128];
    let set_handle = |tbl: &mut Vec<MetaGdiObj>, idx: usize, obj: MetaGdiObj| {
        if idx > 0 && idx < 4096 {
            if idx >= tbl.len() {
                tbl.resize(idx + 1, MetaGdiObj::Empty);
            }
            tbl[idx] = obj;
        }
    };

    let mut cur_brush: Option<RgbColor> = Some(RgbColor::WHITE);
    let mut cur_pen: Option<(RgbColor, f64)> = Some((RgbColor::BLACK, 1.0));
    let mut world_xf = Affine2D::IDENTITY;
    let mut cur_pt = (0.0f64, 0.0f64);
    let mut in_path = false;
    let mut path_contours: Vec<FlattenedContour> = Vec::new();
    let mut active_pts: Vec<(f64, f64)> = Vec::new();
    let mut emf_text_color = RgbColor::BLACK;
    let mut emf_font_h = 20.0f64;
    let mut emf_font_ang = 0.0f64;
    let mut emf_font_bold = false;
    let mut even_odd = true;

    let mut win_org = (ref_x, ref_y);
    let mut win_ext = (ref_w, ref_h);
    let mut vp_org = (ref_x, ref_y);
    let mut vp_ext = (ref_w, ref_h);
    let mut has_win_vp = false;

    let mut pos = 0usize;
    while pos + 8 <= data.len() {
        let rtype = rd_u32_le(data, pos)?;
        let rsize = rd_u32_le(data, pos + 4)? as usize;
        if rsize < 8 || pos + rsize > data.len() {
            break;
        }
        let rec = &data[pos..pos + rsize];

        let map_pt = |lx: f64,
                      ly: f64,
                      wxf: &Affine2D,
                      hwv: bool,
                      wo: (f64, f64),
                      we: (f64, f64),
                      vo: (f64, f64),
                      ve: (f64, f64),
                      rx: f64,
                      ry: f64,
                      rw: f64,
                      rh: f64|
         -> (f64, f64) {
            let (wx, wy) = wxf.apply(lx, ly);
            let (dx, dy) = if hwv && we.0.abs() > 1e-6 && we.1.abs() > 1e-6 {
                (
                    (wx - wo.0) * (ve.0 / we.0) + vo.0,
                    (wy - wo.1) * (ve.1 / we.1) + vo.1,
                )
            } else {
                (wx, wy)
            };
            (
                ((dx - rx) / rw.max(1.0)) * (out_w as f64),
                ((dy - ry) / rh.max(1.0)) * (out_h as f64),
            )
        };

        let unit_scale = (out_w as f64) / ref_w.abs().max(1.0);

        match rtype {
            14 => break,
            9 if rec.len() >= 16 => {
                vp_ext = (rd_i32_le(rec, 8)? as f64, rd_i32_le(rec, 12)? as f64);
                has_win_vp = true;
            }
            10 if rec.len() >= 16 => {
                vp_org = (rd_i32_le(rec, 8)? as f64, rd_i32_le(rec, 12)? as f64);
                has_win_vp = true;
            }
            11 if rec.len() >= 16 => {
                win_ext = (rd_i32_le(rec, 8)? as f64, rd_i32_le(rec, 12)? as f64);
                if !has_win_vp && (b_right - b_left) <= 1.0 {
                    ref_w = win_ext.0.abs().max(1.0);
                    ref_h = win_ext.1.abs().max(1.0);
                }
                has_win_vp = true;
            }
            12 if rec.len() >= 16 => {
                win_org = (rd_i32_le(rec, 8)? as f64, rd_i32_le(rec, 12)? as f64);
                if (b_right - b_left) <= 1.0 {
                    ref_x = win_org.0;
                    ref_y = win_org.1;
                }
                has_win_vp = true;
            }
            20 if rec.len() >= 12 => {
                even_odd = rd_u32_le(rec, 8)? != 2;
            }
            35 if rec.len() >= 32 => {
                world_xf = Affine2D {
                    m00: rd_f32_le(rec, 8)?,
                    m10: rd_f32_le(rec, 12)?,
                    m01: rd_f32_le(rec, 16)?,
                    m11: rd_f32_le(rec, 20)?,
                    tx: rd_f32_le(rec, 24)?,
                    ty: rd_f32_le(rec, 28)?,
                };
            }
            36 if rec.len() >= 36 => {
                let mode = rd_u32_le(rec, 32)?;
                if mode == 1 {
                    world_xf = Affine2D::IDENTITY;
                } else {
                    let xf = Affine2D {
                        m00: rd_f32_le(rec, 8)?,
                        m10: rd_f32_le(rec, 12)?,
                        m01: rd_f32_le(rec, 16)?,
                        m11: rd_f32_le(rec, 20)?,
                        tx: rd_f32_le(rec, 24)?,
                        ty: rd_f32_le(rec, 28)?,
                    };
                    world_xf = if mode == 2 {
                        world_xf.compose(&xf)
                    } else {
                        xf.compose(&world_xf)
                    };
                }
            }
            38 if rec.len() >= 28 => {
                let ih = rd_u32_le(rec, 8)? as usize;
                let style = rd_u32_le(rec, 12)?;
                let w = (rd_i32_le(rec, 16)?.abs() as f64).max(1.0);
                let c = RgbColor {
                    r: rec[24],
                    g: rec[25],
                    b: rec[26],
                };
                let pen = if (style & 0x0F) == 5 {
                    None
                } else {
                    Some((c, w))
                };
                set_handle(&mut handles, ih, MetaGdiObj::Pen(pen));
            }
            95 if rec.len() >= 52 => {
                let ih = rd_u32_le(rec, 8)? as usize;
                let style = rd_u32_le(rec, 28)?;
                let w = (rd_u32_le(rec, 32)? as f64).max(1.0);
                let c = RgbColor {
                    r: rec[40],
                    g: rec[41],
                    b: rec[42],
                };
                let pen = if (style & 0x0F) == 5 {
                    None
                } else {
                    Some((c, w))
                };
                set_handle(&mut handles, ih, MetaGdiObj::Pen(pen));
            }
            39 if rec.len() >= 24 => {
                let ih = rd_u32_le(rec, 8)? as usize;
                let style = rd_u32_le(rec, 12)?;
                let c = RgbColor {
                    r: rec[16],
                    g: rec[17],
                    b: rec[18],
                };
                let br = if style == 1 { None } else { Some(c) };
                set_handle(&mut handles, ih, MetaGdiObj::Brush(br));
            }
            37 if rec.len() >= 12 => {
                let ih = rd_u32_le(rec, 8)?;
                if (ih & 0x8000_0000) != 0 {
                    match ih & 0x7FFF_FFFF {
                        0 => cur_brush = Some(RgbColor::WHITE),
                        1 => {
                            cur_brush = Some(RgbColor {
                                r: 192,
                                g: 192,
                                b: 192,
                            })
                        }
                        2 | 3 => {
                            cur_brush = Some(RgbColor {
                                r: 128,
                                g: 128,
                                b: 128,
                            })
                        }
                        4 => cur_brush = Some(RgbColor::BLACK),
                        5 => cur_brush = None,
                        6 => cur_pen = Some((RgbColor::WHITE, 1.0)),
                        7 => cur_pen = Some((RgbColor::BLACK, 1.0)),
                        8 => cur_pen = None,
                        _ => {}
                    }
                } else if let Some(&obj) = handles.get(ih as usize) {
                    match obj {
                        MetaGdiObj::Brush(b) => cur_brush = b,
                        MetaGdiObj::Pen(p) => cur_pen = p,
                        MetaGdiObj::Font {
                            height_log,
                            angle_deg,
                            bold,
                        } => {
                            emf_font_h = height_log;
                            emf_font_ang = angle_deg;
                            emf_font_bold = bold;
                        }
                        _ => {}
                    }
                }
            }
            40 if rec.len() >= 12 => {
                let ih = rd_u32_le(rec, 8)? as usize;
                if let Some(slot) = handles.get_mut(ih) {
                    *slot = MetaGdiObj::Empty;
                }
            }
            59 => {
                in_path = true;
                path_contours.clear();
                active_pts.clear();
            }
            60 => {
                if !active_pts.is_empty() {
                    path_contours.push(FlattenedContour {
                        points: std::mem::take(&mut active_pts),
                        closed: false,
                    });
                }
                in_path = false;
            }
            61 => {
                if !active_pts.is_empty() {
                    path_contours.push(FlattenedContour {
                        points: std::mem::take(&mut active_pts),
                        closed: true,
                    });
                }
            }
            62..=64 => {
                let do_fill = rtype == 62 || rtype == 63;
                let do_stroke = rtype == 63 || rtype == 64;
                draw_meta_contours(
                    &mut surface,
                    &path_contours,
                    if do_fill { cur_brush } else { None },
                    if do_stroke { cur_pen } else { None },
                    unit_scale,
                    even_odd,
                );
                path_contours.clear();
            }
            27 if rec.len() >= 16 => {
                let lx = rd_i32_le(rec, 8)? as f64;
                let ly = rd_i32_le(rec, 12)? as f64;
                let p = map_pt(
                    lx, ly, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                cur_pt = p;
                if in_path {
                    if !active_pts.is_empty() {
                        path_contours.push(FlattenedContour {
                            points: std::mem::take(&mut active_pts),
                            closed: false,
                        });
                    }
                    active_pts.push(p);
                }
            }
            54 if rec.len() >= 16 => {
                let lx = rd_i32_le(rec, 8)? as f64;
                let ly = rd_i32_le(rec, 12)? as f64;
                let p = map_pt(
                    lx, ly, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                if in_path {
                    if active_pts.is_empty() {
                        active_pts.push(cur_pt);
                    }
                    active_pts.push(p);
                } else {
                    draw_meta_contours(
                        &mut surface,
                        &[FlattenedContour {
                            points: vec![cur_pt, p],
                            closed: false,
                        }],
                        None,
                        cur_pen,
                        unit_scale,
                        false,
                    );
                }
                cur_pt = p;
            }
            42 | 43 if rec.len() >= 24 => {
                let l0 = rd_i32_le(rec, 8)? as f64;
                let t0 = rd_i32_le(rec, 12)? as f64;
                let r0 = rd_i32_le(rec, 16)? as f64;
                let b0 = rd_i32_le(rec, 20)? as f64;
                let (x0, y0) = map_pt(
                    l0, t0, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                let (x1, y1) = map_pt(
                    r0, b0, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                let pts = if rtype == 43 {
                    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
                } else {
                    sample_ellipse_points(
                        (x0 + x1) * 0.5,
                        (y0 + y1) * 0.5,
                        (x1 - x0).abs() * 0.5,
                        (y1 - y0).abs() * 0.5,
                    )
                };
                if in_path {
                    path_contours.push(FlattenedContour {
                        points: pts,
                        closed: true,
                    });
                } else {
                    draw_meta_contours(
                        &mut surface,
                        &[FlattenedContour {
                            points: pts,
                            closed: true,
                        }],
                        cur_brush,
                        cur_pen,
                        unit_scale,
                        even_odd,
                    );
                }
            }
            3 | 4 | 6 if rec.len() >= 28 => {
                let cnt = rd_u32_le(rec, 24)? as usize;
                if rec.len() >= 28 + cnt * 8 && cnt >= 1 {
                    let mut pts = Vec::with_capacity(cnt + 1);
                    if rtype == 6 {
                        pts.push(cur_pt);
                    }
                    for i in 0..cnt {
                        let lx = rd_i32_le(rec, 28 + i * 8)? as f64;
                        let ly = rd_i32_le(rec, 32 + i * 8)? as f64;
                        pts.push(map_pt(
                            lx, ly, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x,
                            ref_y, ref_w, ref_h,
                        ));
                    }
                    if let Some(&last) = pts.last() {
                        cur_pt = last;
                    }
                    let closed = rtype == 3;
                    if in_path {
                        if rtype == 6 {
                            if active_pts.is_empty() {
                                active_pts.extend_from_slice(&pts);
                            } else {
                                active_pts.extend_from_slice(&pts[1..]);
                            }
                        } else {
                            path_contours.push(FlattenedContour {
                                points: pts,
                                closed,
                            });
                        }
                    } else if pts.len() >= 2 {
                        draw_meta_contours(
                            &mut surface,
                            &[FlattenedContour {
                                points: pts,
                                closed,
                            }],
                            if closed { cur_brush } else { None },
                            cur_pen,
                            unit_scale,
                            even_odd,
                        );
                    }
                }
            }
            86 | 87 | 89 if rec.len() >= 28 => {
                let cnt = rd_u32_le(rec, 24)? as usize;
                if rec.len() >= 28 + cnt * 4 && cnt >= 1 {
                    let mut pts = Vec::with_capacity(cnt + 1);
                    if rtype == 89 {
                        pts.push(cur_pt);
                    }
                    for i in 0..cnt {
                        let lx = rd_i16_le(rec, 28 + i * 4)? as f64;
                        let ly = rd_i16_le(rec, 30 + i * 4)? as f64;
                        pts.push(map_pt(
                            lx, ly, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x,
                            ref_y, ref_w, ref_h,
                        ));
                    }
                    if let Some(&last) = pts.last() {
                        cur_pt = last;
                    }
                    let closed = rtype == 86;
                    if in_path {
                        if rtype == 89 {
                            if active_pts.is_empty() {
                                active_pts.extend_from_slice(&pts);
                            } else {
                                active_pts.extend_from_slice(&pts[1..]);
                            }
                        } else {
                            path_contours.push(FlattenedContour {
                                points: pts,
                                closed,
                            });
                        }
                    } else if pts.len() >= 2 {
                        draw_meta_contours(
                            &mut surface,
                            &[FlattenedContour {
                                points: pts,
                                closed,
                            }],
                            if closed { cur_brush } else { None },
                            cur_pen,
                            unit_scale,
                            even_odd,
                        );
                    }
                }
            }
            81 if rec.len() >= 80 => {
                let x_dest = rd_i32_le(rec, 24)? as f64;
                let y_dest = rd_i32_le(rec, 28)? as f64;
                let cx_dest = rd_i32_le(rec, 48)? as f64;
                let cy_dest = rd_i32_le(rec, 52)? as f64;
                let off_bmi = rd_u32_le(rec, 56)? as usize;
                let cb_bmi = rd_u32_le(rec, 60)? as usize;
                let off_bits = rd_u32_le(rec, 64)? as usize;
                let cb_bits = rd_u32_le(rec, 68)? as usize;
                if off_bmi + cb_bmi <= rec.len() && off_bits + cb_bits <= rec.len() && cb_bmi >= 40
                {
                    let mut bmp = Vec::with_capacity(14 + cb_bmi + cb_bits);
                    let total_sz = (14 + cb_bmi + cb_bits) as u32;
                    let pix_off = (14 + cb_bmi) as u32;
                    bmp.extend_from_slice(b"BM");
                    bmp.extend_from_slice(&total_sz.to_le_bytes());
                    bmp.extend_from_slice(&0u32.to_le_bytes());
                    bmp.extend_from_slice(&pix_off.to_le_bytes());
                    bmp.extend_from_slice(&rec[off_bmi..off_bmi + cb_bmi]);
                    bmp.extend_from_slice(&rec[off_bits..off_bits + cb_bits]);
                    if let Some(sub_img) = decode_image_rgba(&bmp) {
                        let (p0x, p0y) = map_pt(
                            x_dest, y_dest, &world_xf, has_win_vp, win_org, win_ext, vp_org,
                            vp_ext, ref_x, ref_y, ref_w, ref_h,
                        );
                        let (p1x, p1y) = map_pt(
                            x_dest + cx_dest,
                            y_dest + cy_dest,
                            &world_xf,
                            has_win_vp,
                            win_org,
                            win_ext,
                            vp_org,
                            vp_ext,
                            ref_x,
                            ref_y,
                            ref_w,
                            ref_h,
                        );
                        blit_decoded_rect(&mut surface, &sub_img, p0x, p0y, p1x, p1y);
                    }
                }
            }
            76 if rec.len() >= 100 => {
                let x_dest = rd_i32_le(rec, 24)? as f64;
                let y_dest = rd_i32_le(rec, 28)? as f64;
                let cx_dest = rd_i32_le(rec, 32)? as f64;
                let cy_dest = rd_i32_le(rec, 36)? as f64;
                let off_bmi = rd_u32_le(rec, 84)? as usize;
                let cb_bmi = rd_u32_le(rec, 88)? as usize;
                let off_bits = rd_u32_le(rec, 92)? as usize;
                let cb_bits = rd_u32_le(rec, 96)? as usize;
                if off_bmi + cb_bmi <= rec.len() && off_bits + cb_bits <= rec.len() && cb_bmi >= 40
                {
                    let mut bmp = Vec::with_capacity(14 + cb_bmi + cb_bits);
                    let total_sz = (14 + cb_bmi + cb_bits) as u32;
                    let pix_off = (14 + cb_bmi) as u32;
                    bmp.extend_from_slice(b"BM");
                    bmp.extend_from_slice(&total_sz.to_le_bytes());
                    bmp.extend_from_slice(&0u32.to_le_bytes());
                    bmp.extend_from_slice(&pix_off.to_le_bytes());
                    bmp.extend_from_slice(&rec[off_bmi..off_bmi + cb_bmi]);
                    bmp.extend_from_slice(&rec[off_bits..off_bits + cb_bits]);
                    if let Some(sub_img) = decode_image_rgba(&bmp) {
                        let (p0x, p0y) = map_pt(
                            x_dest, y_dest, &world_xf, has_win_vp, win_org, win_ext, vp_org,
                            vp_ext, ref_x, ref_y, ref_w, ref_h,
                        );
                        let (p1x, p1y) = map_pt(
                            x_dest + cx_dest,
                            y_dest + cy_dest,
                            &world_xf,
                            has_win_vp,
                            win_org,
                            win_ext,
                            vp_org,
                            vp_ext,
                            ref_x,
                            ref_y,
                            ref_w,
                            ref_h,
                        );
                        blit_decoded_rect(&mut surface, &sub_img, p0x, p0y, p1x, p1y);
                    }
                }
            }
            118 if rec.len() >= 36 => {
                let n_ver = rd_u32_le(rec, 24)? as usize;
                let n_tri = rd_u32_le(rec, 28)? as usize;
                let ul_mode = rd_u32_le(rec, 32)?;
                let ver_base = 36usize;
                let rect_base = ver_base + n_ver * 16;
                if (ul_mode == 0 || ul_mode == 1)
                    && rec.len() >= rect_base + n_tri * 8
                    && n_ver >= 2
                {
                    for ri in 0..n_tri {
                        let ul_idx = rd_u32_le(rec, rect_base + ri * 8)? as usize;
                        let lr_idx = rd_u32_le(rec, rect_base + ri * 8 + 4)? as usize;
                        if ul_idx < n_ver && lr_idx < n_ver {
                            let vo0 = ver_base + ul_idx * 16;
                            let vo1 = ver_base + lr_idx * 16;
                            let (x0, y0) = map_pt(
                                rd_i32_le(rec, vo0)? as f64,
                                rd_i32_le(rec, vo0 + 4)? as f64,
                                &world_xf,
                                has_win_vp,
                                win_org,
                                win_ext,
                                vp_org,
                                vp_ext,
                                ref_x,
                                ref_y,
                                ref_w,
                                ref_h,
                            );
                            let (x1, y1) = map_pt(
                                rd_i32_le(rec, vo1)? as f64,
                                rd_i32_le(rec, vo1 + 4)? as f64,
                                &world_xf,
                                has_win_vp,
                                win_org,
                                win_ext,
                                vp_org,
                                vp_ext,
                                ref_x,
                                ref_y,
                                ref_w,
                                ref_h,
                            );
                            let c0 = PackedRgba::new(
                                (rd_u16_le(rec, vo0 + 8)? >> 8) as u8,
                                (rd_u16_le(rec, vo0 + 10)? >> 8) as u8,
                                (rd_u16_le(rec, vo0 + 12)? >> 8) as u8,
                                255,
                            );
                            let c1 = PackedRgba::new(
                                (rd_u16_le(rec, vo1 + 8)? >> 8) as u8,
                                (rd_u16_le(rec, vo1 + 10)? >> 8) as u8,
                                (rd_u16_le(rec, vo1 + 12)? >> 8) as u8,
                                255,
                            );
                            let rx0 = x0.min(x1).floor().max(0.0) as u32;
                            let rx1 = x0.max(x1).ceil().min(surface.width as f64) as u32;
                            let ry0 = y0.min(y1).floor().max(0.0) as u32;
                            let ry1 = y0.max(y1).ceil().min(surface.height as f64) as u32;
                            let span = if ul_mode == 0 {
                                (x1 - x0).abs().max(1.0)
                            } else {
                                (y1 - y0).abs().max(1.0)
                            };
                            let stride = surface.width as usize;
                            for py in ry0..ry1 {
                                for px in rx0..rx1 {
                                    let t_f = if ul_mode == 0 {
                                        (((px as f64) - x0.min(x1)) / span).clamp(0.0, 1.0)
                                    } else {
                                        (((py as f64) - y0.min(y1)) / span).clamp(0.0, 1.0)
                                    };
                                    let col =
                                        PackedRgba::lerp_q8(c0, c1, (t_f * 256.0).round() as u32);
                                    surface.pixels[(py as usize) * stride + (px as usize)] = col;
                                }
                            }
                        }
                    }
                }
            }
            24 if rec.len() >= 12 => {
                emf_text_color = RgbColor {
                    r: rec[8],
                    g: rec[9],
                    b: rec[10],
                };
            }
            82 if rec.len() >= 52 => {
                let ih = rd_u32_le(rec, 8)? as usize;
                let fh = (rd_i32_le(rec, 12)?.abs() as f64).max(6.0);
                let esc = (rd_i32_le(rec, 20)? as f64) * 0.1;
                let wt = rd_i32_le(rec, 28)?;
                set_handle(
                    &mut handles,
                    ih,
                    MetaGdiObj::Font {
                        height_log: fh,
                        angle_deg: esc,
                        bold: wt >= 600,
                    },
                );
            }
            83 | 84 if rec.len() >= 76 => {
                let ref_pt_x = rd_i32_le(rec, 36)? as f64;
                let ref_pt_y = rd_i32_le(rec, 40)? as f64;
                let n_chars = rd_u32_le(rec, 44)? as usize;
                let off_str = rd_u32_le(rec, 48)? as usize;
                if n_chars > 0 && n_chars < 4096 {
                    let txt = if rtype == 84 && off_str + n_chars * 2 <= rec.len() {
                        let mut u16s = Vec::with_capacity(n_chars);
                        for ci in 0..n_chars {
                            if let Some(u) = rd_u16_le(rec, off_str + ci * 2) {
                                if u != 0 {
                                    u16s.push(u);
                                }
                            }
                        }
                        String::from_utf16_lossy(&u16s)
                    } else if rtype == 83 && off_str + n_chars <= rec.len() {
                        String::from_utf8_lossy(&rec[off_str..off_str + n_chars]).into_owned()
                    } else {
                        String::new()
                    };
                    if !txt.is_empty() {
                        let (px, py) = map_pt(
                            ref_pt_x, ref_pt_y, &world_xf, has_win_vp, win_org, win_ext, vp_org,
                            vp_ext, ref_x, ref_y, ref_w, ref_h,
                        );
                        let h_px = (emf_font_h * unit_scale).clamp(6.0, 96.0);
                        draw_meta_vector_text(
                            &mut surface,
                            &txt,
                            px,
                            py,
                            h_px,
                            emf_font_ang,
                            emf_font_bold,
                            emf_text_color,
                        );
                    }
                }
            }
            44 if rec.len() >= 32 => {
                let l0 = rd_i32_le(rec, 8)? as f64;
                let t0 = rd_i32_le(rec, 12)? as f64;
                let r0 = rd_i32_le(rec, 16)? as f64;
                let b0 = rd_i32_le(rec, 20)? as f64;
                let (x0, y0) = map_pt(
                    l0, t0, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                let (x1, y1) = map_pt(
                    r0, b0, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                draw_meta_contours(
                    &mut surface,
                    &[FlattenedContour {
                        points: vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)],
                        closed: true,
                    }],
                    cur_brush,
                    cur_pen,
                    unit_scale,
                    even_odd,
                );
            }
            30 if rec.len() >= 24 => {
                let l0 = rd_i32_le(rec, 8)? as f64;
                let t0 = rd_i32_le(rec, 12)? as f64;
                let r0 = rd_i32_le(rec, 16)? as f64;
                let b0 = rd_i32_le(rec, 20)? as f64;
                let (x0, y0) = map_pt(
                    l0, t0, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                let (x1, y1) = map_pt(
                    r0, b0, &world_xf, has_win_vp, win_org, win_ext, vp_org, vp_ext, ref_x, ref_y,
                    ref_w, ref_h,
                );
                let clip = pptx5_model::PixelScissor {
                    min_x: x0.min(x1).floor().max(0.0) as u32,
                    min_y: y0.min(y1).floor().max(0.0) as u32,
                    max_x: x0.max(x1).ceil().min(surface.width as f64) as u32,
                    max_y: y0.max(y1).ceil().min(surface.height as f64) as u32,
                };
                surface.scissor = pptx5_model::PixelScissor {
                    min_x: surface.scissor.min_x.max(clip.min_x),
                    min_y: surface.scissor.min_y.max(clip.min_y),
                    max_x: surface.scissor.max_x.min(clip.max_x),
                    max_y: surface.scissor.max_y.min(clip.max_y),
                };
            }
            _ => {}
        }
        pos += rsize;
    }

    Some(DecodedImage {
        width: out_w,
        height: out_h,
        pixels: surface.pixels,
    })
}

pub(super) fn sample_ellipse_points(cx: f64, cy: f64, rx: f64, ry: f64) -> Vec<(f64, f64)> {
    let steps = 40usize;
    let mut pts = Vec::with_capacity(steps);
    for i in 0..steps {
        let a = (i as f64) * (2.0 * PI / (steps as f64));
        pts.push((cx + rx * a.cos(), cy + ry * a.sin()));
    }
    pts
}

pub(super) fn draw_meta_contours(
    surface: &mut RasterSurface,
    contours: &[FlattenedContour],
    brush: Option<RgbColor>,
    pen: Option<(RgbColor, f64)>,
    unit_scale: f64,
    even_odd: bool,
) {
    if let Some(fc) = brush {
        let edges = build_directed_edges(contours, &Affine2D::IDENTITY);
        let shader = PaintShader::Solid(PackedRgba::from_rgb(fc, 255));
        surface.fill_edges(&edges, even_odd, &shader);
    }
    if let Some((sc, sw_log)) = pen {
        let sw_px = (sw_log * unit_scale).clamp(1.0, 24.0);
        let st = StrokeStyle {
            color: sc,
            alpha: 255,
            width: Emu((sw_px * 9525.0).round() as i64),
            dash: DashPreset::Solid,
            head_end: ArrowEndKind::None,
            tail_end: ArrowEndKind::None,
        };
        let s_edges = extrude_stroke_edges(contours, &Affine2D::IDENTITY, &st, 1.0 / 9525.0);
        let shader = PaintShader::Solid(PackedRgba::from_rgb(sc, 255));
        surface.fill_edges(&s_edges, false, &shader);
    }
}

pub(super) fn blit_decoded_rect(
    surface: &mut RasterSurface,
    img: &DecodedImage,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
) {
    let min_x = x0.min(x1).floor().max(0.0) as u32;
    let max_x = x0.max(x1).ceil().min(surface.width as f64) as u32;
    let min_y = y0.min(y1).floor().max(0.0) as u32;
    let max_y = y0.max(y1).ceil().min(surface.height as f64) as u32;
    let w = (x1 - x0).abs().max(1.0);
    let h = (y1 - y0).abs().max(1.0);
    let stride = surface.width as usize;
    for py in min_y..max_y {
        let v = (((py as f64) + 0.5 - y0.min(y1)) / h).clamp(0.0, 1.0);
        for px in min_x..max_x {
            let u = (((px as f64) + 0.5 - x0.min(x1)) / w).clamp(0.0, 1.0);
            let src = img.sample_bilinear(u, v, 255);
            if src.a() > 0 {
                let idx = (py as usize) * stride + (px as usize);
                surface.pixels[idx] = PackedRgba::blend_over(src, surface.pixels[idx]);
            }
        }
    }
}

pub(super) fn vector_glyph_strokes(ch: char) -> &'static [&'static [(f64, f64)]] {
    match ch.to_ascii_uppercase() {
        'A' => &[
            &[(0.0, 1.0), (0.5, 0.0), (1.0, 1.0)],
            &[(0.2, 0.65), (0.8, 0.65)],
        ],
        'B' => &[
            &[
                (0.0, 0.0),
                (0.0, 1.0),
                (0.75, 1.0),
                (0.9, 0.75),
                (0.7, 0.5),
                (0.0, 0.5),
            ],
            &[(0.0, 0.0), (0.7, 0.0), (0.85, 0.25), (0.7, 0.5)],
        ],
        'C' => &[&[
            (0.95, 0.18),
            (0.65, 0.0),
            (0.25, 0.0),
            (0.0, 0.25),
            (0.0, 0.75),
            (0.25, 1.0),
            (0.65, 1.0),
            (0.95, 0.82),
        ]],
        'D' => &[&[
            (0.0, 0.0),
            (0.0, 1.0),
            (0.65, 1.0),
            (0.95, 0.7),
            (0.95, 0.3),
            (0.65, 0.0),
            (0.0, 0.0),
        ]],
        'E' => &[
            &[(0.9, 0.0), (0.0, 0.0), (0.0, 1.0), (0.9, 1.0)],
            &[(0.0, 0.5), (0.75, 0.5)],
        ],
        'F' => &[
            &[(0.9, 0.0), (0.0, 0.0), (0.0, 1.0)],
            &[(0.0, 0.5), (0.75, 0.5)],
        ],
        'G' => &[&[
            (0.95, 0.18),
            (0.65, 0.0),
            (0.25, 0.0),
            (0.0, 0.25),
            (0.0, 0.75),
            (0.25, 1.0),
            (0.85, 1.0),
            (0.85, 0.55),
            (0.5, 0.55),
        ]],
        'H' => &[
            &[(0.0, 0.0), (0.0, 1.0)],
            &[(1.0, 0.0), (1.0, 1.0)],
            &[(0.0, 0.5), (1.0, 0.5)],
        ],
        'I' => &[
            &[(0.2, 0.0), (0.8, 0.0)],
            &[(0.5, 0.0), (0.5, 1.0)],
            &[(0.2, 1.0), (0.8, 1.0)],
        ],
        'J' => &[&[(0.8, 0.0), (0.8, 0.8), (0.55, 1.0), (0.2, 1.0), (0.05, 0.8)]],
        'K' => &[
            &[(0.0, 0.0), (0.0, 1.0)],
            &[(0.9, 0.0), (0.0, 0.55), (0.95, 1.0)],
        ],
        'L' => &[&[(0.0, 0.0), (0.0, 1.0), (0.9, 1.0)]],
        'M' => &[&[(0.0, 1.0), (0.0, 0.0), (0.5, 0.6), (1.0, 0.0), (1.0, 1.0)]],
        'N' => &[&[(0.0, 1.0), (0.0, 0.0), (1.0, 1.0), (1.0, 0.0)]],
        'O' | '0' => &[&[
            (0.25, 0.0),
            (0.75, 0.0),
            (1.0, 0.25),
            (1.0, 0.75),
            (0.75, 1.0),
            (0.25, 1.0),
            (0.0, 0.75),
            (0.0, 0.25),
            (0.25, 0.0),
        ]],
        'P' => &[&[
            (0.0, 1.0),
            (0.0, 0.0),
            (0.75, 0.0),
            (0.95, 0.25),
            (0.75, 0.5),
            (0.0, 0.5),
        ]],
        'Q' => &[
            &[
                (0.25, 0.0),
                (0.75, 0.0),
                (1.0, 0.25),
                (1.0, 0.75),
                (0.75, 1.0),
                (0.25, 1.0),
                (0.0, 0.75),
                (0.0, 0.25),
                (0.25, 0.0),
            ],
            &[(0.6, 0.65), (1.05, 1.05)],
        ],
        'R' => &[
            &[
                (0.0, 1.0),
                (0.0, 0.0),
                (0.75, 0.0),
                (0.95, 0.25),
                (0.75, 0.5),
                (0.0, 0.5),
            ],
            &[(0.55, 0.5), (0.95, 1.0)],
        ],
        'S' | '5' => &[&[
            (0.9, 0.15),
            (0.65, 0.0),
            (0.2, 0.0),
            (0.05, 0.22),
            (0.2, 0.48),
            (0.8, 0.55),
            (0.95, 0.78),
            (0.75, 1.0),
            (0.2, 1.0),
            (0.05, 0.85),
        ]],
        'T' => &[&[(0.0, 0.0), (1.0, 0.0)], &[(0.5, 0.0), (0.5, 1.0)]],
        'U' => &[&[
            (0.0, 0.0),
            (0.0, 0.78),
            (0.25, 1.0),
            (0.75, 1.0),
            (1.0, 0.78),
            (1.0, 0.0),
        ]],
        'V' => &[&[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)]],
        'W' => &[&[(0.0, 0.0), (0.25, 1.0), (0.5, 0.4), (0.75, 1.0), (1.0, 0.0)]],
        'X' => &[&[(0.0, 0.0), (1.0, 1.0)], &[(1.0, 0.0), (0.0, 1.0)]],
        'Y' => &[
            &[(0.0, 0.0), (0.5, 0.5), (1.0, 0.0)],
            &[(0.5, 0.5), (0.5, 1.0)],
        ],
        'Z' | '2' => &[&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]],
        '1' => &[
            &[(0.25, 0.2), (0.5, 0.0), (0.5, 1.0)],
            &[(0.2, 1.0), (0.8, 1.0)],
        ],
        '3' => &[&[
            (0.1, 0.0),
            (0.85, 0.0),
            (0.5, 0.45),
            (0.9, 0.65),
            (0.8, 1.0),
            (0.1, 1.0),
        ]],
        '4' => &[&[(0.75, 1.0), (0.75, 0.0), (0.05, 0.68), (0.95, 0.68)]],
        '6' => &[&[
            (0.85, 0.0),
            (0.2, 0.0),
            (0.0, 0.35),
            (0.0, 0.8),
            (0.25, 1.0),
            (0.75, 1.0),
            (0.95, 0.75),
            (0.75, 0.5),
            (0.0, 0.5),
        ]],
        '7' => &[&[(0.05, 0.0), (0.95, 0.0), (0.35, 1.0)]],
        '8' => &[&[
            (0.2, 0.0),
            (0.8, 0.0),
            (0.95, 0.25),
            (0.2, 0.55),
            (0.05, 0.8),
            (0.2, 1.0),
            (0.8, 1.0),
            (0.95, 0.8),
            (0.8, 0.55),
            (0.05, 0.25),
            (0.2, 0.0),
        ]],
        '9' => &[&[
            (0.95, 0.5),
            (0.25, 0.5),
            (0.05, 0.25),
            (0.25, 0.0),
            (0.75, 0.0),
            (0.95, 0.25),
            (0.95, 0.85),
            (0.65, 1.0),
            (0.15, 1.0),
        ]],
        '-' => &[&[(0.15, 0.5), (0.85, 0.5)]],
        '+' => &[&[(0.15, 0.5), (0.85, 0.5)], &[(0.5, 0.2), (0.5, 0.8)]],
        '.' => &[&[
            (0.45, 0.9),
            (0.55, 0.9),
            (0.55, 1.0),
            (0.45, 1.0),
            (0.45, 0.9),
        ]],
        ':' => &[&[(0.45, 0.3), (0.55, 0.3)], &[(0.45, 0.8), (0.55, 0.8)]],
        '/' => &[&[(0.1, 1.0), (0.9, 0.0)]],
        ' ' => &[],
        _ => &[&[
            (0.15, 0.15),
            (0.85, 0.15),
            (0.85, 0.85),
            (0.15, 0.85),
            (0.15, 0.15),
        ]],
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_meta_vector_text(
    surface: &mut RasterSurface,
    text: &str,
    origin_x: f64,
    origin_y: f64,
    height_px: f64,
    angle_deg: f64,
    bold: bool,
    color: RgbColor,
) {
    let char_h = (height_px * 0.76).max(4.0);
    let char_w = char_h * 0.56;
    let adv_w = char_w * 1.32;
    let sw_px = if bold {
        (char_h * 0.14).clamp(1.2, 6.0)
    } else {
        (char_h * 0.095).clamp(1.0, 4.0)
    };
    let rad = -angle_deg * (PI / 180.0);
    let (sa, ca) = rad.sin_cos();

    let mut contours = Vec::new();
    let mut cursor = 0.0f64;
    for ch in text.chars() {
        for poly in vector_glyph_strokes(ch) {
            let mut pts = Vec::with_capacity(poly.len());
            for &(ux, uy) in *poly {
                let lx = cursor + ux * char_w;
                let ly = uy * char_h;
                let rx = origin_x + lx * ca - ly * sa;
                let ry = origin_y + lx * sa + ly * ca;
                pts.push((rx, ry));
            }
            if pts.len() >= 2 {
                contours.push(FlattenedContour {
                    points: pts,
                    closed: false,
                });
            }
        }
        cursor += adv_w;
    }

    if !contours.is_empty() {
        draw_meta_contours(surface, &contours, None, Some((color, sw_px)), 1.0, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wmfc_embedded_emf_inside_wmf_reassembles_and_renders() {
        let mut emf = vec![0u8; 108 + 32 + 20];
        emf[0..4].copy_from_slice(&1u32.to_le_bytes());
        emf[4..8].copy_from_slice(&108u32.to_le_bytes());
        emf[8..12].copy_from_slice(&0i32.to_le_bytes());
        emf[12..16].copy_from_slice(&0i32.to_le_bytes());
        emf[16..20].copy_from_slice(&100i32.to_le_bytes());
        emf[20..24].copy_from_slice(&100i32.to_le_bytes());
        emf[40..44].copy_from_slice(&0x464D_4520u32.to_le_bytes());
        emf[44..48].copy_from_slice(&0x0001_0000u32.to_le_bytes());
        let total_emf = emf.len() as u32;
        emf[48..52].copy_from_slice(&total_emf.to_le_bytes());
        emf[52..56].copy_from_slice(&3u32.to_le_bytes());

        let r_off = 108usize;
        emf[r_off..r_off + 4].copy_from_slice(&44u32.to_le_bytes());
        emf[r_off + 4..r_off + 8].copy_from_slice(&32u32.to_le_bytes());
        emf[r_off + 8..r_off + 12].copy_from_slice(&10i32.to_le_bytes());
        emf[r_off + 12..r_off + 16].copy_from_slice(&10i32.to_le_bytes());
        emf[r_off + 16..r_off + 20].copy_from_slice(&90i32.to_le_bytes());
        emf[r_off + 20..r_off + 24].copy_from_slice(&90i32.to_le_bytes());

        let e_off = r_off + 32;
        emf[e_off..e_off + 4].copy_from_slice(&14u32.to_le_bytes());
        emf[e_off + 4..e_off + 8].copy_from_slice(&20u32.to_le_bytes());

        let mut wmf = Vec::new();
        wmf.extend_from_slice(&1u16.to_le_bytes());
        wmf.extend_from_slice(&9u16.to_le_bytes());
        wmf.extend_from_slice(&0x0300u16.to_le_bytes());
        wmf.extend_from_slice(&0u32.to_le_bytes());
        wmf.extend_from_slice(&0u16.to_le_bytes());
        wmf.extend_from_slice(&0u32.to_le_bytes());
        wmf.extend_from_slice(&0u16.to_le_bytes());

        let mut esc_payload = vec![0u8; 38 + emf.len()];
        esc_payload[0..2].copy_from_slice(&0x000Fu16.to_le_bytes());
        esc_payload[2..4].copy_from_slice(&((34 + emf.len()) as u16).to_le_bytes());
        esc_payload[4..8].copy_from_slice(b"WMFC");
        esc_payload[8..12].copy_from_slice(&1u32.to_le_bytes());
        esc_payload[22..26].copy_from_slice(&(emf.len() as u32).to_le_bytes());
        esc_payload[26..30].copy_from_slice(&(emf.len() as u32).to_le_bytes());
        esc_payload[30..34].copy_from_slice(&0u32.to_le_bytes());
        esc_payload[38..].copy_from_slice(&emf);
        if esc_payload.len() % 2 != 0 {
            esc_payload.push(0);
        }
        let rec_words = (6 + esc_payload.len()) / 2;
        wmf.extend_from_slice(&(rec_words as u32).to_le_bytes());
        wmf.extend_from_slice(&0x0626u16.to_le_bytes());
        wmf.extend_from_slice(&esc_payload);

        wmf.extend_from_slice(&3u32.to_le_bytes());
        wmf.extend_from_slice(&0u16.to_le_bytes());
        let total_words = (wmf.len() / 2) as u32;
        wmf[6..10].copy_from_slice(&total_words.to_le_bytes());

        let img = decode_wmf_rgba(&wmf).expect("WMFC embedded EMF decoded");
        assert_eq!(img.width, 256);
        assert!(img.pixels.iter().any(|p| p.a() > 0));
    }
}
