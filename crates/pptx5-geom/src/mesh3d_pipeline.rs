//! Pure-Rust 3D Mesh Extrusion, Ear-Clipping Polygon Triangulation, Camera Projection,
//! Backface Culling, and Material Lighting Pipeline for OOXML `a:scene3d` + `a:sp3d` (`pptx5-geom`).

use crate::path_ops::Vec2;
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[allow(clippy::should_implement_trait)]
impl Vec3 {
    #[inline(always)]
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    #[inline(always)]
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    #[inline(always)]
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    #[inline(always)]
    pub fn scale(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    #[inline(always)]
    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    #[inline(always)]
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    #[inline(always)]
    pub fn len(self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    #[inline(always)]
    pub fn normalized(self) -> Self {
        let l = self.len();
        if l <= 1e-12 {
            Self::new(0.0, 0.0, 1.0)
        } else {
            Self::new(self.x / l, self.y / l, self.z / l)
        }
    }
}

/// 4x4 row-major homogeneous transformation matrix for 3D scene camera projections.
#[derive(Debug, Clone, Copy)]
pub struct Mat4 {
    pub m: [[f64; 4]; 4],
}

#[allow(clippy::should_implement_trait)]
impl Mat4 {
    pub const IDENTITY: Self = Self {
        m: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };

    pub fn mul(self, rhs: Self) -> Self {
        let mut out = [[0.0f64; 4]; 4];
        for (r, out_row) in out.iter_mut().enumerate() {
            for (c, cell) in out_row.iter_mut().enumerate() {
                *cell = self.m[r][0] * rhs.m[0][c]
                    + self.m[r][1] * rhs.m[1][c]
                    + self.m[r][2] * rhs.m[2][c]
                    + self.m[r][3] * rhs.m[3][c];
            }
        }
        Self { m: out }
    }

    pub fn rotate_x(rad: f64) -> Self {
        let (s, c) = rad.sin_cos();
        Self {
            m: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, c, -s, 0.0],
                [0.0, s, c, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    pub fn rotate_y(rad: f64) -> Self {
        let (s, c) = rad.sin_cos();
        Self {
            m: [
                [c, 0.0, s, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [-s, 0.0, c, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    pub fn rotate_z(rad: f64) -> Self {
        let (s, c) = rad.sin_cos();
        Self {
            m: [
                [c, -s, 0.0, 0.0],
                [s, c, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    pub fn translate(tx: f64, ty: f64, tz: f64) -> Self {
        Self {
            m: [
                [1.0, 0.0, 0.0, tx],
                [0.0, 1.0, 0.0, ty],
                [0.0, 0.0, 1.0, tz],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    pub fn transform_point(self, p: Vec3) -> Vec3 {
        let x = self.m[0][0] * p.x + self.m[0][1] * p.y + self.m[0][2] * p.z + self.m[0][3];
        let y = self.m[1][0] * p.x + self.m[1][1] * p.y + self.m[1][2] * p.z + self.m[1][3];
        let z = self.m[2][0] * p.x + self.m[2][1] * p.y + self.m[2][2] * p.z + self.m[2][3];
        let w = self.m[3][0] * p.x + self.m[3][1] * p.y + self.m[3][2] * p.z + self.m[3][3];
        if w.abs() > 1e-9 && (w - 1.0).abs() > 1e-9 {
            Vec3::new(x / w, y / w, z / w)
        } else {
            Vec3::new(x, y, z)
        }
    }
}

/// Ear-clipping triangulation for arbitrary simple (possibly non-convex) 2D polygons.
/// Returns triangle index triples `(i0, i1, i2)` referencing `poly`.
pub fn triangulate_polygon_ear_clipping(poly: &[Vec2]) -> Vec<[usize; 3]> {
    let n = poly.len();
    if n < 3 {
        return Vec::new();
    }
    if n == 3 {
        return vec![[0, 1, 2]];
    }

    // Ensure CCW winding for ear test
    let signed_area = crate::path_ops::polygon_signed_area(poly);
    let mut indices: Vec<usize> = if signed_area >= 0.0 {
        (0..n).collect()
    } else {
        (0..n).rev().collect()
    };

    let mut tris = Vec::with_capacity(n - 2);
    let mut guard = n * n;

    while indices.len() > 3 && guard > 0 {
        guard -= 1;
        let m = indices.len();
        let mut ear_found = false;
        for i in 0..m {
            let prev_i = indices[(i + m - 1) % m];
            let cur_i = indices[i];
            let next_i = indices[(i + 1) % m];
            let a = poly[prev_i];
            let b = poly[cur_i];
            let c = poly[next_i];

            // Convex vertex test
            if b.sub(a).cross(c.sub(b)) <= 1e-9 {
                continue;
            }
            // Check no other vertex lies inside triangle (a, b, c)
            let mut contains_any = false;
            for &other_i in &indices {
                if other_i == prev_i || other_i == cur_i || other_i == next_i {
                    continue;
                }
                if point_in_triangle_2d(poly[other_i], a, b, c) {
                    contains_any = true;
                    break;
                }
            }
            if !contains_any {
                tris.push([prev_i, cur_i, next_i]);
                indices.remove(i);
                ear_found = true;
                break;
            }
        }
        if !ear_found {
            // Degenerate / collinear fallback: fan remaining vertices cleanly
            for i in 1..(indices.len() - 1) {
                tris.push([indices[0], indices[i], indices[i + 1]]);
            }
            return tris;
        }
    }
    if indices.len() == 3 {
        tris.push([indices[0], indices[1], indices[2]]);
    }
    tris
}

#[inline]
fn point_in_triangle_2d(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let c1 = b.sub(a).cross(p.sub(a));
    let c2 = c.sub(b).cross(p.sub(b));
    let c3 = a.sub(c).cross(p.sub(c));
    (c1 >= -1e-9 && c2 >= -1e-9 && c3 >= -1e-9) || (c1 <= 1e-9 && c2 <= 1e-9 && c3 <= 1e-9)
}

/// Physical 3D material properties aligned with OOXML `ST_PresetMaterialType`.
#[derive(Debug, Clone, Copy)]
pub struct Material3D {
    pub ambient: f64,
    pub diffuse: f64,
    pub specular: f64,
    pub shininess: f64,
}

impl Material3D {
    pub fn from_ooxml_preset(name: &str) -> Self {
        match name {
            "metal" | "dkEdge" => Self {
                ambient: 0.28,
                diffuse: 0.58,
                specular: 0.72,
                shininess: 32.0,
            },
            "plastic" | "clear" => Self {
                ambient: 0.34,
                diffuse: 0.66,
                specular: 0.45,
                shininess: 24.0,
            },
            "matte" | "flat" | "powder" => Self {
                ambient: 0.45,
                diffuse: 0.62,
                specular: 0.04,
                shininess: 4.0,
            },
            _ => Self {
                ambient: 0.38,
                diffuse: 0.64,
                specular: 0.25,
                shininess: 16.0,
            },
        }
    }
}

/// A projected 2D shaded triangle ready for rasterization or WebGPU batching.
#[derive(Debug, Clone, Copy)]
pub struct ProjectedShadedTriangle {
    pub v0: Vec2,
    pub v1: Vec2,
    pub v2: Vec2,
    pub depth_z: f64,
    pub diffuse_factor: f64,
    pub specular_add: f64,
    pub is_side_wall: bool,
}

/// Builds a full 3D extruded solid mesh (triangulated front cap, back cap, and side walls)
/// from a 2D closed polygon, applies OOXML `rotX`/`rotY`/`rotZ` camera rotation + optional
/// perspective foreshortening, back-face culls, sorts back-to-front (Painter's algorithm),
/// and evaluates Blinn-Phong material lighting.
#[allow(clippy::too_many_arguments)]
pub fn extrude_and_shade_polygon_3d(
    poly: &[Vec2],
    extrusion_depth: f64,
    bevel_inset: f64,
    rot_x_deg: f64,
    rot_y_deg: f64,
    rot_z_deg: f64,
    fov_deg: f64,
    material: Material3D,
    light_dir: Vec3,
) -> Vec<ProjectedShadedTriangle> {
    if poly.len() < 3 {
        return Vec::new();
    }
    // Compute polygon centroid for centered 3D rotation
    let mut cx = 0.0f64;
    let mut cy = 0.0f64;
    for p in poly {
        cx += p.x;
        cy += p.y;
    }
    cx /= poly.len() as f64;
    cy /= poly.len() as f64;

    let max_r = poly
        .iter()
        .map(|p| (p.x - cx).hypot(p.y - cy))
        .fold(1.0f64, f64::max);

    let rot = Mat4::rotate_z(rot_z_deg.to_radians())
        .mul(Mat4::rotate_y(rot_y_deg.to_radians()))
        .mul(Mat4::rotate_x(rot_x_deg.to_radians()));

    let use_persp = fov_deg > 1.0 && fov_deg < 150.0;
    let cam_dist = if use_persp {
        max_r / (fov_deg.to_radians() * 0.5).tan().max(0.05) + extrusion_depth * 2.0
    } else {
        0.0
    };

    let project_pt = |p3: Vec3| -> (Vec2, f64) {
        let local = Vec3::new(p3.x - cx, p3.y - cy, p3.z);
        let r = rot.transform_point(local);
        if use_persp {
            let z_cam = (cam_dist - r.z).max(max_r * 0.25);
            let scale = cam_dist / z_cam;
            (Vec2::new(cx + r.x * scale, cy + r.y * scale), r.z)
        } else {
            (Vec2::new(cx + r.x, cy + r.y), r.z)
        }
    };

    let l_unit = light_dir.normalized();
    let view_dir = Vec3::new(0.0, 0.0, 1.0);
    let half_vec = l_unit.add(view_dir).normalized();

    let mut tris_out = Vec::new();
    let mut emit_tri = |a: Vec3, b: Vec3, c: Vec3, is_side: bool| {
        let ra = rot.transform_point(Vec3::new(a.x - cx, a.y - cy, a.z));
        let rb = rot.transform_point(Vec3::new(b.x - cx, b.y - cy, b.z));
        let rc = rot.transform_point(Vec3::new(c.x - cx, c.y - cy, c.z));
        let normal = rb.sub(ra).cross(rc.sub(ra)).normalized();
        // Keep faces oriented toward viewer (or double-sided for flat caps)
        let n_eff = if normal.z < 0.0 && !is_side {
            normal.scale(-1.0)
        } else {
            normal
        };
        if is_side && n_eff.z < -0.15 {
            return;
        }
        let ndotl = n_eff.dot(l_unit).max(0.0);
        let ndoth = n_eff.dot(half_vec).max(0.0);
        let diffuse = (material.ambient + material.diffuse * ndotl).clamp(0.15, 1.35);
        let spec = material.specular * ndoth.powf(material.shininess);
        let (p0, z0) = project_pt(a);
        let (p1, z1) = project_pt(b);
        let (p2, z2) = project_pt(c);
        tris_out.push(ProjectedShadedTriangle {
            v0: p0,
            v1: p1,
            v2: p2,
            depth_z: (z0 + z1 + z2) / 3.0,
            diffuse_factor: diffuse,
            specular_add: spec,
            is_side_wall: is_side,
        });
    };

    let depth = extrusion_depth.max(0.0);
    let bevel = bevel_inset.clamp(0.0, max_r * 0.25);

    // Optional beveled front inset ring
    let front_ring: Vec<Vec2> = if bevel > 1e-3 {
        poly.iter()
            .map(|p| {
                let dv = Vec2::new(cx - p.x, cy - p.y);
                let l = dv.len().max(1e-6);
                let step = bevel.min(l * 0.45);
                Vec2::new(p.x + dv.x * (step / l), p.y + dv.y * (step / l))
            })
            .collect()
    } else {
        poly.to_vec()
    };

    let z_front = depth * 0.5;
    let z_bevel = z_front - bevel * 0.65;
    let z_back = -depth * 0.5;

    // 1. Back cap
    let cap_tris = triangulate_polygon_ear_clipping(poly);
    for [i0, i1, i2] in &cap_tris {
        emit_tri(
            Vec3::new(poly[*i0].x, poly[*i0].y, z_back),
            Vec3::new(poly[*i2].x, poly[*i2].y, z_back),
            Vec3::new(poly[*i1].x, poly[*i1].y, z_back),
            false,
        );
    }

    // 2. Extrusion side walls
    if depth > 1e-3 {
        for i in 0..poly.len() {
            let j = (i + 1) % poly.len();
            let b0 = Vec3::new(poly[i].x, poly[i].y, z_back);
            let b1 = Vec3::new(poly[j].x, poly[j].y, z_back);
            let f0 = Vec3::new(poly[i].x, poly[i].y, z_bevel);
            let f1 = Vec3::new(poly[j].x, poly[j].y, z_bevel);
            emit_tri(b0, b1, f1, true);
            emit_tri(b0, f1, f0, true);
        }
    }

    // 3. Bevel chamfer ring connecting outer rim to inset front face
    if bevel > 1e-3 {
        for i in 0..poly.len() {
            let j = (i + 1) % poly.len();
            let o0 = Vec3::new(poly[i].x, poly[i].y, z_bevel);
            let o1 = Vec3::new(poly[j].x, poly[j].y, z_bevel);
            let i0 = Vec3::new(front_ring[i].x, front_ring[i].y, z_front);
            let i1 = Vec3::new(front_ring[j].x, front_ring[j].y, z_front);
            emit_tri(o0, o1, i1, true);
            emit_tri(o0, i1, i0, true);
        }
    }

    // 4. Front cap
    let front_tris = triangulate_polygon_ear_clipping(&front_ring);
    for [i0, i1, i2] in &front_tris {
        emit_tri(
            Vec3::new(front_ring[*i0].x, front_ring[*i0].y, z_front),
            Vec3::new(front_ring[*i1].x, front_ring[*i1].y, z_front),
            Vec3::new(front_ring[*i2].x, front_ring[*i2].y, z_front),
            false,
        );
    }

    // Sort back-to-front (Painter's algorithm)
    tris_out.sort_by(|a, b| {
        a.depth_z
            .partial_cmp(&b.depth_z)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    tris_out
}

/// Generates a regular N-gon centered at `(cx, cy)` with radius `r` for 3D extrusion testing/presets.
pub fn build_regular_polygon(cx: f64, cy: f64, r: f64, sides: usize) -> Vec<Vec2> {
    let n = sides.max(3);
    (0..n)
        .map(|i| {
            let ang = -PI * 0.5 + (2.0 * PI * (i as f64)) / (n as f64);
            Vec2::new(cx + r * ang.cos(), cy + r * ang.sin())
        })
        .collect()
}
