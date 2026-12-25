use crate::{build_directed_edges, extrude_stroke_edges, DirectedEdge, PaintShader, RasterSurface};
use pptx5_geom::{
    build_projected_extrusion_mesh, CameraProjector3D, FlattenedContour, ProjectedExtrusionMesh,
};
use pptx5_model::{
    Affine2D, DashPreset, Emu, EvaluatedLightRig, MaterialBlinnPhong, PackedRgba, RgbColor,
    StrokeStyle, ThreeDProperties,
};

pub fn build_camera_projector_for_shape(
    props: &ThreeDProperties,
    local_w_px: f64,
    local_h_px: f64,
    emu_to_px: f64,
) -> CameraProjector3D {
    let (lat_deg, lon_deg, rev_deg, fov_deg, (ob_x, ob_y)) = props.camera.resolved_angles_and_fov();
    let zoom = if props.camera.zoom_100k <= 0 {
        1.0
    } else {
        (props.camera.zoom_100k as f64) / 100_000.0
    };
    let ref_ext = local_w_px.max(local_h_px).max(32.0) * 2.2;
    let z_anchor_px = (props.z_anchor.0 as f64) * emu_to_px;
    CameraProjector3D::from_angles_and_oblique(
        lat_deg,
        lon_deg,
        rev_deg,
        fov_deg,
        ob_x,
        ob_y,
        zoom,
        local_w_px * 0.5,
        local_h_px * 0.5,
        ref_ext,
        z_anchor_px,
    )
}

#[inline]
pub fn evaluate_blinn_phong_rgb(
    base: PackedRgba,
    normal_cam: [f64; 3],
    rig: &EvaluatedLightRig,
    mat: &MaterialBlinnPhong,
    edge_factor: f64,
) -> PackedRgba {
    if base.a() == 0 {
        return PackedRgba::TRANSPARENT;
    }
    let br = (base.r() as f64) / 255.0;
    let bg = (base.g() as f64) / 255.0;
    let bb = (base.b() as f64) / 255.0;

    let mut ref_front = rig.ambient[1] * mat.ambient;
    for i in 0..rig.light_count {
        let l = &rig.lights[i];
        let f_ndotl = l.dir[2].max(0.0);
        ref_front += f_ndotl * l.intensity * mat.diffuse;
    }
    let gain = (1.0 / ref_front.max(0.35)).clamp(0.85, 1.65);

    let mut acc_r = br * rig.ambient[0] * mat.ambient * gain;
    let mut acc_g = bg * rig.ambient[1] * mat.ambient * gain;
    let mut acc_b = bb * rig.ambient[2] * mat.ambient * gain;

    let view_dir = [0.0, 0.0, 1.0];
    let n = normal_cam;

    for i in 0..rig.light_count {
        let l = &rig.lights[i];
        let ndotl = (n[0] * l.dir[0] + n[1] * l.dir[1] + n[2] * l.dir[2]).max(0.0);
        if ndotl > 0.0 {
            let diff = ndotl * l.intensity * mat.diffuse * gain;
            acc_r += br * l.color[0] * diff;
            acc_g += bg * l.color[1] * diff;
            acc_b += bb * l.color[2] * diff;

            if mat.specular > 1e-4 {
                let hx_raw = l.dir[0] + view_dir[0];
                let hy_raw = l.dir[1] + view_dir[1];
                let hz_raw = l.dir[2] + view_dir[2];
                let h_len = (hx_raw * hx_raw + hy_raw * hy_raw + hz_raw * hz_raw)
                    .sqrt()
                    .max(1e-9);
                let ndoth = ((n[0] * hx_raw + n[1] * hy_raw + n[2] * hz_raw) / h_len).max(0.0);
                let spec_val = ndoth.powf(mat.shininess) * l.intensity * mat.specular;

                let sr = (1.0 - mat.metallic_tint) + mat.metallic_tint * br;
                let sg = (1.0 - mat.metallic_tint) + mat.metallic_tint * bg;
                let sb = (1.0 - mat.metallic_tint) + mat.metallic_tint * bb;

                acc_r += sr * l.color[0] * spec_val;
                acc_g += sg * l.color[1] * spec_val;
                acc_b += sb * l.color[2] * spec_val;
            }
        }
    }

    if mat.edge_darken.abs() > 1e-4 {
        let mul = (1.0 - mat.edge_darken * edge_factor).clamp(0.25, 1.35);
        acc_r *= mul;
        acc_g *= mul;
        acc_b *= mul;
    }

    let out_r = (acc_r * 255.0).round().clamp(0.0, 255.0) as u8;
    let out_g = (acc_g * 255.0).round().clamp(0.0, 255.0) as u8;
    let out_b = (acc_b * 255.0).round().clamp(0.0, 255.0) as u8;
    let out_a = ((base.a() as f64) * mat.opacity_mul)
        .round()
        .clamp(0.0, 255.0) as u8;
    PackedRgba::new(out_r, out_g, out_b, out_a)
}

