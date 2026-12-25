//! Flat contiguous PathArena slab with bit-packed subpath shading flags
//! and adaptive De Casteljau / parametric curve flattening.

use std::f64::consts::PI;

/// DrawingML subpath shading mode (`a:path/@fill`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SubpathShade {
    Norm = 0,
    None = 1,
    Lighten = 2,
    LightenLess = 3,
    Darken = 4,
    DarkenLess = 5,
}

/// Bit-packed subpath rendering flags (shading mode, stroke toggle, fill rule).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubpathFlags(pub u8);

impl SubpathFlags {
    /// Bit indicating the subpath receives the shape outline stroke.
    pub const STROKE_BIT: u8 = 0x80;
    /// Bit indicating even-odd fill winding rule instead of non-zero winding.
    pub const EVEN_ODD_BIT: u8 = 0x40;
    /// Low 3-bit mask encoding [`SubpathShade`].
    pub const SHADE_MASK: u8 = 0x07;

    /// Constructs subpath flags from a shading mode and stroke enable bit.
    #[inline(always)]
    pub const fn new(shade: SubpathShade, stroked: bool) -> Self {
        let mut bits = shade as u8;
        if stroked {
            bits |= Self::STROKE_BIT;
        }
        Self(bits)
    }

    /// Normal shaded fill with stroke enabled.
    #[inline(always)]
    pub const fn norm() -> Self {
        Self::new(SubpathShade::Norm, true)
    }

    /// Normal shaded even-odd fill with stroke enabled.
    #[inline(always)]
    pub const fn even_odd_norm() -> Self {
        Self(Self::new(SubpathShade::Norm, true).0 | Self::EVEN_ODD_BIT)
    }

    /// Stroke-only subpath with no interior fill.
    #[inline(always)]
    pub const fn stroke_only() -> Self {
        Self::new(SubpathShade::None, true)
    }

    /// Fill-only subpath with stroke disabled and the given [`SubpathShade`].
    #[inline(always)]
    pub const fn fill_only(shade: SubpathShade) -> Self {
        Self::new(shade, false)
    }

    /// Unpacks the [`SubpathShade`] mode from the low bits.
    #[inline(always)]
    pub fn shade(self) -> SubpathShade {
        match self.0 & Self::SHADE_MASK {
            0 => SubpathShade::Norm,
            1 => SubpathShade::None,
            2 => SubpathShade::Lighten,
            3 => SubpathShade::LightenLess,
            4 => SubpathShade::Darken,
            5 => SubpathShade::DarkenLess,
            _ => SubpathShade::Norm,
        }
    }

    /// Returns `true` if the stroke bit is set.
    #[inline(always)]
    pub fn is_stroked(self) -> bool {
        (self.0 & Self::STROKE_BIT) != 0
    }

    /// Returns `true` if the even-odd fill rule bit is set.
    #[inline(always)]
    pub fn is_even_odd(self) -> bool {
        (self.0 & Self::EVEN_ODD_BIT) != 0
    }

    /// Parses DrawingML `a:path` `fill` and `stroke` attributes into [`SubpathFlags`].
    pub fn from_dml_attrs(fill_attr: Option<&str>, stroke_attr: Option<bool>) -> Self {
        let shade = match fill_attr {
            Some("none") => SubpathShade::None,
            Some("lighten") => SubpathShade::Lighten,
            Some("lightenLess") => SubpathShade::LightenLess,
            Some("darken") => SubpathShade::Darken,
            Some("darkenLess") => SubpathShade::DarkenLess,
            _ => SubpathShade::Norm,
        };
        Self::new(shade, stroke_attr.unwrap_or(true))
    }
}

/// Vector path command opcode stored inside [`PathArena`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CmdOpcode {
    MoveTo = 0,
    LineTo = 1,
    QuadTo = 2,
    CubicTo = 3,
    DmlArcTo = 4,
    Close = 5,
}

/// Packed path command pairing an opcode with its coordinate offset in [`PathArena`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackedCmd {
    pub opcode: CmdOpcode,
    pub coord_offset: u32,
}

/// Contiguous slice of commands forming one subpath inside [`PathArena`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubpathSpan {
    pub cmd_start: u32,
    pub cmd_len: u32,
    pub flags: SubpathFlags,
}

