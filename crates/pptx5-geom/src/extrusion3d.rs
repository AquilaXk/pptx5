use crate::FlattenedContour;
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy)]
pub struct CameraProjector3D {
    pub m: [[f64; 3]; 3],
    pub fov_deg: f64,
    pub ref_extent: f64,
    pub center_x: f64,
    pub center_y: f64,
    pub z_anchor: f64,
}

impl CameraProjector3D {
    pub fn from_angles_and_oblique(
        angles_fov_deg: [f64; 4],
        oblique: (f64, f64),
        zoom: f64,
        center: (f64, f64),
        ref_extent: f64,
        z_anchor: f64,
    ) -> Self {
        let [lat_deg, lon_deg, rev_deg, fov_deg] = angles_fov_deg;
        let (oblique_x, oblique_y) = oblique;
        let (center_x, center_y) = center;
        let (sx, cx) = (lat_deg * (PI / 180.0)).sin_cos();
        let (sy, cy) = (-lon_deg * (PI / 180.0)).sin_cos();
        let (sz, cz) = (rev_deg * (PI / 180.0)).sin_cos();

        let rx = [[1.0, 0.0, 0.0], [0.0, cx, -sx], [0.0, sx, cx]];
        let ry = [[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]];
        let rz = [[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]];

        let rxy = mul3(&rx, &ry);
        let mut m = mul3(&rz, &rxy);

        if oblique_x.abs() > 1e-6 || oblique_y.abs() > 1e-6 {
            let sh = [
                [1.0, 0.0, oblique_x],
                [0.0, 1.0, oblique_y],
                [0.0, 0.0, 1.0],
            ];
            m = mul3(&sh, &m);
        }

        let z_scale = zoom.clamp(0.1, 8.0);
        if (z_scale - 1.0).abs() > 1e-6 {
            for row in &mut m {
                for col in row.iter_mut() {
                    *col *= z_scale;
                }
            }
        }

        Self {
            m,
            fov_deg,
            ref_extent: ref_extent.max(1.0),
            center_x,
            center_y,
            z_anchor,
        }
    }

    #[inline]
    pub fn transform_normal(&self, nx: f64, ny: f64, nz: f64) -> [f64; 3] {
        let tx = self.m[0][0] * nx + self.m[0][1] * ny + self.m[0][2] * nz;
        let ty = self.m[1][0] * nx + self.m[1][1] * ny + self.m[1][2] * nz;
        let tz = self.m[2][0] * nx + self.m[2][1] * ny + self.m[2][2] * nz;
        let len = (tx * tx + ty * ty + tz * tz).sqrt().max(1e-9);
        [tx / len, ty / len, tz / len]
    }

    #[inline]
    pub fn project_local_point(&self, lx: f64, ly: f64, lz: f64) -> (f64, f64, f64) {
        let dx = lx - self.center_x;
        let dy = ly - self.center_y;
        let dz = lz + self.z_anchor;

        let vx = self.m[0][0] * dx + self.m[0][1] * dy + self.m[0][2] * dz;
        let vy = self.m[1][0] * dx + self.m[1][1] * dy + self.m[1][2] * dz;
        let vz = self.m[2][0] * dx + self.m[2][1] * dy + self.m[2][2] * dz;

        if self.fov_deg <= 0.5 {
            return (self.center_x + vx, self.center_y + vy, vz);
        }

        let half_fov = (self.fov_deg * 0.5 * (PI / 180.0)).clamp(0.05, 1.35);
        let focal = (self.ref_extent * 0.5) / half_fov.tan();
        let denom = (focal - vz).max(focal * 0.15);
        let scale = focal / denom;
        (self.center_x + vx * scale, self.center_y + vy * scale, vz)
    }

    pub fn project_contours_at_z(
        &self,
        contours: &[FlattenedContour],
        lz: f64,
    ) -> Vec<FlattenedContour> {
        let mut out = Vec::with_capacity(contours.len());
        for c in contours {
            let mut pts = Vec::with_capacity(c.points.len());
            for &(x, y) in &c.points {
                let (px, py, _) = self.project_local_point(x, y, lz);
                pts.push((px, py));
            }
            out.push(FlattenedContour {
                points: pts,
                closed: c.closed,
            });
        }
        out
    }
}

fn mul3(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0f64; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            out[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c];
        }
    }
    out
}

#[derive(Debug, Clone)]
pub struct ExtrudedSideWall2D {
    pub quad: [(f64, f64); 4],
    pub cam_normal: [f64; 3],
    pub depth_z: f64,
}