fn compute_chamfer_sdf_px(mask: &[u8], w: usize, h: usize) -> Vec<f32> {
    let inf = 1.0e6f32;
    let mut dist = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            if mask[idx] == 0 {
                dist[idx] = 0.0;
            } else if x == 0 || y == 0 || x + 1 == w || y + 1 == h {
                dist[idx] = 1.0;
            } else {
                dist[idx] = inf;
            }
        }
    }

    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            let mut d = dist[idx];
            if d == 0.0 {
                continue;
            }
            if x > 0 {
                d = d.min(dist[idx - 1] + 1.0);
            }
            if y > 0 {
                d = d.min(dist[idx - w] + 1.0);
                if x > 0 {
                    d = d.min(dist[idx - w - 1] + std::f32::consts::SQRT_2);
                }
                if x + 1 < w {
                    d = d.min(dist[idx - w + 1] + std::f32::consts::SQRT_2);
                }
            }
            dist[idx] = d;
        }
    }

    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let idx = y * w + x;
            let mut d = dist[idx];
            if d == 0.0 {
                continue;
            }
            if x + 1 < w {
                d = d.min(dist[idx + 1] + 1.0);
            }
            if y + 1 < h {
                d = d.min(dist[idx + w] + 1.0);
                if x + 1 < w {
                    d = d.min(dist[idx + w + 1] + std::f32::consts::SQRT_2);
                }
                if x > 0 {
                    d = d.min(dist[idx + w - 1] + std::f32::consts::SQRT_2);
                }
            }
            dist[idx] = d;
        }
    }

    dist
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_3d_shape_subpath(
    surface: &mut RasterSurface,
    local_contours: &[FlattenedContour],
    even_odd: bool,
    affine_px: &Affine2D,
    base_shader: &PaintShader<'_>,
    representative_base_rgb: RgbColor,
    props: &ThreeDProperties,
    local_w_px: f64,
    local_h_px: f64,
    emu_to_px: f64,
) -> (Vec<FlattenedContour>, ProjectedExtrusionMesh) {
    let proj = build_camera_projector_for_shape(props, local_w_px, local_h_px, emu_to_px);
    let ext_px = ((props.extrusion_h.0 as f64) * emu_to_px).max(0.0);
    let mat = props.material.coefficients();
    let rig = props.light_rig.evaluate();

    let mesh =
        build_projected_extrusion_mesh(local_contours, &proj, ext_px, mat.opacity_mul >= 0.99);

    let ext_base_color = match props.extrusion_color {
        Some((c, a)) => PackedRgba::from_rgb(c, a),
        None => PackedRgba::from_rgb(representative_base_rgb, 255),
    };

    for wall in &mesh.side_walls_back_to_front {
        let lit_wall = evaluate_blinn_phong_rgb(ext_base_color, wall.cam_normal, &rig, &mat, 0.25);
        let quad_contour = FlattenedContour {
            points: wall.quad.to_vec(),
            closed: true,
        };
        let wall_edges = build_directed_edges(&[quad_contour], affine_px);
        let wall_shader = PaintShader::Solid(lit_wall);
        surface.fill_edges(&wall_edges, false, &wall_shader);
    }

    let front_edges = build_directed_edges(&mesh.front_contours, affine_px);
    if !front_edges.is_empty() && !mat.wireframe {
        shade_beveled_front_face(
            surface,
            &front_edges,
            even_odd,
            base_shader,
            &proj,
            props,
            &rig,
            &mat,
            emu_to_px,
        );
    }

    if props.contour_w.0 > 0 {
        let (cc, ca) = props
            .contour_color
            .unwrap_or((representative_base_rgb, 255));
        let contour_stroke = StrokeStyle {
            color: cc,
            alpha: ca,
            width: Emu(props.contour_w.0),
            dash: DashPreset::Solid,
            head_end: pptx5_model::ArrowEndKind::None,
            tail_end: pptx5_model::ArrowEndKind::None,
        };
        let rim_edges =
            extrude_stroke_edges(&mesh.front_contours, affine_px, &contour_stroke, emu_to_px);
        let rim_shader = PaintShader::Solid(PackedRgba::from_rgb(cc, ca));
        surface.fill_edges(&rim_edges, false, &rim_shader);
    }

    (mesh.front_contours.clone(), mesh)
}