/// Lightweight handle referencing one or more [`SubpathSpan`] entries in a [`PathArena`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ArenaPathRef {
    pub sub_start: u32,
    pub sub_len: u16,
}

/// Flat contiguous arena storing vector commands, coordinates, and subpath spans for a slide.
#[derive(Debug, Clone, Default)]
pub struct PathArena {
    cmds: Vec<PackedCmd>,
    coords: Vec<f64>,
    subpaths: Vec<SubpathSpan>,
}

/// Builder for appending drawing commands to a single subpath inside [`PathArena`].
pub struct SubpathBuilder<'a> {
    arena: &'a mut PathArena,
    cmd_start: u32,
    flags: SubpathFlags,
    pen_x: f64,
    pen_y: f64,
}

impl<'a> SubpathBuilder<'a> {
    /// Starts a new contour at `(x, y)`.
    #[inline]
    pub fn move_to(&mut self, x: f64, y: f64) -> &mut Self {
        let off = self.arena.push_coords(&[x, y]);
        self.arena.cmds.push(PackedCmd {
            opcode: CmdOpcode::MoveTo,
            coord_offset: off,
        });
        self.pen_x = x;
        self.pen_y = y;
        self
    }

    /// Appends a straight line segment to `(x, y)`.
    #[inline]
    pub fn line_to(&mut self, x: f64, y: f64) -> &mut Self {
        let off = self.arena.push_coords(&[x, y]);
        self.arena.cmds.push(PackedCmd {
            opcode: CmdOpcode::LineTo,
            coord_offset: off,
        });
        self.pen_x = x;
        self.pen_y = y;
        self
    }

    /// Appends a quadratic Bezier curve with control point `(cx, cy)` ending at `(x, y)`.
    #[inline]
    pub fn quad_to(&mut self, cx: f64, cy: f64, x: f64, y: f64) -> &mut Self {
        let off = self.arena.push_coords(&[cx, cy, x, y]);
        self.arena.cmds.push(PackedCmd {
            opcode: CmdOpcode::QuadTo,
            coord_offset: off,
        });
        self.pen_x = x;
        self.pen_y = y;
        self
    }

    /// Appends a cubic Bezier curve with control points `(c1x, c1y)` and `(c2x, c2y)` ending at `(x, y)`.
    #[inline]
    pub fn cubic_to(
        &mut self,
        c1x: f64,
        c1y: f64,
        c2x: f64,
        c2y: f64,
        x: f64,
        y: f64,
    ) -> &mut Self {
        let off = self.arena.push_coords(&[c1x, c1y, c2x, c2y, x, y]);
        self.arena.cmds.push(PackedCmd {
            opcode: CmdOpcode::CubicTo,
            coord_offset: off,
        });
        self.pen_x = x;
        self.pen_y = y;
        self
    }

    /// Appends a DrawingML elliptical arc (`a:arcTo`) with radii `(rx, ry)` and degree angles.
    #[inline]
    pub fn dml_arc_to(&mut self, rx: f64, ry: f64, start_deg: f64, swing_deg: f64) -> &mut Self {
        if rx.abs() < 1e-6 || ry.abs() < 1e-6 || swing_deg.abs() < 1e-6 {
            return self;
        }
        let st_rad = start_deg * (PI / 180.0);
        let end_rad = (start_deg + swing_deg) * (PI / 180.0);
        let cx = self.pen_x - rx * st_rad.cos();
        let cy = self.pen_y - ry * st_rad.sin();
        let nx = cx + rx * end_rad.cos();
        let ny = cy + ry * end_rad.sin();
        let off =
            self.arena
                .push_coords(&[rx.abs(), ry.abs(), start_deg, swing_deg, cx, cy, nx, ny]);
        self.arena.cmds.push(PackedCmd {
            opcode: CmdOpcode::DmlArcTo,
            coord_offset: off,
        });
        self.pen_x = nx;
        self.pen_y = ny;
        self
    }

    /// Appends a closed axis-aligned ellipse centered at `(cx, cy)` with radii `(rx, ry)`.
    pub fn ellipse_loop(
        &mut self,
        cx: f64,
        cy: f64,
        rx: f64,
        ry: f64,
        clockwise: bool,
    ) -> &mut Self {
        self.move_to(cx + rx, cy);
        let sw = if clockwise { 180.0 } else { -180.0 };
        self.dml_arc_to(rx, ry, 0.0, sw);
        self.dml_arc_to(rx, ry, sw, sw);
        self.close()
    }