#[derive(Debug, Clone)]
pub struct ProjectedExtrusionMesh {
    pub front_contours: Vec<FlattenedContour>,
    pub back_contours: Vec<FlattenedContour>,
    pub side_walls_back_to_front: Vec<ExtrudedSideWall2D>,
    pub front_normal: [f64; 3],
    pub front_is_visible: bool,
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

fn signed_area_2d(pts: &[(f64, f64)]) -> f64 {
    if pts.len() < 3 {
        return 0.0;
    }
    let mut acc = 0.0;
    for i in 0..pts.len() {
        let (x0, y0) = pts[i];
        let (x1, y1) = pts[(i + 1) % pts.len()];
        acc += x0 * y1 - x1 * y0;
    }
    acc * 0.5
}

pub fn build_projected_extrusion_mesh(
    contours: &[FlattenedContour],
    proj: &CameraProjector3D,
    extrusion_depth_px: f64,
    cull_backfacing_walls: bool,
) -> ProjectedExtrusionMesh {
    let depth = extrusion_depth_px.max(0.0);
    let front_contours = proj.project_contours_at_z(contours, 0.0);
    let back_contours = if depth > 1e-4 {
        proj.project_contours_at_z(contours, -depth)
    } else {
        Vec::new()
    };

    let front_normal = proj.transform_normal(0.0, 0.0, 1.0);
    let front_is_visible = front_normal[2] >= -0.05;

    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    for fc in &front_contours {
        for &(x, y) in &fc.points {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }
    for bc in &back_contours {
        for &(x, y) in &bc.points {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }

    let mut walls = Vec::new();
    if depth > 1e-4 {
        for contour in contours {
            let n_pts = contour.points.len();
            if n_pts < 2 {
                continue;
            }
            let area = signed_area_2d(&contour.points);
            let orient_sign = if area >= 0.0 { 1.0 } else { -1.0 };
            let seg_count = if contour.closed { n_pts } else { n_pts - 1 };

            for i in 0..seg_count {
                let (x0, y0) = contour.points[i];
                let (x1, y1) = contour.points[(i + 1) % n_pts];
                let dx = x1 - x0;
                let dy = y1 - y0;
                let seg_len = dx.hypot(dy);
                if seg_len < 0.25 {
                    continue;
                }

                let lnx = (dy / seg_len) * orient_sign;
                let lny = (-dx / seg_len) * orient_sign;
                let cam_n = proj.transform_normal(lnx, lny, 0.0);

                let f0 = proj.project_local_point(x0, y0, 0.0);
                let f1 = proj.project_local_point(x1, y1, 0.0);
                let b1 = proj.project_local_point(x1, y1, -depth);
                let b0 = proj.project_local_point(x0, y0, -depth);

                let quad = [(f0.0, f0.1), (f1.0, f1.1), (b1.0, b1.1), (b0.0, b0.1)];
                let screen_area = signed_area_2d(&quad);
                if screen_area.abs() < 0.12 {
                    continue;
                }
                if cull_backfacing_walls && cam_n[2] < -0.15 {
                    continue;
                }

                let depth_z = 0.25 * (f0.2 + f1.2 + b1.2 + b0.2);
                walls.push(ExtrudedSideWall2D {
                    quad,
                    cam_normal: cam_n,
                    depth_z,
                });
            }
        }

        walls.sort_by(|a, b| {
            a.depth_z
                .partial_cmp(&b.depth_z)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }

    if !min_x.is_finite() {
        min_x = 0.0;
        min_y = 0.0;
        max_x = 0.0;
        max_y = 0.0;
    }

    ProjectedExtrusionMesh {
        front_contours,
        back_contours,
        side_walls_back_to_front: walls,
        front_normal,
        front_is_visible,
        min_x,
        min_y,
        max_x,
        max_y,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isometric_extrusion_sorts_walls_back_to_front_and_projects_finite_bounds() {
        let rect = FlattenedContour {
            points: vec![(0.0, 0.0), (120.0, 0.0), (120.0, 80.0), (0.0, 80.0)],
            closed: true,
        };
        let proj = CameraProjector3D::from_angles_and_oblique(
            [-35.264, 45.0, 0.0, 45.0],
            (0.0, 0.0),
            1.0,
            (60.0, 40.0),
            140.0,
            0.0,
        );
        let mesh = build_projected_extrusion_mesh(&[rect], &proj, 24.0, true);
        assert!(!mesh.side_walls_back_to_front.is_empty());
        for w in mesh.side_walls_back_to_front.windows(2) {
            assert!(w[0].depth_z <= w[1].depth_z + 1e-9);
        }
        assert!(mesh.max_x > mesh.min_x && mesh.max_y > mesh.min_y);
    }
}