#[allow(clippy::too_many_arguments)]
fn shade_beveled_front_face(
    surface: &mut RasterSurface,
    edges: &[DirectedEdge],
    even_odd: bool,
    base_shader: &PaintShader<'_>,
    proj: &CameraProjector3D,
    props: &ThreeDProperties,
    rig: &EvaluatedLightRig,
    mat: &MaterialBlinnPhong,
    emu_to_px: f64,
) {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for e in edges {
        min_x = min_x.min(e.x0.min(e.x1));
        max_x = max_x.max(e.x0.max(e.x1));
        min_y = min_y.min(e.y0);
        max_y = max_y.max(e.y1);
    }

    let sc = surface.scissor.clamp_to(surface.width, surface.height);
    if sc.is_empty() {
        return;
    }

    let rx0 = (min_x.floor() as i32 - 2).max(0) as usize;
    let ry0 = (min_y.floor() as i32 - 2).max(0) as usize;
    let rx1 = (max_x.ceil() as i32 + 2).min(surface.width as i32).max(0) as usize;
    let ry1 = (max_y.ceil() as i32 + 2).min(surface.height as i32).max(0) as usize;
    if rx0 >= rx1 || ry0 >= ry1 {
        return;
    }

    let rw = rx1 - rx0;
    let rh = ry1 - ry0;
    if rw * rh > 4_200_000 {
        surface.fill_edges(edges, even_odd, base_shader);
        return;
    }

    let mut cov = vec![0u8; rw * rh];
    let ss_offsets = [0.125, 0.375, 0.625, 0.875];
    let mut crossings: Vec<(f64, i32)> = Vec::with_capacity(edges.len());

    for ly in 0..rh {
        let py_f = (ry0 + ly) as f64;
        let row_cov = &mut cov[ly * rw..(ly + 1) * rw];
        for &off_y in &ss_offsets {
            let sample_y = py_f + off_y;
            crossings.clear();
            for e in edges {
                if sample_y >= e.y0 && sample_y < e.y1 {
                    let ix = e.x0 + (sample_y - e.y0) * (e.x1 - e.x0) * e.inv_dy;
                    crossings.push((ix, e.dir));
                }
            }
            if crossings.len() < 2 {
                continue;
            }
            crossings.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            if even_odd {
                let mut idx = 0;
                while idx + 1 < crossings.len() {
                    accum_row_span(row_cov, rx0, rx1, crossings[idx].0, crossings[idx + 1].0);
                    idx += 2;
                }
            } else {
                let mut winding = 0i32;
                let mut seg_start = 0.0f64;
                for &(ix, dir) in &crossings {
                    let prev = winding;
                    winding += dir;
                    if prev == 0 && winding != 0 {
                        seg_start = ix;
                    } else if prev != 0 && winding == 0 {
                        accum_row_span(row_cov, rx0, rx1, seg_start, ix);
                    }
                }
            }
        }
    }

    let (bevel_prst, bevel_w_px, bevel_h_px) = match props.top_bevel.or(props.bottom_bevel) {
        Some(b) => (
            b.preset,
            ((b.width.0 as f64) * emu_to_px).max(0.0),
            ((b.height.0 as f64) * emu_to_px).max(0.0),
        ),
        None => (pptx5_model::BevelPresetType::Circle, 0.0, 0.0),
    };

    let sdf = if bevel_w_px >= 0.75 {
        Some(compute_chamfer_sdf_px(&cov, rw, rh))
    } else {
        None
    };

    let flat_cam_n = proj.transform_normal(0.0, 0.0, 1.0);
    let stride = surface.width as usize;

    for ly in 0..rh {
        let py = ry0 + ly;
        if py < (sc.min_y as usize) || py >= (sc.max_y as usize) {
            continue;
        }
        for lx in 0..rw {
            let px = rx0 + lx;
            if px < (sc.min_x as usize) || px >= (sc.max_x as usize) {
                continue;
            }
            let c16 = cov[ly * rw + lx] as u32;
            if c16 == 0 {
                continue;
            }
            let base = base_shader.sample(px as u32, py as u32);
            if base.a() == 0 {
                continue;
            }

            let (cam_n, edge_fac) = if let Some(ref dist_grid) = sdf {
                let d_px = dist_grid[ly * rw + lx] as f64;
                if d_px < bevel_w_px && bevel_w_px > 0.5 {
                    let d_norm = (d_px / bevel_w_px).clamp(0.0, 1.0);
                    let (_, slope_profile) = bevel_prst.eval_height_and_slope(d_norm);
                    let dz_dd = slope_profile * (bevel_h_px / bevel_w_px.max(0.5));

                    let dl = if lx > 0 {
                        dist_grid[ly * rw + lx - 1] as f64
                    } else {
                        0.0
                    };
                    let dr = if lx + 1 < rw {
                        dist_grid[ly * rw + lx + 1] as f64
                    } else {
                        0.0
                    };
                    let du = if ly > 0 {
                        dist_grid[(ly - 1) * rw + lx] as f64
                    } else {
                        0.0
                    };
                    let dd = if ly + 1 < rh {
                        dist_grid[(ly + 1) * rw + lx] as f64
                    } else {
                        0.0
                    };

                    let gx = 0.5 * (dr - dl);
                    let gy = 0.5 * (dd - du);
                    let g_len = gx.hypot(gy);
                    if g_len > 1e-4 {
                        let in_x = gx / g_len;
                        let in_y = gy / g_len;
                        let lnx = -in_x * dz_dd;
                        let lny = -in_y * dz_dd;
                        let lnz = 1.0;
                        (proj.transform_normal(lnx, lny, lnz), 1.0 - d_norm)
                    } else {
                        (flat_cam_n, 1.0 - d_norm)
                    }
                } else {
                    (flat_cam_n, 0.0)
                }
            } else {
                (flat_cam_n, 0.0)
            };

            let lit = evaluate_blinn_phong_rgb(base, cam_n, rig, mat, edge_fac);
            let cov_alpha = (((lit.a() as u32) * c16) >> 4).min(255) as u8;
            if cov_alpha > 0 {
                let src = PackedRgba::new(lit.r(), lit.g(), lit.b(), cov_alpha);
                let dst_idx = py * stride + px;
                surface.pixels[dst_idx] = PackedRgba::blend_over(src, surface.pixels[dst_idx]);
            }
        }
    }
}