    /// Appends a closed rectangle contour `(x, y, w, h)` in clockwise or counter-clockwise winding.
    pub fn rect_loop(&mut self, x: f64, y: f64, w: f64, h: f64, clockwise: bool) -> &mut Self {
        if clockwise {
            self.move_to(x, y)
                .line_to(x + w, y)
                .line_to(x + w, y + h)
                .line_to(x, y + h)
                .close()
        } else {
            self.move_to(x, y)
                .line_to(x, y + h)
                .line_to(x + w, y + h)
                .line_to(x + w, y)
                .close()
        }
    }

    /// Closes the current contour back to its initial point.
    #[inline]
    pub fn close(&mut self) -> &mut Self {
        self.arena.cmds.push(PackedCmd {
            opcode: CmdOpcode::Close,
            coord_offset: 0,
        });
        self
    }

    /// Commits the recorded commands as a [`SubpathSpan`] in the arena.
    pub fn finish(self) {
        let cmd_end = self.arena.cmds.len() as u32;
        if cmd_end > self.cmd_start {
            self.arena.subpaths.push(SubpathSpan {
                cmd_start: self.cmd_start,
                cmd_len: cmd_end - self.cmd_start,
                flags: self.flags,
            });
        }
    }
}

/// Piecewise-linear flattened polyline contour ready for scanline rasterization or tessellation.
#[derive(Debug, Clone)]
pub struct FlattenedContour {
    pub points: Vec<(f64, f64)>,
    pub closed: bool,
}

impl PathArena {
    /// Pre-allocates a [`PathArena`] with capacity for `cmds` commands and `coords` coordinate floats.
    pub fn with_capacity(cmds: usize, coords: usize) -> Self {
        Self {
            cmds: Vec::with_capacity(cmds),
            coords: Vec::with_capacity(coords),
            subpaths: Vec::with_capacity(cmds / 4 + 4),
        }
    }

    #[inline]
    fn push_coords(&mut self, vals: &[f64]) -> u32 {
        let off = self.coords.len() as u32;
        self.coords.extend_from_slice(vals);
        off
    }

    /// Records the current subpath watermark prior to emitting a shape's subpaths.
    #[inline]
    pub fn mark_shape_start(&self) -> u32 {
        self.subpaths.len() as u32
    }

    /// Finalizes a shape started at `sub_start`, returning an [`ArenaPathRef`].
    #[inline]
    pub fn finish_shape(&self, sub_start: u32) -> ArenaPathRef {
        let total = self.subpaths.len() as u32;
        ArenaPathRef {
            sub_start,
            sub_len: (total.saturating_sub(sub_start)) as u16,
        }
    }

    /// Begins building a new subpath with the specified [`SubpathFlags`].
    #[inline]
    pub fn begin_subpath(&mut self, flags: SubpathFlags) -> SubpathBuilder<'_> {
        let cmd_start = self.cmds.len() as u32;
        SubpathBuilder {
            arena: self,
            cmd_start,
            flags,
            pen_x: 0.0,
            pen_y: 0.0,
        }
    }

    /// Returns the slice of [`SubpathSpan`] entries referenced by `pref`.
    #[inline]
    pub fn subpaths_of(&self, pref: ArenaPathRef) -> &[SubpathSpan] {
        let s = pref.sub_start as usize;
        let e = s + (pref.sub_len as usize);
        &self.subpaths[s..e]
    }

    /// Returns the packed commands belonging to `span`.
    #[inline]
    pub fn cmds_of(&self, span: SubpathSpan) -> &[PackedCmd] {
        let s = span.cmd_start as usize;
        let e = s + (span.cmd_len as usize);
        &self.cmds[s..e]
    }

    /// Returns `count` consecutive coordinate values starting at `offset`.
    #[inline]
    pub fn coords_at(&self, offset: u32, count: usize) -> &[f64] {
        let s = offset as usize;
        &self.coords[s..s + count]
    }

    /// Formats `span` as an SVG `d="..."` path string scaled by `scale`.
    pub fn format_subpath_svg(&self, span: SubpathSpan, scale: f64) -> String {
        let mut out = String::new();
        for cmd in self.cmds_of(span) {
            if !out.is_empty() {
                out.push(' ');
            }
            match cmd.opcode {
                CmdOpcode::MoveTo => {
                    let c = self.coords_at(cmd.coord_offset, 2);
                    out.push_str(&format!("M {:.2} {:.2}", c[0] * scale, c[1] * scale));
                }
                CmdOpcode::LineTo => {
                    let c = self.coords_at(cmd.coord_offset, 2);
                    out.push_str(&format!("L {:.2} {:.2}", c[0] * scale, c[1] * scale));
                }
                CmdOpcode::QuadTo => {
                    let c = self.coords_at(cmd.coord_offset, 4);
                    out.push_str(&format!(
                        "Q {:.2} {:.2} {:.2} {:.2}",
                        c[0] * scale,
                        c[1] * scale,
                        c[2] * scale,
                        c[3] * scale
                    ));
                }
                CmdOpcode::CubicTo => {
                    let c = self.coords_at(cmd.coord_offset, 6);
                    out.push_str(&format!(
                        "C {:.2} {:.2} {:.2} {:.2} {:.2} {:.2}",
                        c[0] * scale,
                        c[1] * scale,
                        c[2] * scale,
                        c[3] * scale,
                        c[4] * scale,
                        c[5] * scale
                    ));
                }
                CmdOpcode::DmlArcTo => {
                    let c = self.coords_at(cmd.coord_offset, 8);
                    let (rx, ry, st_deg, sw_deg, cx, cy) = (c[0], c[1], c[2], c[3], c[4], c[5]);
                    let steps = ((sw_deg.abs() / 90.0).ceil() as usize).max(1);
                    let step_sw = sw_deg / (steps as f64);
                    let sweep_flag = if sw_deg >= 0.0 { 1 } else { 0 };
                    for i in 0..steps {
                        if i > 0 {
                            out.push(' ');
                        }
                        let end_a = (st_deg + step_sw * ((i + 1) as f64)) * (PI / 180.0);
                        let ex = cx + rx * end_a.cos();
                        let ey = cy + ry * end_a.sin();
                        let large_flag = if step_sw.abs() > 180.0 { 1 } else { 0 };
                        out.push_str(&format!(
                            "A {:.2} {:.2} 0 {} {} {:.2} {:.2}",
                            rx * scale,
                            ry * scale,
                            large_flag,
                            sweep_flag,
                            ex * scale,
                            ey * scale
                        ));
                    }
                }
                CmdOpcode::Close => out.push('Z'),
            }
        }
        out
    }

    pub fn flatten_subpath(
        &self,
        span: SubpathSpan,
        scale: f64,
        tolerance_px: f64,
    ) -> Vec<FlattenedContour> {
        let mut contours = Vec::new();
        let mut cur: Vec<(f64, f64)> = Vec::new();
        let mut pen = (0.0f64, 0.0f64);
        let mut start_pt = (0.0f64, 0.0f64);

        for cmd in self.cmds_of(span) {
            match cmd.opcode {
                CmdOpcode::MoveTo => {
                    if cur.len() >= 2 {
                        contours.push(FlattenedContour {
                            points: std::mem::take(&mut cur),
                            closed: false,
                        });
                    } else {
                        cur.clear();
                    }
                    let c = self.coords_at(cmd.coord_offset, 2);
                    pen = (c[0] * scale, c[1] * scale);
                    start_pt = pen;
                    cur.push(pen);
                }
                CmdOpcode::LineTo => {
                    let c = self.coords_at(cmd.coord_offset, 2);
                    let nxt = (c[0] * scale, c[1] * scale);
                    if cur.is_empty() {
                        cur.push(pen);
                    }
                    cur.push(nxt);
                    pen = nxt;
                }
                CmdOpcode::QuadTo => {
                    let c = self.coords_at(cmd.coord_offset, 4);
                    let ctrl = (c[0] * scale, c[1] * scale);
                    let end = (c[2] * scale, c[3] * scale);
                    if cur.is_empty() {
                        cur.push(pen);
                    }
                    flatten_quad(pen, ctrl, end, tolerance_px, 0, &mut cur);
                    pen = end;
                }
                CmdOpcode::CubicTo => {
                    let c = self.coords_at(cmd.coord_offset, 6);
                    let c1 = (c[0] * scale, c[1] * scale);
                    let c2 = (c[2] * scale, c[3] * scale);
                    let end = (c[4] * scale, c[5] * scale);
                    if cur.is_empty() {
                        cur.push(pen);
                    }
                    flatten_cubic(pen, c1, c2, end, tolerance_px, 0, &mut cur);
                    pen = end;
                }
                CmdOpcode::DmlArcTo => {
                    let c = self.coords_at(cmd.coord_offset, 8);
                    let rx = c[0] * scale;
                    let ry = c[1] * scale;
                    let st_deg = c[2];
                    let sw_deg = c[3];
                    let cx = c[4] * scale;
                    let cy = c[5] * scale;
                    if cur.is_empty() {
                        cur.push(pen);
                    }
                    let max_r = rx.max(ry).max(1.0);
                    let est = ((sw_deg.abs() * PI / 180.0) * (max_r / tolerance_px).sqrt() * 0.75)
                        .ceil() as usize;
                    let segs = est.clamp(6, 256);
                    for i in 1..=segs {
                        let a = (st_deg + sw_deg * ((i as f64) / (segs as f64))) * (PI / 180.0);
                        pen = (cx + rx * a.cos(), cy + ry * a.sin());
                        cur.push(pen);
                    }
                }
                CmdOpcode::Close => {
                    if cur.len() >= 2 {
                        if (pen.0 - start_pt.0).hypot(pen.1 - start_pt.1) > 1e-4 {
                            cur.push(start_pt);
                        }
                        contours.push(FlattenedContour {
                            points: std::mem::take(&mut cur),
                            closed: true,
                        });
                    } else {
                        cur.clear();
                    }
                    pen = start_pt;
                }
            }
        }
        if cur.len() >= 2 {
            contours.push(FlattenedContour {
                points: cur,
                closed: false,
            });
        }
        contours
    }
}