#[inline]
fn accum_row_span(row_cov: &mut [u8], rx0: usize, rx1: usize, x_start: f64, x_end: f64) {
    let xs = x_start.min(x_end).max(rx0 as f64);
    let xe = x_start.max(x_end).min(rx1 as f64);
    if xe <= xs {
        return;
    }
    let p_first = (xs.floor() as usize).max(rx0);
    let p_last = ((xe.ceil() as usize).min(rx1)).saturating_sub(1);
    let sub_offs = [0.125, 0.375, 0.625, 0.875];
    for p in p_first..=p_last {
        let pf = p as f64;
        let local_i = p - rx0;
        if pf >= xs && pf + 1.0 <= xe {
            row_cov[local_i] = row_cov[local_i].saturating_add(4);
        } else {
            let mut hits = 0u8;
            for &so in &sub_offs {
                let sx = pf + so;
                if sx >= xs && sx < xe {
                    hits += 1;
                }
            }
            row_cov[local_i] = row_cov[local_i].saturating_add(hits);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pptx5_model::{
        BevelContourSpec, BevelPresetType, Camera3DSpec, LightRigDirection, LightRigSpec,
        LightRigType, PresetCameraType, PresetMaterialType,
    };

    #[test]
    fn bevel_and_extrusion_shader_renders_lit_pixels_into_surface() {
        let mut surface = RasterSurface::new(160, 120, PackedRgba::WHITE);
        let rect = FlattenedContour {
            points: vec![(0.0, 0.0), (80.0, 0.0), (80.0, 50.0), (0.0, 50.0)],
            closed: true,
        };
        let props = ThreeDProperties {
            camera: Camera3DSpec {
                preset: PresetCameraType::IsometricTopUp,
                fov_60k: None,
                zoom_100k: 100_000,
                rot_override: None,
            },
            light_rig: LightRigSpec {
                rig: LightRigType::ThreePt,
                dir: LightRigDirection::TopLeft,
                rot_override: None,
            },
            has_scene3d: true,
            top_bevel: Some(BevelContourSpec {
                preset: BevelPresetType::Circle,
                width: Emu(76_200),
                height: Emu(76_200),
            }),
            bottom_bevel: None,
            extrusion_h: Emu(114_300),
            contour_w: Emu(12_700),
            z_anchor: Emu(0),
            material: PresetMaterialType::Plastic,
            extrusion_color: None,
            contour_color: Some((
                RgbColor {
                    r: 20,
                    g: 40,
                    b: 90,
                },
                255,
            )),
        };
        let aff = Affine2D::translation(40.0, 35.0);
        let base_c = RgbColor {
            r: 68,
            g: 114,
            b: 196,
        };
        let shader = PaintShader::Solid(PackedRgba::from_rgb(base_c, 255));
        let (_, mesh) = render_3d_shape_subpath(
            &mut surface,
            &[rect],
            false,
            &aff,
            &shader,
            base_c,
            &props,
            80.0,
            50.0,
            96.0 / 914_400.0,
        );
        assert!(!mesh.side_walls_back_to_front.is_empty());
        let non_white = surface
            .pixels
            .iter()
            .filter(|p| **p != PackedRgba::WHITE)
            .count();
        assert!(non_white > 1000);
    }
}