fn flatten_quad(
    p0: (f64, f64),
    p1: (f64, f64),
    p2: (f64, f64),
    tol: f64,
    depth: u8,
    out: &mut Vec<(f64, f64)>,
) {
    let mx = 0.25 * p0.0 + 0.5 * p1.0 + 0.25 * p2.0;
    let my = 0.25 * p0.1 + 0.5 * p1.1 + 0.25 * p2.1;
    let lx = 0.5 * (p0.0 + p2.0);
    let ly = 0.5 * (p0.1 + p2.1);
    if depth >= 10 || (mx - lx).hypot(my - ly) <= tol {
        out.push(p2);
        return;
    }
    let p01 = (0.5 * (p0.0 + p1.0), 0.5 * (p0.1 + p1.1));
    let p12 = (0.5 * (p1.0 + p2.0), 0.5 * (p1.1 + p2.1));
    let mid = (0.5 * (p01.0 + p12.0), 0.5 * (p01.1 + p12.1));
    flatten_quad(p0, p01, mid, tol, depth + 1, out);
    flatten_quad(mid, p12, p2, tol, depth + 1, out);
}

fn flatten_cubic(
    p0: (f64, f64),
    p1: (f64, f64),
    p2: (f64, f64),
    p3: (f64, f64),
    tol: f64,
    depth: u8,
    out: &mut Vec<(f64, f64)>,
) {
    let ux = (3.0 * p1.0 - 2.0 * p0.0 - p3.0).abs();
    let uy = (3.0 * p1.1 - 2.0 * p0.1 - p3.1).abs();
    let vx = (3.0 * p2.0 - 2.0 * p3.0 - p0.0).abs();
    let vy = (3.0 * p2.1 - 2.0 * p3.1 - p0.1).abs();
    let err = ux.max(vx) + uy.max(vy);
    if depth >= 10 || err <= 16.0 * tol {
        out.push(p3);
        return;
    }
    let p01 = (0.5 * (p0.0 + p1.0), 0.5 * (p0.1 + p1.1));
    let p12 = (0.5 * (p1.0 + p2.0), 0.5 * (p1.1 + p2.1));
    let p23 = (0.5 * (p2.0 + p3.0), 0.5 * (p2.1 + p3.1));
    let p012 = (0.5 * (p01.0 + p12.0), 0.5 * (p01.1 + p12.1));
    let p123 = (0.5 * (p12.0 + p23.0), 0.5 * (p12.1 + p23.1));
    let mid = (0.5 * (p012.0 + p123.0), 0.5 * (p012.1 + p123.1));
    flatten_cubic(p0, p01, p012, mid, tol, depth + 1, out);
    flatten_cubic(mid, p123, p23, p3, tol, depth + 1, out);
}
